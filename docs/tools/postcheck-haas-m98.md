# Haas M98 program selector check

The post checker warns when Haas NGC mill `M98` has no P word in the same
block. It cites the stored page-checked Haas Mill Programming Workbook (2015),
PDF p. 133. The shared binding serves the library, CLI and browser report.

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- --control haas-ngc-mill program.nc
```

Our own example input:

```gcode
M98
M98 P100
```

The first line produces `M98 with no P word`; the second supplies the selector.
A P in a comment, after a semicolon, or in an earlier block does not count.

A program path in parentheses right after the code, such as
`M98 (USB0/O00100)`, takes the place of P (stored page-checked NGC mill manual
96-8210 Rev V facts, PDF p. 486). The last part must be a capital `O` with five
digits, with or without `.nc`. Any other text in parentheses is a comment, and
the warning stays. The check does not look for the file.
Lowercase and zero-padded codes are accepted.

This checks numeric presence only. It does not validate program numbers, locate
or execute subprograms, check L repetitions, or establish machine safety.
Expression blocks are explicitly skipped. Other controls retain their own
coverage. No manual text, new dependency or macro implementation is included.
