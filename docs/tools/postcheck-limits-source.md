# Cite the source of machine limits

The post checker refuses machine-limits JSON with an empty or whitespace-only
`source`. Supply a description identifying where the limits came from, such
as your reviewed job setup and its revision. For example:

```json
{"units":"mm","source":"Synthetic demonstration only, revision 1","x":[-10,10]}
```

Save your actual limits as `limits.json`, then run:

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- \
  --control linuxcnc --limits limits.json program.nc
```

The source is copied unchanged into travel, spindle and feed findings.
A `source: need a nonempty description` error means the configuration needs
correcting before the checker can return a report. The same validation
applies to direct Rust callers of `check`, even for an empty program or a
configuration with no numeric limits. This validates presence, not truth;
the caller must establish that the supplied limits apply to the job.
