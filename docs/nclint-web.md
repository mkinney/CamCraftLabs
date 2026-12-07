# nc-lint web

A static page that checks a G-code program with nc-lint in the browser (CamCraftLabs#27). The engine (`camcraft-nclint`, with its built-in rule files) is compiled to WebAssembly. The program is read in the page and never sent anywhere; the site needs no server.

## Build and test

Needs Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`) and Node 20 or later for the test. No other tool and no npm package.

    sh crates/nclint-web/build.sh target/nclint-web
    node crates/nclint-web/web/test.mjs target/nclint-web
    cargo test -p nclint-web

To look at it, serve the folder with any static server and open it (the page needs `fetch`, so not `file://`):

    python3 -m http.server -d target/nclint-web 8080

The CI workflow [`nclint-web.yml`](../.github/workflows/nclint-web.yml) does the same and keeps the build as an artifact.

## What is in the page

Control picker (every built-in rule set: Fanuc 0i-F, Grbl, Haas, LinuxCNC, Mach4, Tormach PathPilot), file drop or paste, findings with line, rule, message, document and page, a link to the rule file of the control, why it matters, and the suggested fixes. A button loads a program with seeded faults. The page text has the provenance, "not affiliated with any control maker or CAM vendor", and "findings are advice, not a guarantee".

No-upload and no-tracking are held by a Content-Security-Policy (`default-src 'none'`, `connect-src 'self'`, `form-action 'none'`), no external script, font or image, and a test that scans `index.html`, `app.js` and `glue.js` and fails on an external script, a loosened policy, or the common request and navigation calls (a text scan: it is a guard, the policy is the real limit). Text is put in the page with `textContent` only.

## Interface of the module

No wasm-bindgen: `input_buffer(n)`, `controls()`, `lint(control_len, program_len)` and `output_ptr()` over one shared buffer each way (`crates/nclint-web/src/abi.rs`); `web/glue.js` wraps it.

## Deployment to craftydevs.org (for the maintainer's decision)

Nothing is deployed. Publishing needs the CamCraft maintainer's OK first, because the page uses the CamCraft name. When it is given:

1. Build: `sh crates/nclint-web/build.sh target/nclint-web` at a tagged commit of CamCraftLabs, with `NCLINT_WEB_REF=<tag>` set so the rule links name the tag (an unpushed commit gives links that 404; a dirty tree builds, but its links may not match the rules in the build). The output is five files plus the `.wasm` (the `.wasm` is about 0.6 MB).
2. Copy the folder to a `nc-lint/` directory in `mkinney/craftydevs-dashboards` and open a pull request there. The owner of that repository merges and publishes it.
3. The host should serve `.wasm` as `application/wasm` (recommended: the page falls back to a plain fetch of the bytes when the type is wrong). A response header `Content-Security-Policy` from the host would repeat the page's own policy; it is not required.
4. After publishing, open the page, press "Load a program with seeded faults", and check that the Fanuc 0i-F set reports findings on lines 5 and 6.
5. To update: rebuild at the new tag and replace the folder. The rule data is inside the `.wasm`, so a rule change needs a rebuild.

Open for the decision: the page URL, whether the header names CamCraft or only CamCraftLabs, and whether the maintainer wants the build run in the dashboards repository's own CI instead of copying built files.
