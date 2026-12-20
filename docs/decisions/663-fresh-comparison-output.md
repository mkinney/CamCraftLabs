---
issue: 663
summary: "The postcheck comparison harness reserves a new output directory for each run"
---

## CamCraftLabs#663 - Fresh evidence for each interpreter comparison

**Decided.** The Labs comparison harness creates its output directory with a single
exclusive `os.mkdir` call through Python, before building or running either checker.
Python is already required by the comparison. The reservation does not depend on a
shell `mkdir` utility's handling of concurrent creation. An existing output path,
including an empty directory, is an invocation error (exit 2). Parent directories may
already exist. Partial evidence from failed runs stays in place; retries use a new path.
Every later write goes to the physical path of the directory that was created, passed
back whole (as bytes, with a closing `/` so that a trailing line break in the name is
not stripped by the shell).

**Why.** `mkdir -p` previously accepted an earlier run's output. The interpreter lane
and checker write individual files, so a failed or incomplete rerun could leave a mix
of old and new evidence. A comparison used to evaluate machine-output checks must
keep those runs distinct. This follows our own harness behavior and synthetic tests;
no control or interpreter implementation is used as a source.

**Dropped.** Deleting an existing directory would destroy evidence. Checking existence
before `mkdir -p` would allow two concurrent callers to select the same directory.

**Cost to change.** Callers that precreate the output directory must instead pass an
unused child path. The existing CI paths already do so. Report schemas and the policy
of not failing on checker/interpreter differences stay the same. The harness stays in
Labs; this adds no dependency or CamCraft runtime code.
