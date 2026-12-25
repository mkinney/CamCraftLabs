#!/bin/sh
# Post checker against LinuxCNC rs274 (CamCraftLabs#663): runs camcraft-postcheck on each
# program of a list, runs the LinuxCNC standalone interpreter rs274 (GPL) on the same programs
# as an external program in its own throwaway container (lane/nc-sim-rs274.sh; nothing is
# linked, vendored or installed on the host), and compares the two (compare.py).
#
# usage: harness/postcheck-rs274/run.sh <programs-root> <list-file> <fresh-out-dir> <control> [<ssh-host>|- [<limits.json>]]
#
# <list-file>: one program path per line, relative to <programs-root>.
# <control>: a built-in binding of camcraft-postcheck (linuxcnc, tormach-pathpilot, ...).
# <limits.json>: machine limits for the checker (--limits). rs274 has tools 1 to 1000 in its table, so
# limits with "tools": [[1, 1000]] make the two read the same tool table.
# Writes <fresh-out-dir>/canon/<path>.canon, <fresh-out-dir>/postcheck/<path>.json and
# <fresh-out-dir>/postcheck/compare.json, and prints the comparison. Needs Docker on the host.
set -eu

if [ $# -lt 4 ] || [ $# -gt 6 ]; then
  echo "usage: $0 <programs-root> <list-file> <fresh-out-dir> <control> [<ssh-host>|- [<limits.json>]]" >&2
  exit 2
fi
# Physical paths throughout (cd -P, pwd -P): a logical `..` after a symlink would name a
# different directory than the one the kernel created.
here=$(cd -P "$(dirname "$0")" && pwd -P)
repo=$(cd -P "$here/../.." && pwd -P)
# Sentinel preserves trailing line breaks in the selected program directory.
# Recovery: docs/tools/postcheck-run-root-errors.md.
if ! root=$(cd -P "$1" 2>/dev/null && printf '%s/' "$PWD"); then
  printf 'postcheck: cannot enter program root %s; choose an accessible program directory and retry (docs/tools/postcheck-run-root-errors.md)\n' "$1" >&2
  exit 2
fi
root=${root%/}
# Preserve newlines in both the parent and basename of the selected list. Shell
# dirname/basename substitutions strip them and can select a different sibling.
list=$(python3 -I -c 'import os, sys
sys.stdout.buffer.write(os.fsencode(os.path.realpath(sys.argv[1])) + b"/")
' "$2")
list=${list%/}
# Refuse unreadable or non-UTF-8 lists before reserving output or starting tools.
# Recovery: docs/tools/postcheck-run-list-errors.md.
python3 -I -c 'import sys
from pathlib import Path
try:
    selection = Path(sys.argv[1]).read_bytes().decode("utf-8")
except (OSError, UnicodeError) as error:
    reason = "expected UTF-8" if isinstance(error, UnicodeError) else error.strerror
    print(f"postcheck: cannot read program list {sys.argv[1]}: {reason}; "
          "fix the list and retry", file=sys.stderr)
    sys.exit(2)
if not any(line and not line.startswith("#") for line in selection.split("\n")):
    print("postcheck: no programs selected; add a program path to the list; "
          "see docs/tools/postcheck-empty-list-retry.md", file=sys.stderr)
    sys.exit(2)
' "$list"
# Check selected source files before the expensive tools and output reservation.
# This does not replace the checker read: inputs may change after preflight.
python3 -I -c 'import sys
from pathlib import Path
root, listing = map(Path, sys.argv[1:])
with listing.open(encoding="utf-8", newline="") as source:
    names = dict.fromkeys(line for line in source.read().split("\n")
                          if line and not line.startswith("#"))
for name in names:
    path = Path(f"{root}/{name}")
    try:
        with path.open(encoding="utf-8", newline="") as program:
            for chunk in iter(lambda: program.read(65536), ""):
                pass
    except (OSError, UnicodeError, ValueError) as error:
        reason = ("expected UTF-8" if isinstance(error, UnicodeError) else
                  error.strerror if isinstance(error, OSError) else str(error))
        print(f"postcheck: cannot read program {path}: {reason}; "
              "fix the source and retry; see docs/tools/postcheck-source-input.md",
              file=sys.stderr)
        sys.exit(2)
' "$root" "$list"
# Refuse limits that cannot be read before reserving output; the checker reads what is in them.
limits=${6:-}
if [ -n "$limits" ] && { [ ! -f "$limits" ] || [ ! -r "$limits" ]; }; then
  printf 'postcheck: cannot read machine limits %s; fix the path and retry\n' "$limits" >&2
  exit 2
fi
# Reserve a new run directory atomically. Reusing one can mix earlier interpreter
# evidence with a failed or incomplete run; even an empty existing directory is refused.
# Name inaccessible parents before output reservation or tool startup.
python3 -I -c 'import sys
from pathlib import Path
parent = Path(sys.argv[1]).parent
try:
    parent.mkdir(parents=True, exist_ok=True)
except OSError as error:
    print(f"postcheck: cannot create output parent {parent}: {error.strerror}; "
          "choose a writable directory and retry "
          "(docs/tools/postcheck-output-parent.md)", file=sys.stderr)
    sys.exit(2)
' "$3"
# Use the syscall via Python (already needed for compare.py): some mkdir utilities
# accept an existing directory when concurrent callers race to create it. Python prints
# the physical path of the directory it created, as raw bytes, and every later write goes
# there. A `/` after it keeps a path that ends in a line break whole: command substitution
# strips trailing line breaks, and the `/` is removed after it.
if ! out=$(python3 -I -c 'import os, sys
try:
    os.mkdir(sys.argv[1])
except FileExistsError:
    print("postcheck: output must be a new directory; choose a fresh output path",
          file=sys.stderr)
    sys.exit(2)
except OSError as error:
    from pathlib import Path
    parent = Path(sys.argv[1]).parent
    print(f"postcheck: cannot create output in parent {parent}: {error.strerror}; "
          "choose a writable directory and retry "
          "(docs/tools/postcheck-output-parent.md)", file=sys.stderr)
    sys.exit(2)
sys.stdout.buffer.write(os.fsencode(os.path.realpath(sys.argv[1])) + b"/")
' "$3"); then
  exit 2
fi
out=${out%/}
mkdir -- "$out/postcheck"
control=$4
host=${5:--}

# Give every consumer the same program-only list, including the strict lane.
programs=$out/programs.txt
while IFS= read -r f || [ -n "$f" ]; do
  case $f in '' | '#'*) continue ;; esac
  printf '%s\n' "$f"
done < "$list" > "$programs"
list=$programs
if [ ! -s "$list" ]; then
  echo "postcheck: no programs selected; add a program path to the list" >&2
  exit 2
fi

build_status=0
(cd "$repo" && cargo build -q --release -p camcraft-postcheck --example postcheck) || build_status=$?
if [ "$build_status" -ne 0 ]; then
  echo "postcheck: checker build failed (exit $build_status); checker, interpreter and comparison not run; see docs/tools/postcheck-build-failure.md" >&2
  exit 2
fi
bin=$repo/target/release/examples/postcheck
while IFS= read -r f; do
  case $f in '' | '#'*) continue ;; esac
  mkdir -p "$out/postcheck/$(dirname "$f")"
  status=0
  # Open the report for the group separately: a shell redirection failure can
  # return 1 too, but only a checker process may report completed findings.
  if { "$bin" --control "$control" ${limits:+--limits "$limits"} --json "$root/$f" || status=$?; } > "$out/postcheck/$f.json"; then
    :
  else
    echo "postcheck: cannot write checker report for $f; comparison not run" >&2
    exit 2
  fi
  # Status 1 is a completed report with G-code errors, 3 one with no error in which
  # a part of the program was not checked. Input errors and crashes are failed runs, even if the process managed to write JSON before failing.
  case $status in
    0 | 1 | 3) ;;
    *)
      echo "postcheck: checker failed for $f (exit $status); comparison not run" >&2
      exit 2
      ;;
  esac
done < "$list"

sh "$repo/lane/nc-sim-rs274.sh" "$root" "$list" "$out" "$host"
python3 -I "$here/compare.py" "$root" "$list" "$out/canon" "$out/postcheck"
