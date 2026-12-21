# Check Haas bolt-circle words

Run the existing checker on a local program:

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- --control haas-ngc-mill program.nc
```

`G70` warns that I and L are missing. `G70 I10 L6` supplies both words.
The warnings cite 96-8210, PDF p. 401, through the stored page-checked facts.
The same bindings serve the library and browser report.

This checks same-block presence only. It does not validate the radius, hole
count, geometry, active drilling cycle or machine safety. Expression blocks
remain listed as unevaluated. Other controls receive no G70 word check.
