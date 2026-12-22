# Refuse blank interpreter evidence

Compare an existing checker/interpreter run with:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

Every selected program needs nonblank UTF-8 interpreter output. An empty or
whitespace-only `.canon` file returns status 2 with its path and an instruction
to rerun the interpreter. No program summary is printed and `compare.json` is
neither created nor replaced, even if earlier selected programs have valid
evidence. The source programs and raw evidence remain available for inspection.

Check that the external interpreter actually ran and captured its output, then
rerun the harness into a fresh output directory. An empty file does not establish
that rs274 accepted a program. Do not manufacture a banner to bypass the check.

Nonblank canonical output and interpreter diagnostics keep their existing
comparison behavior. Completed comparisons still return 0 on differences.
This is an evidence-presence check: it does not certify that nonblank output is
complete, authentic or produced by a successful interpreter process. In
particular, it adds no interpreter exit-status record or output grammar check.
LinuxCNC remains an external program in its own container.

The regression suite runs without Docker:

```sh
python3 -I -m unittest discover -s harness/postcheck-rs274 -p 'test_*.py'
```
