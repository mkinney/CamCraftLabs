# camcraft-audit

[All tools](../../README.md#utilities)

An MCP server (stdio) that audits a posted program (`audit_nc`), a saved `.camproj` with its posted program and setup sheet (`audit_project`, 38 rules: tools, operations, setup, feeds and speeds, documentation, posted output) or a toolpath (`audit_toolpath`, over cl-check), and answers in the shared findings form (rule list in the guide). Setup in CamCraft, the headless run and the recorded toolpath run: [docs/camcraft-audit.md](../camcraft-audit.md).

```sh
cargo build --release -p camcraft-audit
target/release/camcraft-audit mcp --root <dir with your files>
```

The headless run against a CamCraft build (`pilot/camcraft-audit/run_pr_build.py`) is recorded in `pilot/camcraft-audit/results/`. A recorded run inside a real CamCraft window waits for CamCraft's external-server wiring (CamCraftLabs#19).
