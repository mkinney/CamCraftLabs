# Check Haas G167 setting-selector presence

Run the existing checker on your program:

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- --control haas-ngc-mill program.nc
```

`G167 Q1` now warns that P is missing. `G167 P100 Q1` supplies the word.
The library and browser checker use the same binding. The warning cites the
stored page-checked Haas 96-8210 fact, PDF p. 446.

This checks presence only. It does not validate settings, validate P values,
interpret the setting change, or verify machine safety. Expressions are skipped
and reported as unevaluated. A P in a comment or previous block does not count.
