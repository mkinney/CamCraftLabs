# Browser checker failures

The post checker page reports `Cannot check` when its JavaScript check fails,
including a rejected allocation before WebAssembly runs. Findings and coverage
from the previous check are cleared. An older failed check cannot replace the
status of a program edited while it was running.

Keep the program and machine limits in the form and try Check again. For memory
failures, reduce the input or use the CLI. A failure produces no checking result.

Build the existing page with `sh crates/postcheck-web/build.sh target/postcheck-web`.
Run the handler regression with:

```sh
node crates/postcheck-web/web/test-app-failure.mjs
```

This harness runs the real page handlers with an injected failing checker and a
minimal DOM; it does not require a browser or claim to reproduce real memory
exhaustion. The built-page WebAssembly tests remain in `web/test.mjs`.

Fold-in target: CamCraft's post checker browser adapter, with no new dependencies.
Draft CamCraft issue: handle rejected browser checks without leaving a pending
status, and retain the stale-result guard. This completes only the browser error
boundary of CamCraftLabs#663; broader control coverage and integration remain.
