# Blank program evidence

The standalone comparator `harness/postcheck-rs274/compare.py` returns status 2
when a selected source program is empty or contains only whitespace. The error
names the file and asks for regenerated source and fresh checks. It prints no
comparison summaries and leaves any existing `compare.json` unchanged, even if
an earlier program in the selection has valid evidence.

Regenerate the intended posted program, inspect that it contains the intended
text, then rerun `harness/postcheck-rs274/run.sh` using a fresh output directory.
Do not reuse interpreter or checker evidence from before regeneration.

Nonblank programs without motion remain supported. This check does not prove
that a program is valid or that an interpreter completed; completed differences
remain non-blocking. See the [checker guide](postcheck.md) for the full workflow.
