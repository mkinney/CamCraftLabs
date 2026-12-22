# Haas circular-pocket radius warnings

The post checker warns when a Haas G12 or G13 block has no I word, citing
96-8210, PDF p. 368. Run the existing CLI from the repository:

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- \
  --control haas-ngc-mill program.nc
```

`G12 Z-1 F100` warns `G12 with no I word`. `G13 I5 Z-1 F100`
has no missing-radius warning. The same bindings serve the library and browser
report. An I in a preceding block or a comment does not satisfy this check.

This checks presence only, not radius validity, tooling or the pocket path.
Blocks with expressions remain listed as unevaluated. A warning is not proof
that a program is safe to run.
