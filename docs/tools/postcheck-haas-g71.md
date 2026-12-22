# Haas G71 bolt-hole arc words

The post checker warns when a Haas NGC mill G71 block omits I (radius),
K (angular spacing) or L (hole count). Each warning cites the stored
page-checked Haas 96-8210 Rev V fact at PDF p. 402.

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- --control haas-ngc-mill program.nc
```

For example, `G71 I10 L6` warns about K; `G71 I10 K15 L6` supplies all
three words. The library and browser checker use the same bindings.
Words in preceding blocks or comments do not supply missing words.
Numeric values count as present, including zero, negatives and fractions;
this check does not validate their ranges, hole locations, cycles or safety.
Expression blocks remain explicitly unevaluated. No hole pattern is executed.
