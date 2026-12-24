# Pipe a program into the post checker

The command-line checker accepts `-` for a program on standard input. For example,
check an existing program through a pipe, or give a generator's output to the same command:

```sh
cat program.nc | cargo run --locked -q -p camcraft-postcheck --example postcheck -- --control linuxcnc --json -
```

The checker reads the complete UTF-8 stream before checking it. It applies the same
control binding, optional `--limits`, findings and coverage reporting as for a file.
Text output labels the stream `<stdin>`. JSON has the existing report format.
Exit status is 0 for no error findings, 1 for error findings, 2 for usage or
input errors, including a stream that cannot be read or is not valid UTF-8, and 3
for no error findings when a part of the program was not checked (`skipped_total`
is not 0) or the program has no block. A status of 0 does not mean that each kind
of check has a rule for the control: read the coverage fields too.

Named files and standard input can appear together, in the order to check:

```sh
cargo run --locked -q -p camcraft-postcheck --example postcheck -- --control linuxcnc first.nc - last.nc < generated.nc
```

Select standard input only once. Repeated `-` selectors are refused before any
program is read, because the stream cannot be read again. A file actually named
`-` can be selected as `./-`.

Use `--` after the options to select filenames starting with a dash:

```sh
cargo run --locked -q -p camcraft-postcheck --example postcheck -- --control linuxcnc --json -- --limits
```

Here the program is a file named `--limits`; no limits file is selected. Before
`--`, unknown options are usage errors. After it, every argument is a program
selector, including `-` for standard input. Put all checker options before `--`.
For multiple inputs, JSON output contains one report per line; if a later input
fails to read, earlier reports may already have been printed and the exit status
is 2.

This is the [post checker](postcheck.md) of CamCraftLabs#663. It does not execute
or send the program to a machine.
