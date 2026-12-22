# Check a Haas G167 setting value word

Run the existing checker against a local program:

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- \
  --control haas-ngc-mill program.nc
```

`G167 P100` produces `G167 with no Q word`, a warning citing Haas
96-8210, PDF p. 446. `G167 P100 Q1` supplies Q. A Q on an earlier
block or inside a comment does not supply it. The library and browser report
use this same built-in binding.

This checks presence only. It does not validate setting numbers, values or
guards, simulate changes, or establish that a program is safe to execute.
Expression blocks are listed as unevaluated. No setting change is performed
by the checker. Remaining work is tracked in CamCraftLabs#663.
