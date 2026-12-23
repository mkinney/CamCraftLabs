---
issue: 1132
summary: "Text files keep LF in every clone, the product crates are tested on Windows each night, and tests of tools that need Linux programs are skipped there with a reason"
---

## CamCraftLabs#1132 - The tests on Windows

**Decided.**

- `.gitattributes` gives every text file LF in every clone, and names the binary files. A new kind
  of binary file needs a line there; `scripts/layout/test_line_ends.py` says which.
- The `windows` job of `nightly.yml` tests the product crates each night. It never runs on a pull
  request (CamCraftLabs#1125). By hand it also tests the rest of the workspace:
  `gh workflow run nightly.yml --ref <branch> -f lane=windows`. The input `lane` starts one lane;
  without it a run by hand starts all of them, as before.
- The job takes `sh` off the PATH before the tests. GitHub's Windows has the Unix programs of Git
  on it, an ordinary Windows does not, and with them the job would pass where a user's clone fails.
  The stand-ins of the `machinability` tests run with the `sh.exe` in Git's own folder.
- A test of a tool that needs a Linux program has `#[cfg_attr(windows, ignore = "<why>")]`, so
  `cargo test` prints the test with its reason. A test of a product crate is not skipped: the
  product is fixed.
- `MACHINABILITY_SOLIDCRAFT` and `MACHINABILITY_READER` are still split on spaces, but `"..."`
  keeps its spaces, and a line that is the path of a file is that program. A `\` is a plain
  character.
- `formulas::chord_length` takes a chord error up to 4 rounding steps (4 × 2^-52, relative) above
  the radius as the radius. More is refused, as before.

**Why.** The first run on Windows failed 449 tests, 402 of them only because Git's default there
writes CRLF. The chord error of a half circle is the radius, but the sine of Windows rounds it to
the next number above, and the inverse then refused its own function's answer. A program under
`C:\Program Files`, or a file of a user whose name has a space, could not be named in the two
variables at all.

**Dropped.** The Windows job in the pull request workflow: CamCraftLabs#1125 is about too many jobs
there. A cache for the job: a Windows target folder would push out the caches of the pull requests.
`\` as an escape in the variables: it separates the folders of a Windows path. Asking contributors
to set `core.autocrlf=false`: each new clone would fail again.

**Cost to change.** The job is one block in `nightly.yml` and one entry in
`scripts/workflows/lanes_nightly.py`.
