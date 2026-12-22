---
issue: 27
summary: "nc-lint web: engine as WebAssembly with a hand-written C interface, plain HTML and JS, CSP plus a test for no upload, built and tested in CI, deployment steps written and not run"
---

## CamCraftLabs#27 - nc-lint web: a browser linter (WebAssembly)

**Decided.** A new crate `nclint-web` builds `camcraft-nclint` to `wasm32-unknown-unknown` as a `cdylib` with a plain C interface (shared input buffer, `controls()`, `lint()`, `output_ptr()`), and returns JSON. The page is plain HTML, CSS and ES modules, no framework and no npm. The rule data is the engine's built-in JSON rule sets, so the page has every merged rule set (Fanuc 0i-F, Grbl, Haas, LinuxCNC, Mach4, PathPilot). The "link to the rule's fact" is a link to the control's rule file in the repository. Privacy is held by a Content-Security-Policy and by a Node test that scans the page for any other request. The build and the page test run in CI (`nclint-web.yml`); nothing is deployed, and the steps for craftydevs.org are in `docs/nclint-web.md`.

**Why.** The engine already compiles to WebAssembly with no change, so the page adds no new dependency (`serde_json` is in the workspace). A hand-written interface is about 70 lines and keeps the build to `cargo build` plus a file copy, which a reviewer can read in full. The CSP makes "nothing leaves your computer" something the browser enforces, not only a sentence.

**Dropped.** `wasm-bindgen` and `wasm-pack` (a new dependency and tool for a four-function interface). A JavaScript framework or bundler (no build step wanted, nothing to audit). A per-fact page (facts are not published as pages yet; the link goes to the rule file). Deployment to craftydevs.org (the maintainer's decision; needs his OK for the CamCraft name). A headless-browser test (Node runs the same `.wasm` through the same `glue.js`; the DOM code is thin and uses `textContent` only). The Content-Security-Policy as an HTTP header (a static host may not allow it; the meta tag works anywhere).

**Fix round.** The PR says `Refs #27`, not `Fixes`: the issue stays open until the maintainer has opened the page in a browser (not done here). The scan also covers `location.href =` and `location.replace(`; it is a guard, the CSP is the limit.

**Cost to change.** Moving to `wasm-bindgen` replaces `abi.rs` and `glue.js` only; the JSON shape and the page stay. A new control appears in the page after a rebuild. A per-fact link needs fact pages and a change to `fact_url` in `report.rs`.
