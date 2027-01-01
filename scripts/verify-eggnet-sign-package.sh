#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# Packaging only. There are no registry uploads, credentials or release actions.
test -z "$(git status --porcelain --untracked-files=normal)"
rustc +1.89 --version | grep -Eq '^rustc 1\.89\.0 '
version="$(cargo +1.89 metadata --locked --no-deps --format-version 1 | python3 -c 'import json,sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "eggnet-sign"))')"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]

cargo +1.89 package --locked -p eggnet-sign --list
cargo +1.89 package --locked -p eggnet-sign
archive="$(cargo +1.89 metadata --locked --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/package/eggnet-sign-$version.crate"
python3 - "$archive" "$tmp" "$(git rev-parse HEAD)" "$version" <<'PY'
import hashlib
import json
from pathlib import Path
import sys
import tarfile
import tomllib

archive, destination, head, version = sys.argv[1:]
source = Path("crates/eggnet-sign")
package = Path(destination) / f"eggnet-sign-{version}"
expected_source = {
    "LICENSE", "README.md", "src/lib.rs", "src/tests.rs",
    "tests/public_contract.rs", "vectors/README.md",
    *{f"vectors/{role}-{category}.hex" for role in ("keygen", "accept", "reject")
      for category in ("65", "87")},
}
expected = expected_source | {"Cargo.lock", "Cargo.toml", "Cargo.toml.orig", ".cargo_vcs_info.json"}
with tarfile.open(archive, "r:gz") as tar:
    members = tar.getmembers()
    prefix = package.name + "/"
    assert len(members) == len(expected)
    assert {m.name for m in members} == {prefix + path for path in expected}
    for member in members:
        assert member.isfile()
        path = package / member.name.removeprefix(prefix)
        path.parent.mkdir(parents=True, exist_ok=True)
        stream = tar.extractfile(member)
        assert stream is not None
        path.write_bytes(stream.read())
for relative in expected_source:
    assert (source / relative).read_bytes() == (package / relative).read_bytes(), relative
assert (package / "LICENSE").read_bytes() == Path("LICENSE").read_bytes()
assert (package / "Cargo.toml.orig").read_bytes() == (source / "Cargo.toml").read_bytes()
manifest = tomllib.loads((package / "Cargo.toml").read_text())
metadata = manifest["package"]
assert metadata["name"] == "eggnet-sign" and metadata["version"] == version
assert metadata["license"] == "MIT" and metadata["readme"] == "README.md"
assert metadata["rust-version"] == "1.89" and metadata["edition"] == "2021"
assert metadata["repository"] == "https://github.com/eggstack/eggserve"
assert metadata["publish"] == ["crates-io"]
assert not manifest.get("features") and not manifest.get("dev-dependencies")
assert manifest["dependencies"] == {
    "aws-lc-rs": {"version": "=1.19.0", "default-features": False, "features": ["non-fips", "alloc"]}
}
vcs = json.loads((package / ".cargo_vcs_info.json").read_text())
assert vcs["git"]["sha1"] == head and not vcs["git"].get("dirty", False)
assert vcs["path_in_vcs"] == "crates/eggnet-sign"

def lock_identities(path):
    return {(p["name"], p["version"], p["source"], p["checksum"])
            for p in tomllib.loads(Path(path).read_text())["package"] if "source" in p}

assert lock_identities(package / "Cargo.lock") <= lock_identities("Cargo.lock")
print("Verified exact package contents, normalized manifest, lock identities and VCS source.")
print(f"Package SHA-256: {hashlib.sha256(Path(archive).read_bytes()).hexdigest()}")
PY

# Use the same local target cache for archive tests and the isolated consumer.
export CARGO_TARGET_DIR="$tmp/target"
package="$tmp/eggnet-sign-$version"
cargo +1.89 test --locked --manifest-path "$package/Cargo.toml"
RUSTDOCFLAGS="-D warnings" cargo +1.89 doc --locked --no-deps --manifest-path "$package/Cargo.toml"

consumer="$tmp/consumer"
mkdir -p "$consumer/src"
cat > "$consumer/Cargo.toml" <<MANIFEST
[package]
name = "eggnet-sign-package-consumer"
version = "0.0.0"
edition = "2021"
publish = false
[dependencies]
eggnet-sign = { path = "../eggnet-sign-$version", version = "=$version" }
MANIFEST
cat > "$consumer/src/main.rs" <<'RUST'
use eggnet_sign::{Algorithm, Context, SigningKey, VerificationPolicy};

fn main() -> Result<(), eggnet_sign::Error> {
    for (algorithm, policy) in [
        (Algorithm::MlDsa65, VerificationPolicy::RequireMlDsa65),
        (Algorithm::MlDsa87, VerificationPolicy::RequireMlDsa87),
    ] {
        let key = SigningKey::generate(algorithm)?;
        let context = Context::new("example/artifact", 1)?;
        let signature = key.sign(&context, b"artifact bytes")?;
        key.public_key()?.verify(policy, &context, b"artifact bytes", &signature)?;
    }
    Ok(())
}
RUST
cp "$package/Cargo.lock" "$consumer/Cargo.lock"
cargo +1.89 check --manifest-path "$consumer/Cargo.toml" --offline
python3 - "$package/Cargo.lock" "$consumer/Cargo.lock" <<'PY'
import sys
import tomllib

def registry(path):
    with open(path, "rb") as source:
        return {(p["name"], p["version"], p["source"], p["checksum"])
                for p in tomllib.load(source)["package"] if "source" in p}

assert registry(sys.argv[1]) == registry(sys.argv[2])
PY
cargo +1.89 run --locked --manifest-path "$consumer/Cargo.toml"

test -z "$(git status --porcelain --untracked-files=normal)"
