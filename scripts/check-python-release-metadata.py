#!/usr/bin/env python3
"""Release preflight: verify version sync and wheel contract before release builds."""

from __future__ import annotations

import configparser
import re
import sys
import tempfile
import tomllib
import zipfile
from pathlib import Path

# Plan 334: the free-threading classifier is the advertised support tier. The
# gate accepts exactly one classifier, at the tier this constant declares, and
# requires it exactly when the cp314t family is a required matrix family. A
# tier change flips pyproject, the docs, and this constant in one change.
FREE_THREADING_CLASSIFIER_PREFIX = (
    "Programming Language :: Python :: Free Threading :: "
)
FREE_THREADING_TIERS = {
    1: "Unstable",
    2: "Beta",
    3: "Stable",
    4: "Resilient",
}
EXPECTED_FREE_THREADING_TIER = 3

# Plan 339: the wheel version authority is the product crate. The root
# [workspace.package] version is eggnet-tls's leaf line — it is the only member
# that inherits it — so it must never anchor a Python distribution, or the
# wheel silently marches the TLS substrate instead of the product.
PRODUCT_CRATE = "crates/eggserve-server"


def read_product_version(repo_root: Path) -> str | None:
    """Return eggserve-server's [package] version, or None when unreadable."""
    manifest = repo_root / PRODUCT_CRATE / "Cargo.toml"
    try:
        with open(manifest, "rb") as f:
            data = tomllib.load(f)
    except (FileNotFoundError, tomllib.TOMLDecodeError):
        return None
    version = data.get("package", {}).get("version")
    return version if isinstance(version, str) else None


def version_alignment_errors(
    product: str | None,
    py_crate: str | None,
    pyproject: str | None,
) -> list[str]:
    """Return wheel-version violations against the product crate version."""
    if not product:
        return [
            "eggserve-server [package] version is missing; it is the wheel "
            "version authority (Plan 339)"
        ]
    errors: list[str] = []
    # Plan 226: this main line carries intentional pre-1.0 breaking changes
    # and must never ship as another 0.1.x patch.
    if product.startswith("0.1."):
        errors.append(
            f"product version {product!r} is a 0.1.x patch line; "
            "the current main line must release as 0.2.0 or later"
        )
    if py_crate != product:
        errors.append(
            f"python crate Cargo.toml version {py_crate!r} != "
            f"eggserve-server version {product!r}"
        )
    if pyproject != product:
        errors.append(
            f"pyproject.toml version {pyproject!r} != "
            f"eggserve-server version {product!r}"
        )
    return errors


def init_version_errors(init_literal: str | None) -> list[str]:
    """Return violations for a hard-coded release version in the facade."""
    # The facade derives __version__ from installed distribution metadata;
    # "0.0.0" is its import-time fallback when the distribution is absent.
    if init_literal is not None and init_literal != "0.0.0":
        return [
            "python/eggserve/__init__.py assigns __version__ = "
            f"{init_literal!r}; it must derive from importlib.metadata with "
            'the "0.0.0" fallback'
        ]
    return []


def free_threading_classifier_errors(
    classifiers: list[str],
    ft_declared: bool,
    expected_tier: int = EXPECTED_FREE_THREADING_TIER,
) -> list[str]:
    """Return classifier-contract violations for the declared ABI families."""
    errors: list[str] = []
    found = [
        classifier
        for classifier in classifiers
        if classifier.startswith(FREE_THREADING_CLASSIFIER_PREFIX)
    ]
    expected = (
        f"{FREE_THREADING_CLASSIFIER_PREFIX}{expected_tier} - "
        f"{FREE_THREADING_TIERS[expected_tier]}"
    )
    if len(found) > 1:
        errors.append(
            "pyproject declares more than one free-threading classifier: "
            f"{sorted(found)}; declare exactly one"
        )
    if ft_declared and expected not in found:
        errors.append(
            "the free-threading classifier must be exactly "
            f"{expected!r} when the cp314t family is required "
            f"(got {sorted(found) if found else 'none'})"
        )
    if not ft_declared and found:
        errors.append(
            "the free-threading classifier must not be declared when the "
            f"cp314t family is absent (got {sorted(found)})"
        )
    return errors


def wheel_family_errors(
    expected_families: set[str], wheel_filenames: list[str]
) -> list[str]:
    """Return missing exact wheel-tag families for a populated wheel set."""
    # An empty dist/ is normal during pre-build preflight. Once local wheels
    # exist, every family resolved from the required matrix must be represented.
    if not wheel_filenames:
        return []
    family_tags = {
        "cp311": "cp311-abi3",
        "cp314t": "cp314-cp314t",
    }
    errors: list[str] = []
    for family in sorted(expected_families):
        tag = family_tags.get(family)
        if tag is None:
            continue
        marker = "-" + tag + "-"
        if not any(marker in filename for filename in wheel_filenames):
            errors.append(
                f"wheel output is missing a wheel for required {family} family "
                f"({tag}); found wheel filenames: {sorted(wheel_filenames)}"
            )
    return errors


def readme_parity_errors(
    readme_value,
    project_dir: Path,
    root_readme: Path,
) -> list[str]:
    """Return violations of the PyPI/GitHub README-parity contract.

    PyPI renders the wheel's `long_description`, and that description comes
    from the `readme` file named in `pyproject.toml`. maturin refuses a
    readme path outside the project root ("resolves outside allowed
    metadata root"), so the crate carries a copy of the GitHub README and
    this gate keeps the copy byte-identical with the original. A drifted
    copy is exactly the failure this contract exists to prevent: a PyPI
    page that documents something other than the repository.
    """
    errors: list[str] = []

    if isinstance(readme_value, str):
        target = project_dir / readme_value
        content_type = None
    elif isinstance(readme_value, dict):
        if "content" in readme_value:
            errors.append(
                "pyproject `readme` must reference a file; inline content "
                "cannot be kept byte-identical with the GitHub README"
            )
            return errors
        file_name = readme_value.get("file")
        content_type = readme_value.get("content-type")
        if not isinstance(file_name, str):
            errors.append("pyproject `readme` table must name a `file`")
            return errors
        target = project_dir / file_name
    else:
        errors.append(
            f"pyproject `readme` must be a path or a table: {readme_value!r}"
        )
        return errors

    if content_type is not None and "markdown" not in str(content_type):
        errors.append(
            f"pyproject `readme` content-type {content_type!r} must be "
            "text/markdown (the GitHub README is Markdown)"
        )
    if target.suffix.lower() != ".md":
        errors.append(
            f"the wheel description must be Markdown so PyPI renders it "
            f"like the GitHub README (got {target.suffix!r})"
        )

    try:
        readme_bytes = target.read_bytes()
    except OSError as exc:
        errors.append(f"pyproject `readme` file is unreadable: {exc}")
        return errors
    try:
        root_bytes = root_readme.read_bytes()
    except OSError as exc:
        errors.append(f"the GitHub README is unreadable: {exc}")
        return errors

    if readme_bytes != root_bytes:
        errors.append(
            f"the wheel readme ({target}) is not byte-identical with the "
            f"GitHub README ({root_readme}); the PyPI description would "
            "diverge from the repository documentation"
        )
    return errors


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    errors: list[str] = []

    # --- B1: Package identity ---
    pyproject_path = repo_root / "crates" / "eggserve-python" / "pyproject.toml"
    with open(pyproject_path, "rb") as f:
        pyproject = tomllib.load(f)

    project_name = pyproject.get("project", {}).get("name")
    if project_name != "eggserve":
        errors.append(f"pyproject project name != eggserve: {project_name!r}")

    maturin_module = pyproject.get("tool", {}).get("maturin", {}).get("module-name")
    if maturin_module != "eggserve._native":
        errors.append(f"maturin module-name != eggserve._native: {maturin_module!r}")

    scripts = pyproject.get("project", {}).get("scripts", {})
    if scripts.get("eggserve") != "eggserve._bin:main":
        errors.append(f"console script entry point incorrect: {scripts!r}")

    # --- Plan 343: the PyPI description is the GitHub README ---
    # The wheel's long_description is what a PyPI visitor reads, and the
    # wheel's long_description comes from this `readme` file. It must be
    # byte-identical with the repository README.
    errors.extend(
        readme_parity_errors(
            pyproject.get("project", {}).get("readme"),
            pyproject_path.parent,
            repo_root / "README.md",
        )
    )

    # --- B2: Version sync (Plan 339) ---
    # The wheel version authority is eggserve-server, the product crate. The
    # root [workspace.package] version is eggnet-tls's leaf line, so comparing
    # against it pinned the distribution to the TLS substrate (0.2.x) instead
    # of the product (0.5.x).
    root_cargo = repo_root / "Cargo.toml"
    with open(root_cargo, "rb") as f:
        workspace = tomllib.load(f)

    # Python crate Cargo.toml version
    py_cargo = repo_root / "crates" / "eggserve-python" / "Cargo.toml"
    with open(py_cargo, "rb") as f:
        py_cargo_data = tomllib.load(f)
    py_cargo_version = py_cargo_data.get("package", {}).get("version")

    # pyproject.toml version
    pyproject_version = pyproject.get("project", {}).get("version")

    # __init__.py must derive from installed metadata; a literal release
    # version here would shadow the distribution and drift independently.
    init_path = repo_root / "crates" / "eggserve-python" / "python" / "eggserve" / "__init__.py"
    init_text = init_path.read_text()
    init_version_match = re.search(r'__version__\s*=\s*["\']([^"\']+)["\']', init_text)

    expected_version = read_product_version(repo_root)
    errors.extend(
        version_alignment_errors(
            expected_version, py_cargo_version, pyproject_version
        )
    )
    errors.extend(
        init_version_errors(
            init_version_match.group(1) if init_version_match else None
        )
    )

    # --- B2b: Distribution profile sync (Plan 182 Track C) ---
    # The Maturin crate is intentionally excluded from the workspace so it
    # can build independently; its [profile.dist] must remain equivalent to
    # the workspace profile. Compare the required release-critical keys.
    for label, cargo_data in (
        ("workspace Cargo.toml", workspace),
        ("python crate Cargo.toml", py_cargo_data),
    ):
        profile = cargo_data.get("profile", {}).get("dist")
        if not isinstance(profile, dict):
            errors.append(f"{label} is missing [profile.dist]")
            continue
        for key, expected in (
            ("inherits", "release"),
            ("opt-level", "z"),
            ("lto", "fat"),
            ("codegen-units", 1),
            ("strip", "symbols"),
        ):
            if profile.get(key) != expected:
                errors.append(
                    f"{label} [profile.dist].{key} == {profile.get(key)!r}, "
                    f"expected {expected!r}"
                )

    workspace_dist = workspace.get("profile", {}).get("dist", {})
    py_dist = py_cargo_data.get("profile", {}).get("dist", {})
    if isinstance(workspace_dist, dict) and isinstance(py_dist, dict):
        if workspace_dist != py_dist:
            errors.append(
                f"[profile.dist] drift: workspace {workspace_dist!r} != "
                f"python crate {py_dist!r}"
            )

    # --- B3: Python compatibility contract ---
    # Plan 264 + Plan 333: GIL-enabled CPython support is 3.11-3.15 through
    # one cp311-abi3 artifact per platform. The free-threaded family is
    # cp314-cp314t on three targets only (Beta); no other free-threaded
    # implementation or platform may be advertised here.
    requires_python = pyproject.get("project", {}).get("requires-python", "")
    if "3.11" not in requires_python:
        errors.append(f"requires-python does not include 3.11: {requires_python!r}")
    # An artificial upper bound below 3.15 would contradict the 3.11-3.15
    # contract (e.g. "<3.15", "<=3.14", "==3.14.*").
    upper_bound = re.search(r"<\s*=?\s*3\.(\d+)", requires_python)
    if upper_bound and int(upper_bound.group(1)) <= 15 and "<" in requires_python:
        # Allow ">=3.11" (no upper bound). Reject explicit ceilings at/below 3.15.
        if re.search(r"<\s*=?\s*3\.1[0-5]", requires_python):
            errors.append(
                f"requires-python sets an upper bound excluding 3.15: {requires_python!r}"
            )

    classifiers = pyproject.get("project", {}).get("classifiers", [])
    for minor in ("3.11", "3.12", "3.13", "3.14", "3.15"):
        if f"Programming Language :: Python :: {minor}" not in classifiers:
            errors.append(
                f"pyproject classifiers omit Python {minor} "
                "(Plan 264: advertise 3.11-3.15)"
            )

    py_cargo_features = []
    for dep in py_cargo_data.get("dependencies", {}).values():
        if isinstance(dep, dict) and dep.get("package") == "pyo3":
            py_cargo_features = dep.get("features", [])
            break
    # Also check the top-level [dependencies] table format
    if not py_cargo_features:
        deps = py_cargo_data.get("dependencies", {})
        if "pyo3" in deps and isinstance(deps["pyo3"], dict):
            py_cargo_features = deps["pyo3"].get("features", [])

    if "abi3-py311" not in py_cargo_features:
        errors.append(f"pyo3 features missing abi3-py311: {py_cargo_features}")

    maturin_bindings = pyproject.get("tool", {}).get("maturin", {}).get("bindings")
    if maturin_bindings != "pyo3":
        errors.append(f"maturin bindings != pyo3: {maturin_bindings!r}")

    # --- B3b: Declared ABI families (Plan 264 Track D; Plan 333) ---
    # The packaging configuration, the release matrix, and the release
    # workflow must agree on exactly two families: the GIL cp311-abi3 family
    # on every platform and the Beta cp314-cp314t family on three targets.
    # The workflow takes both its build interpreter and its setup-python
    # version from the matrix; a hard-coded interpreter is a defect.
    build_requires = pyproject.get("build-system", {}).get("requires", [])
    if not any(
        isinstance(req, str) and req.strip().startswith("maturin>=1.14.1")
        for req in build_requires
    ):
        errors.append(
            "build-system maturin floor must be >=1.14.1 "
            f"(got {build_requires!r})"
        )

    matrix_path = repo_root / "release" / "wheel-matrix.toml"
    families: dict[str, set[str]] = {}
    ft_platforms: set[str] = set()
    matrix: dict = {}
    try:
        with open(matrix_path, "rb") as f:
            matrix = tomllib.load(f)
    except (FileNotFoundError, tomllib.TOMLDecodeError) as exc:
        errors.append(f"wheel matrix unreadable for ABI-family checks: {exc}")
    expected_tags = {
        "cp311": ("cp311", "abi3"),
        "cp314t": ("cp314", "cp314t"),
    }
    for target in matrix.get("target", []):
        if target.get("tier") != "required":
            continue
        family = target.get("abi_family")
        if not isinstance(family, str):
            errors.append(
                f"required target {target.get('id')!r} has no abi_family"
            )
            continue
        families.setdefault(family, set()).add(
            target.get("platform_tag", "")
        )
        if family == "cp314t":
            ft_platforms.add(target.get("platform_tag", ""))
        expected = expected_tags.get(family)
        if expected is None:
            errors.append(f"required target declares unknown family {family!r}")
            continue
        if (target.get("python_tag"), target.get("abi_tag")) != expected:
            errors.append(
                f"{target.get('id')}: tag triple "
                f"{target.get('python_tag')}-{target.get('abi_tag')} "
                f"!= {expected[0]}-{expected[1]}"
            )
        if not target.get("interpreter") or not target.get("setup_python"):
            errors.append(
                f"{target.get('id')}: missing interpreter/setup_python "
                "matrix metadata"
            )
    if set(families) != set(expected_tags):
        errors.append(
            "required ABI families must be exactly cp311 + cp314t "
            f"(got {sorted(families)})"
        )
    declared_ft_platforms = {
        "manylinux_2_17_x86_64", "macosx_11_0_arm64", "win_amd64",
    }
    if ft_platforms != declared_ft_platforms:
        errors.append(
            "free-threaded family platforms must be exactly the three "
            f"declared targets (got {sorted(ft_platforms)})"
        )
    ft_declared = "cp314t" in families
    errors.extend(
        free_threading_classifier_errors(classifiers, ft_declared)
    )

    release_yml = repo_root / ".github" / "workflows" / "release.yml"
    if release_yml.is_file():
        workflow_text = release_yml.read_text()
        if "--interpreter ${{ matrix.interpreter }}" not in workflow_text:
            errors.append(
                "release workflow must take --interpreter from "
                "matrix.interpreter"
            )
        if re.search(r"--interpreter\s+python3\.\d+", workflow_text):
            errors.append(
                "release workflow hard-codes a python3.x interpreter; the "
                "wheel matrix is its only authority"
            )
        if "python-version: ${{ matrix.setup_python }}" not in workflow_text:
            errors.append(
                "release workflow must take actions/setup-python "
                "python-version from matrix.setup_python"
            )
        if "cp312-cp312" in workflow_text or "cp315-cp315" in workflow_text:
            errors.append(
                "release workflow appears to build per-minor cpNN wheels; "
                "the GIL family requires one cp311-abi3 artifact per platform"
            )

    # --- B4: Wheel architecture contract (if wheel exists in dist/) ---
    dist_dirs = [
        repo_root / "dist",
        repo_root / "target" / "wheels",
    ]
    available_wheel_filenames: list[str] = []
    for dist_dir in dist_dirs:
        if not dist_dir.is_dir():
            continue
        wheels = list(dist_dir.glob("*.whl"))
        available_wheel_filenames.extend(whl.name for whl in wheels)
        for whl in wheels:
            with zipfile.ZipFile(whl) as zf:
                # Check no bundled executable
                forbidden = [
                    n for n in zf.namelist()
                    if n.startswith("eggserve/bin/eggserve")
                ]
                if forbidden:
                    errors.append(f"{whl.name} contains bundled executable: {forbidden}")

                # Check metadata version
                for name in zf.namelist():
                    if name.endswith(".dist-info/METADATA"):
                        metadata_text = zf.read(name).decode()
                        for line in metadata_text.splitlines():
                            if line.startswith("Version:"):
                                wheel_version = line.split(":", 1)[1].strip()
                                if (
                                    expected_version is not None
                                    and wheel_version != expected_version
                                ):
                                    errors.append(
                                        f"{whl.name} metadata version {wheel_version!r} != {expected_version!r}"
                                    )
                                break
                    if name.endswith(".dist-info/WHEEL"):
                        wheel_text = zf.read(name).decode()
                        if not any(
                            token in wheel_text
                            for token in ("abi3", "cp311", "cp314t", "cp314")
                        ):
                            errors.append(
                                f"{whl.name} WHEEL metadata missing a declared "
                                "ABI tag"
                            )

    if available_wheel_filenames:
        errors.extend(
            wheel_family_errors(set(families), available_wheel_filenames)
        )

    if errors:
        print("Release preflight FAILED:", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1

    print(f"Release preflight passed (version: {expected_version})")
    return 0


def print_version() -> int:
    """Print the wheel version authority and nothing else (Plan 339).

    The release workflow takes its package version from here instead of
    grepping a manifest, so the gate and the workflow cannot disagree about
    which crate owns the wheel version.
    """
    version = read_product_version(Path(__file__).resolve().parent.parent)
    if not version:
        print(
            "cannot read eggserve-server [package] version; it is the wheel "
            "version authority (Plan 339)",
            file=sys.stderr,
        )
        return 1
    print(version)
    return 0


def self_test() -> int:
    """Exercise the version-alignment and classifier contracts."""
    beta = "Programming Language :: Python :: Free Threading :: 2 - Beta"
    stable = "Programming Language :: Python :: Free Threading :: 3 - Stable"
    unstable = (
        "Programming Language :: Python :: Free Threading :: 1 - Unstable"
    )
    results = []

    def check(name: str, condition: bool, detail: str = "") -> None:
        results.append((name, bool(condition), detail))

    gil_wheel = "eggserve-0.2.5-cp311-abi3-manylinux_2_17_x86_64.whl"
    free_threaded_wheel = (
        "eggserve-0.2.5-cp314-cp314t-manylinux_2_17_x86_64.whl"
    )
    missing_ft = wheel_family_errors(
        {"cp311", "cp314t"}, [gil_wheel]
    )
    check(
        "missing-free-threaded-wheel",
        len(missing_ft) == 1 and "cp314t" in missing_ft[0],
        repr(missing_ft),
    )
    wrong_family = wheel_family_errors({"cp314t"}, [gil_wheel])
    check(
        "wrong-family-wheel",
        len(wrong_family) == 1 and "cp314t" in wrong_family[0],
        repr(wrong_family),
    )
    both_families = wheel_family_errors(
        {"cp311", "cp314t"}, [gil_wheel, free_threaded_wheel]
    )
    check("both-wheel-families-present", both_families == [], repr(both_families))
    gil_only = wheel_family_errors({"cp311"}, [gil_wheel])
    check("gil-only-family-expected", gil_only == [], repr(gil_only))
    missing_gil = wheel_family_errors({"cp311"}, [free_threaded_wheel])
    check(
        "missing-gil-wheel",
        len(missing_gil) == 1 and "cp311" in missing_gil[0],
        repr(missing_gil),
    )

    check(
        "beta-expected-beta-present",
        free_threading_classifier_errors([beta], True, 2) == [],
    )
    check(
        "stable-expected-stable-present",
        free_threading_classifier_errors([stable], True, 3) == [],
    )
    check(
        "beta-expected-stable-present",
        len(free_threading_classifier_errors([stable], True, 2)) == 1,
    )
    check(
        "stable-expected-beta-present",
        len(free_threading_classifier_errors([beta], True, 3)) == 1,
    )
    check(
        "declared-family-missing-classifier",
        len(free_threading_classifier_errors([], True, 2)) == 1,
    )
    check(
        "wrong-tier-unstable",
        len(free_threading_classifier_errors([unstable], True, 2)) == 1,
    )
    check(
        "two-tiers-rejected",
        len(free_threading_classifier_errors([beta, stable], True, 2)) == 1,
    )
    check(
        "no-family-no-classifier",
        free_threading_classifier_errors([], False, 2) == [],
    )
    check(
        "no-family-with-classifier",
        len(free_threading_classifier_errors([beta], False, 2)) == 1,
    )
    unrelated = free_threading_classifier_errors(
        ["Programming Language :: Python :: 3.14"], True, 2
    )
    check(
        "unrelated-classifiers-ignored",
        len(unrelated) == 1 and beta in unrelated[0],
        repr(unrelated),
    )

    # Plan 339: the wheel version authority is eggserve-server, not the root
    # [workspace.package] version (which only eggnet-tls inherits).
    aligned = version_alignment_errors("0.5.2", "0.5.2", "0.5.2")
    check("version-aligned", aligned == [], repr(aligned))
    py_drift = version_alignment_errors("0.5.2", "0.2.6", "0.5.2")
    check(
        "version-python-crate-drift",
        len(py_drift) == 1 and "python crate" in py_drift[0],
        repr(py_drift),
    )
    pyproject_drift = version_alignment_errors("0.5.2", "0.5.2", "0.2.6")
    check(
        "version-pyproject-drift",
        len(pyproject_drift) == 1 and "pyproject.toml" in pyproject_drift[0],
        repr(pyproject_drift),
    )
    missing_product = version_alignment_errors(None, "0.5.2", "0.5.2")
    check(
        "version-product-missing",
        len(missing_product) == 1 and "authority" in missing_product[0],
        repr(missing_product),
    )
    old_line = version_alignment_errors("0.1.9", "0.1.9", "0.1.9")
    check(
        "version-0-1-line-rejected",
        len(old_line) == 1 and "0.1.x" in old_line[0],
        repr(old_line),
    )
    both_drift = version_alignment_errors("0.5.2", "0.2.6", "0.2.6")
    check(
        "version-both-surfaces-drift",
        len(both_drift) == 2,
        repr(both_drift),
    )
    check(
        "init-metadata-fallback-ok",
        init_version_errors("0.0.0") == [],
    )
    check(
        "init-no-literal-ok",
        init_version_errors(None) == [],
    )
    hardcoded = init_version_errors("0.5.2")
    check(
        "init-hardcoded-release-version-rejected",
        len(hardcoded) == 1 and "importlib.metadata" in hardcoded[0],
        repr(hardcoded),
    )

    # Plan 343: the PyPI description must be the GitHub README, byte for
    # byte. maturin refuses a readme path outside the project root, so the
    # crate carries a copy and the gate keeps the copy honest.
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        root_readme = tmp_dir / "README.md"
        root_readme.write_bytes(b"# eggserve\n\nshared body\n")
        project_dir = tmp_dir / "crate"
        project_dir.mkdir()

        identical = project_dir / "README.md"
        identical.write_bytes(root_readme.read_bytes())
        check(
            "readme-identical-copy-ok",
            readme_parity_errors("README.md", project_dir, root_readme) == [],
        )
        divergent = project_dir / "OTHER.md"
        divergent.write_bytes(b"# eggserve\n\nstale body\n")
        divergent_errors = readme_parity_errors(
            "OTHER.md", project_dir, root_readme
        )
        check(
            "readme-divergent-copy-rejected",
            len(divergent_errors) == 1
            and "byte-identical" in divergent_errors[0],
            repr(divergent_errors),
        )
        table_errors = readme_parity_errors(
            {"file": "README.md", "content-type": "text/markdown"},
            project_dir,
            root_readme,
        )
        check("readme-table-form-ok", table_errors == [], repr(table_errors))
        inline_errors = readme_parity_errors(
            {"file": "README.md", "content": "# eggserve\n"},
            project_dir,
            root_readme,
        )
        check(
            "readme-inline-content-rejected",
            len(inline_errors) == 1 and "inline content" in inline_errors[0],
            repr(inline_errors),
        )
        missing_errors = readme_parity_errors(
            "ABSENT.md", project_dir, root_readme
        )
        check(
            "readme-missing-file-rejected",
            len(missing_errors) == 1 and "unreadable" in missing_errors[0],
            repr(missing_errors),
        )
        plain = project_dir / "README.txt"
        plain.write_bytes(root_readme.read_bytes())
        plain_errors = readme_parity_errors(
            "README.txt", project_dir, root_readme
        )
        check(
            "readme-non-markdown-rejected",
            len(plain_errors) == 1 and "Markdown" in plain_errors[0],
            repr(plain_errors),
        )
        check(
            "readme-invalid-type-rejected",
            len(readme_parity_errors(123, project_dir, root_readme)) == 1,
        )

    failures = [name for name, ok, _ in results if not ok]
    for name, ok, detail in results:
        suffix = "" if ok else ": " + detail
        print(f"{'ok  ' if ok else 'FAIL'}{name}{suffix}")
    print(
        f"self-test: {len(results)} checks, {len(failures)} failure(s)"
    )
    if failures:
        print("failed: " + ", ".join(failures), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        raise SystemExit(self_test())
    if "--print-version" in sys.argv[1:]:
        raise SystemExit(print_version())
    raise SystemExit(main())
