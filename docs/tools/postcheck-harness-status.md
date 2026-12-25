# Checker failures in the rs274 comparison harness

The [post-checker harness](postcheck.md) compares completed checker reports
with LinuxCNC rs274 output. Run it with a new output directory:

```sh
sh harness/postcheck-rs274/run.sh programs programs.txt out/check-1 linuxcnc -
```

The checker example returns 0 for a report without errors, 1 for a report
with G-code errors, 2 for usage or input errors, and 3 for a report without
errors in which a part of the program was not checked. The harness accepts 0,
1 and 3 and continues to the interpreter and comparison. Differences between
completed reports remain non-blocking.

Any other checker status stops the harness with exit 2. Its diagnostic names
the program and checker status; the interpreter and comparison do not run.
This includes an input failure, a missing executable and termination by a
signal, even if the checker wrote report bytes before failing.

If the shell cannot open the checker report (for example, appending `.json`
exceeds the filesystem's filename limit), the harness also stops with exit 2
and names the program. The checker, interpreter and comparison do not run;
a report-opening failure is handled separately from checker finding status 1.

Partial checker output stays in that run's directory for local diagnosis;
it is not a completed comparison. Fix the reported problem and rerun with
another fresh output directory. No output is uploaded by this command.

The status gate does not validate report JSON or the interpreter's own exit
status. The comparator still parses the report, and the existing interpreter
lane retains its own execution behavior. No control rules change here.

Regression checks use synthetic reports and tool stubs:

```sh
python3 -I -m unittest discover -s harness/postcheck-rs274 -p 'test_*.py'
```
