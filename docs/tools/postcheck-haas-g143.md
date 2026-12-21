# Haas G143 offset selector warning

The post-checker warns when a Haas NGC mill G143 block omits H:

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- \
  --control haas-ngc-mill program.nc
```

`G143 Z1` produces `G143 with no H word`, citing the stored page-checked
Haas 96-8210 fact at PDF p. 431. `G143 H1 Z1` supplies the selector.
The existing library and browser report use the same binding.

This tests presence in the same block. Earlier H words do not satisfy it.
Zero, negative and fractional values count as present; offset validity,
geometry and machine safety are not checked by this warning. Expression
blocks remain listed as unevaluated. No rule is added for other controls.
