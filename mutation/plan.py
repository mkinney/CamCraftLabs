"""Plan of the mutation check (CamCraftLabs#55): which crates a PR touches, in
which order, and when a crate is skipped. Original design; the safety-crate
list is the one named in the issue. No outside source."""

from dataclasses import dataclass

# Safety paths first, in this order (the issue names them).
SAFETY = ("motion", "pathkernel", "sim", "post", "gcode", "cl")


# The maintainer's model files: never checked out, never read. A crate whose
# tests name this path cannot run here and is skipped.
PRIVATE_DATA = "testdata/models"


def private_data_reason(grep_files: str) -> str:
    """`git grep -l` output -> the reason to skip a crate that reads the models."""
    n = len([x for x in grep_files.splitlines() if x.strip()])
    return f"{n} test file(s) read {PRIVATE_DATA}, which this check does not use"


@dataclass(frozen=True)
class Limits:
    """Bounds of one run. The defaults come from the trial (B-mutation-trial)
    and the replay table in docs/mutation-check.md."""

    max_mutants: int = 60 # more mutants than this in one crate: skip it
    max_diff_lines: int = 1500  # a bigger source diff in one crate: skip it
    pr_seconds: int = 20 * 60  # wall time of all crates of one PR
    timeout_multiplier: float = 2.0  # cargo-mutants test timeout over baseline
    min_test_timeout: int = 20  # seconds


def is_test_path(path: str) -> bool:
    """True for a test file: the check mutates product code only."""
    name = path.rsplit("/", 1)[-1]
    return (
        "/tests/" in path
        or name in ("tests.rs", "test.rs")
        or name.endswith(("_tests.rs", "_test.rs"))
    )


def touched_crates(numstat: str) -> dict:
    """`git diff --numstat` text -> {crate: [(path, added, deleted)]} for the
    product source (`crates/<crate>/src/**.rs`) that changed."""
    out: dict = {}
    for line in numstat.splitlines():
        parts = line.split("\t")
        if len(parts) != 3 or not parts[0].isdigit() or not parts[1].isdigit():
            continue  # a binary file shows "-"
        path = parts[2]
        pieces = path.split("/")
        if len(pieces) < 4 or pieces[0] != "crates" or pieces[2] != "src":
            continue
        if not path.endswith(".rs") or is_test_path(path):
            continue
        out.setdefault(pieces[1], []).append((path, int(parts[0]), int(parts[1])))
    return out


def order(crates) -> list:
    """Safety crates first (in SAFETY order), then the others by name."""
    names = sorted(crates)
    safe = [c for c in SAFETY if c in names]
    return safe + [c for c in names if c not in SAFETY]


def is_safety(crate: str) -> bool:
    return crate in SAFETY


def skip_reason(diff_lines: int, mutants: int, limits: Limits):
    """None to run, or the plain reason to skip a crate."""
    if diff_lines > limits.max_diff_lines:
        return f"source diff of {diff_lines} lines is over the limit of {limits.max_diff_lines}"
    if mutants > limits.max_mutants:
        return f"{mutants} mutants are over the limit of {limits.max_mutants}"
    if mutants == 0:
        return "no mutants in the changed lines"
    return None


def exit_note(code: int, out_name: str) -> str:
    """cargo-mutants's exit code -> a note ('' when the run was normal).
    Its book: 0 all caught, 2 some missed, 3 some timed out (normal results);
    1 usage error, 4 the unmutated baseline failed."""
    if code in (0, 2, 3):
        return ""
    if code == 4:
        return f"the tests fail without any mutant (baseline); see {out_name}/"
    return f"cargo-mutants failed (exit {code}); see {out_name}/"


def package_name(cargo_toml: str):
    """The `name` of the [package] table, or None."""
    in_pkg = False
    for raw in cargo_toml.splitlines():
        line = raw.strip()
        if line.startswith("["):
            in_pkg = line == "[package]"
        elif in_pkg and line.startswith("name"):
            _, _, val = line.partition("=")
            return val.strip().strip('"') or None
    return None
