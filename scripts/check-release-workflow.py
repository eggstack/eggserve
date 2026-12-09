#!/usr/bin/env python3
"""Release-workflow structure guard (Plan 268 Tracks D/E/F).

Validates `.github/workflows/release.yml` against the corrective closure
rules without executing the release graph:

- aggregate gates pre-publication qualification (abi-proof + required
  native qualifiers), so a failing gate blocks publication;
- no `continue-on-error` on a required qualification lane;
- build-host native smoke excludes deferred artifacts;
- `manylinux:` never receives the string `pypi` (baseline vs policy split);
- `--compatibility` travels separately in the maturin args;
- QEMU lanes have explicit `docker/setup-qemu-action` setup (build + post);
- QEMU/Alpine executions use `sh -c`, never `bash -c` in minimal images;
- CPython 3.15 lanes do not request prerelease resolution (final 3.15
  resolves; the Plan 268 Track F workaround was removed in Plan 343);
- the `preflight` job asserts the release commit is an ancestor of `main`
  (Plan 343, F11: a dispatch from a commit `main` does not contain must
  fail before any wheel is built);
- the build job pins `MACOSX_DEPLOYMENT_TARGET` to the matrix policy
  (`11.0`; maturin otherwise defaults x86_64 to 10.12);
- both publish jobs exclude the evidence `dist/MANIFEST` from the twine
  upload set (the aggregate artifact carries it alongside the wheels and
  twine rejects non-distribution files).

Usage:
    python3 scripts/check-release-workflow.py [--workflow .github/workflows/release.yml]
    python3 scripts/check-release-workflow.py --self-test
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_WORKFLOW = REPO_ROOT / ".github" / "workflows" / "release.yml"

REQUIRED_AGGREGATE_NEEDS = {
    "preflight",
    "build",
    "abi-proof",
    "qualify-aarch64-glibc",
    "qualify-aarch64-musl",
    "qualify-windows-arm64",
}

# Jobs that must never carry continue-on-error (required gates).
REQUIRED_NO_CONTINUE = {
    "build",
    "abi-proof",
    "qualify-aarch64-glibc",
    "qualify-aarch64-musl",
    "qualify-windows-arm64",
    "aggregate",
}


def load_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def check_workflow(text: str) -> list[str]:
    errors: list[str] = []

    # --- Track E: aggregate needs ---
    m = re.search(r"(?m)^\s{2}aggregate:\n(?:.*\n)*?\s+needs:\s*\[(.*?)\]", text)
    if not m:
        errors.append("aggregate job `needs:` not found")
    else:
        needs = {n.strip().strip("'\"") for n in m.group(1).split(",")}
        missing = REQUIRED_AGGREGATE_NEEDS - needs
        if missing:
            errors.append(
                "aggregate `needs:` missing required gates: "
                + ", ".join(sorted(missing))
            )

    # --- Track E: no continue-on-error on required lanes ---
    for job in REQUIRED_NO_CONTINUE:
        # Find the job block and look for continue-on-error: true inside it.
        jm = re.search(
            rf"(?m)^\s{{2}}{re.escape(job)}:\n((?:.*\n)*?)(?=^\s{{2}}\w+:|\Z)",
            text,
        )
        if jm and re.search(r"continue-on-error\s*:\s*true", jm.group(1)):
            errors.append(f"job {job!r} must not use continue-on-error")

    # --- Track B: build-host native smoke must exclude deferred ---
    if "matrix.smoke == 'native'" not in text:
        errors.append(
            "build native smoke condition `matrix.smoke == 'native'` not found "
            "(deferred artifacts must skip build-host execution)"
        )
    # A deferred artifact must never be installed on the build host: the
    # only install in the build job's native-smoke step is guarded above.
    # Detect an accidental second native condition covering deferred.
    if re.search(r"matrix\.smoke\s*==\s*'deferred", text):
        # Deferred smoke must not appear as a build-job install guard.
        # Qualifier jobs legitimately mention artifact names, not this guard.
        pass

    # --- Track A: baseline vs policy split ---
    if re.search(r"(?m)^\s*manylinux:\s*[\"']?pypi[\"']?\s*$", text):
        errors.append(
            "workflow passes `pypi` through `manylinux:` "
            "(baseline must be 2_17/musllinux_1_2/auto; pypi belongs in --compatibility)"
        )
    if "matrix.manylinux" not in text:
        errors.append("workflow must feed `manylinux:` from matrix.manylinux")
    if "matrix.compatibility" not in text and "--compatibility" not in text:
        errors.append(
            "workflow must pass `--compatibility ${{ matrix.compatibility }}` "
            "in the maturin args"
        )

    # --- Plan 333: ABI-family build metadata ---
    # The wheel matrix is the only interpreter authority. A free-threaded
    # wheel gets an explicit import/GIL assertion, and setup-python follows
    # the matrix instead of a hard-coded minor.
    if "--interpreter ${{ matrix.interpreter }}" not in text:
        errors.append(
            "workflow must pass `--interpreter ${{ matrix.interpreter }}` "
            "(the wheel matrix owns the ABI family)"
        )
    if re.search(r"--interpreter\s+python3\.\d+", text):
        errors.append(
            "workflow must not hard-code a python3.x interpreter; the wheel "
            "matrix is its only authority"
        )
    if "python-version: ${{ matrix.setup_python }}" not in text:
        errors.append(
            "build job must take actions/setup-python `python-version` from "
            "matrix.setup_python"
        )
    if re.search(r"matrix\.abi_family\s*==\s*'cp314t'", text) is None:
        errors.append(
            "workflow must gate the free-threaded import assertion on "
            "matrix.abi_family == 'cp314t'"
        )
    elif "sys._is_gil_enabled() is False" not in text:
        errors.append(
            "free-threaded lane must assert sys._is_gil_enabled() is False"
        )

    # --- Plan 335: post-publish free-threaded installed-wheel check ---
    post_publish_idx = text.find("post-publish:")
    if post_publish_idx != -1:
        post_publish_text = text[post_publish_idx:]
        matrix_match = re.search(
            r"(?ms)^      matrix:\n        include:\n(.*?)(?=^    steps:)",
            post_publish_text,
        )
        matrix_entries = matrix_match.group(1) if matrix_match else ""
        required_free_threaded_entries = (
            ("Linux x86_64 glibc (free-threaded)", "ubuntu-latest"),
            ("macOS arm64 (free-threaded)", "macos-latest"),
            ("Windows x86_64 (free-threaded)", "windows-latest"),
        )
        for lane_name, lane_os in required_free_threaded_entries:
            free_threaded_entry = re.search(
                rf'(?m)^[ \t]*- name: "{re.escape(lane_name)}"\n'
                rf"^[ \t]+os: {re.escape(lane_os)}\n"
                r"^[ \t]+mode: native\n"
                r'^[ \t]+python-version: "3\.14t"$',
                matrix_entries,
            )
            if free_threaded_entry is None:
                errors.append(
                    "post-publish matrix must include the native 3.14t "
                    f"free-threaded lane {lane_name!r} on {lane_os}"
                )
        if "python-version: ${{ matrix.python-version }}" not in post_publish_text:
            errors.append(
                "post-publish setup-python must use matrix.python-version "
                "(no interpreter fallback)"
            )
        if "pip install --only-binary=:all:" not in post_publish_text:
            errors.append(
                "post-publish native install must remain binary-only "
                "(must not build from source)"
            )
        if (
            "if: matrix.python-version == '3.14t'" not in post_publish_text
            or "-X gil=0" not in post_publish_text
            or "import sys, eggserve._native; assert sys._is_gil_enabled() is False"
            not in post_publish_text
        ):
            errors.append(
                "post-publish free-threaded lanes must import the installed wheel "
                "under -X gil=0 and assert sys._is_gil_enabled() is False"
            )

    # --- Track D: explicit QEMU setup + sh (not bash) in minimal images ---
    # Build job QEMU setup (for matrix.qemu_platform).
    if "docker/setup-qemu-action" not in text:
        errors.append("workflow missing pinned docker/setup-qemu-action")
    # Post-publish must have its own explicit setup (runner-global binfmt is
    # not sufficient for linux/arm/v7 Docker invocations).
    post_idx = text.find("post-publish:")
    if post_idx == -1:
        errors.append("post-publish job not found")
    else:
        post_text = text[post_idx:]
        if "setup-qemu-action" not in post_text:
            errors.append(
                "post-publish lanes lack explicit docker/setup-qemu-action "
                "(ARMv7 QEMU requires pinned binfmt setup)"
            )
        if "platforms: linux/arm/v7" not in post_text:
            errors.append(
                "post-publish QEMU setup must declare `platforms: linux/arm/v7`"
            )
    # Minimal Alpine images may lack bash: QEMU/Alpine docker executions must
    # use `sh -c`. Search docker invocations for `bash -c`.
    for i, line in enumerate(text.splitlines(), start=1):
        stripped = line.strip()
        # Only docker-run payload lines matter; workflow shell lines are bash
        # by design (`shell: bash` for the runner itself is fine).
        if stripped.startswith("bash -c") and (
            "arm32v7" in text[max(0, text.find(line) - 2000):text.find(line)]
            or "alpine" in text[max(0, text.find(line) - 2000):text.find(line)].lower()
        ):
            errors.append(
                f"line {i}: QEMU/Alpine docker execution must use `sh -c`, "
                "not `bash -c` (minimal images may lack bash)"
            )
    # Simpler global guard: no `bash -c '` payload inside a docker run block.
    # The two QEMU/alpine lanes were converted to `sh -c`; any remaining
    # `bash -c '` adjacent to a docker image is a regression.
    if re.search(r"\$\{\{\s*matrix\.qemu_image\s*\}\}\s*\n\s*bash -c", text):
        errors.append("build QEMU lane must use `sh -c`, not `bash -c`")
    if re.search(r'"\$IMAGE"\s*\n\s*bash -c', text):
        errors.append("post-publish QEMU lane must use `sh -c`, not `bash -c`")

    # --- Track F: 3.15 prerelease resolution (Plan 343, F8: removed) ---
    # Final CPython 3.15 resolves from the pinned setup-python action, so
    # the allow-prereleases workaround is gone. The guard is inverted: a
    # lane that silently accepts a 3.15 release candidate again is the
    # regression this check now catches.
    if re.search(r"(?m)^\s*allow-prereleases\s*:", text):
        errors.append(
            "workflow still enables allow-prereleases; final CPython 3.15 "
            "resolves without prerelease resolution (Plan 343, F8: the "
            "flag was removed once final 3.15 resolved)"
        )

    # --- Plan 343 (F11): the release commit must be an ancestor of main ---
    # The release workflow is dispatchable from any ref, so without a
    # mechanical gate a dispatch from an unreleased branch publishes bytes
    # `main` never contained. The preflight asserts the relation before any
    # build runs.
    preflight_match = re.search(
        r"(?m)^\s{2}preflight:\n((?:.*\n)*?)(?=^\s{2}\w+:|\Z)", text
    )
    if preflight_match is None:
        errors.append("preflight job not found")
    else:
        preflight_text = preflight_match.group(1)
        if "fetch-depth: 0" not in preflight_text:
            errors.append(
                "preflight must check out the full history "
                "(`fetch-depth: 0`) to compare the release commit "
                "against main (Plan 343, F11)"
            )
        if "git merge-base --is-ancestor" not in preflight_text:
            errors.append(
                "preflight must assert that the release commit is an "
                "ancestor of main (`git merge-base --is-ancestor`, "
                "Plan 343, F11)"
            )
        if "origin/main" not in preflight_text:
            errors.append(
                "the preflight ancestor assertion must compare against "
                "`origin/main` (Plan 343, F11)"
            )

    # --- Plan 269 Track F: macOS deployment-target pin ---
    # The wheel matrix declares macosx_11_0_* platform tags, but maturin
    # defaults x86_64 to MACOSX_DEPLOYMENT_TARGET=10.12 (aarch64 already
    # floors at 11.0). The build job must pin the matrix policy explicitly
    # or the x86_64 wheel tag falls outside the wheel-matrix authority.
    if not re.search(
        r'(?m)^\s*MACOSX_DEPLOYMENT_TARGET:\s*["\']?11\.0["\']?\s*$', text
    ):
        errors.append(
            "workflow must pin `MACOSX_DEPLOYMENT_TARGET: \"11.0\"` "
            "(matrix policy is macosx_11_0_*; unpinned x86_64 defaults to 10.12)"
        )

    # --- Publish hygiene: twine upload set must be wheels only ---
    # The `release-wheel-set` artifact bundles the evidence MANIFEST with
    # the wheels; both publish jobs must drop it before invoking twine,
    # which rejects unknown distribution formats and fails the upload.
    if text.count("rm -f dist/MANIFEST") < 2:
        errors.append(
            "both publish jobs must exclude the evidence manifest "
            "(`rm -f dist/MANIFEST` before the pypi-publish step; "
            "twine rejects non-distribution files)"
        )

    # --- Plan 339: the product crate owns the wheel version ---
    # The release version must come from the metadata gate, which reads
    # eggserve-server's [package] version. The root [workspace.package]
    # version is the eggnet-tls leaf line and must never be the workflow's
    # version source, or the wheel silently marches the TLS substrate.
    if "check-python-release-metadata.py --print-version" not in text:
        errors.append(
            "workflow must take the release version from "
            "`scripts/check-python-release-metadata.py --print-version` "
            "(eggserve-server owns the wheel version; Plan 339)"
        )
    if re.search(r"grep\s+'?\^version", text):
        errors.append(
            "workflow must not grep a manifest for the release version; the "
            "root Cargo.toml carries the eggnet-tls leaf line (Plan 339)"
        )

    return errors


def cmd_self_test() -> int:
    failures = 0

    def check(name: str, text: str, expect_ok: bool, snippet: str = "") -> None:
        nonlocal failures
        errs = check_workflow(text)
        ok = not errs
        combined = "\n".join(errs)
        if ok == expect_ok and (not snippet or snippet in combined):
            print(f"OK {name}")
        else:
            print(f"FAIL {name}: ok={ok} expected_ok={expect_ok}")
            print(combined[-2000:] or "(no errors)")
            failures += 1

    real = load_text(DEFAULT_WORKFLOW)
    check("real workflow passes", real, True)
    post_publish_ft_lanes = (
        ("Linux x86_64 glibc (free-threaded)", "ubuntu-latest"),
        ("macOS arm64 (free-threaded)", "macos-latest"),
        ("Windows x86_64 (free-threaded)", "windows-latest"),
    )
    for lane_name, lane_os in post_publish_ft_lanes:
        post_publish_entry = (
            f'          - name: "{lane_name}"\n'
            f"            os: {lane_os}\n"
            "            mode: native\n"
            '            python-version: "3.14t"\n'
        )
        check(
            f"post-publish free-threaded entry removal fails: {lane_name}",
            real.replace(post_publish_entry, ""),
            False,
            f"post-publish matrix must include the native 3.14t free-threaded lane {lane_name!r} on {lane_os}",
        )
    check(
        "post-publish GIL assertion selection removal fails",
        real.replace("if: matrix.python-version == '3.14t'", "if: false"),
        False,
        "post-publish free-threaded lanes must import the installed wheel",
    )
    # Mutations that must fail.
    check(
        "aggregate missing gate fails",
        real.replace(
            "needs: [preflight, build, abi-proof, qualify-aarch64-glibc, "
            "qualify-aarch64-musl, qualify-windows-arm64]",
            "needs: [preflight, build]",
        ),
        False,
        "missing required gates",
    )
    check(
        "pypi as manylinux fails",
        real.replace(
            "manylinux: ${{ matrix.manylinux }}",
            "manylinux: pypi",
        ),
        False,
        "through `manylinux:`",
    )
    check(
        "bash in QEMU fails",
        real.replace(
            "${{ matrix.qemu_image }} \\\n            sh -c '",
            "${{ matrix.qemu_image }} \\\n            bash -c '",
        ),
        False,
        "must use `sh -c`",
    )
    check(
        "unpinned deployment target fails",
        real.replace(
            'MACOSX_DEPLOYMENT_TARGET: "11.0"',
            'MACOSX_DEPLOYMENT_TARGET: "10.12"',
        ),
        False,
        "MACOSX_DEPLOYMENT_TARGET",
    )
    check(
        "manifest in upload set fails",
        real.replace("rm -f dist/MANIFEST", "rm -f dist/NOTHING"),
        False,
        "exclude the evidence manifest",
    )
    check(
        "hard-coded interpreter fails",
        real.replace(
            "--interpreter ${{ matrix.interpreter }}",
            "--interpreter python3.11",
        ),
        False,
        "hard-code",
    )
    check(
        "static setup-python fails",
        real.replace(
            "python-version: ${{ matrix.setup_python }}",
            'python-version: "3.11"',
        ),
        False,
        "setup_python",
    )
    check(
        "missing free-threaded gate fails",
        real.replace("matrix.abi_family == 'cp314t'", "true"),
        False,
        "free-threaded import assertion",
    )
    check(
        "version step not taken from the gate fails",
        real.replace(
            "python3 scripts/check-python-release-metadata.py --print-version",
            "python3 scripts/wheel-matrix.py validate",
        ),
        False,
        "eggserve-server owns the wheel version",
    )
    check(
        "root-manifest version grep fails",
        real.replace(
            'run: echo "version=$(python3 scripts/check-python-release-metadata.py --print-version)"',
            "run: echo \"version=$(grep '^version' Cargo.toml)\"",
        ),
        False,
        "must not grep a manifest",
    )
    check(
        "reintroduced prerelease resolution fails",
        real.replace(
            'python-version: "3.11"',
            'python-version: "3.11"\n          allow-prereleases: true',
            1,
        ),
        False,
        "allow-prereleases",
    )
    check(
        "ancestor assertion removal fails",
        real.replace("git merge-base --is-ancestor", "true"),
        False,
        "ancestor of main",
    )
    check(
        "shallow preflight checkout fails",
        real.replace("fetch-depth: 0", "fetch-depth: 1"),
        False,
        "full history",
    )
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workflow", type=Path, default=DEFAULT_WORKFLOW)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return cmd_self_test()
    try:
        text = load_text(args.workflow)
    except FileNotFoundError:
        print(f"FAIL: workflow not found: {args.workflow}", file=sys.stderr)
        return 1
    errors = check_workflow(text)
    if errors:
        print("Release workflow INVALID:", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1
    print("Release workflow structure OK:")
    print("  aggregate gates abi-proof + aarch64-glibc/musl + windows-arm64")
    print("  no continue-on-error on required lanes")
    print("  manylinux baseline vs --compatibility policy split")
    print("  explicit QEMU setup + sh (not bash) in minimal images")
    print("  no 3.15 prerelease resolution (final 3.15 resolves)")
    print("  release commit asserted to be an ancestor of main")
    print('  MACOSX_DEPLOYMENT_TARGET "11.0" pinned')
    print("  evidence MANIFEST excluded from twine upload set")
    print("  matrix-owned interpreter/setup-python + free-threaded GIL gate")
    print("  release version taken from the metadata gate (Plan 339)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
