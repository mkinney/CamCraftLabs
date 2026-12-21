# Haas G150 geometry target warning

The post checker warns on Haas NGC mill `G150` without a P word in its block.
It cites the stored page-checked Haas 96-8210 fact at PDF p. 433.

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- --control haas-ngc-mill program.nc
```

`G150 X0 Y0 Z-1 Q1` produces `G150 with no P word`.
`G150 P100 X0 Y0 Z-1 Q1` supplies the target word. These are checker inputs,
not machining instructions. The library and browser report use the same binding.

This checks presence only. It does not resolve P100, validate the contour or
other cycle arguments, or establish machining safety. Even zero, negative and
fractional P values count as present. A P in a prior block or comment does not.
Expression blocks are listed as unevaluated.
