# nc-lint web

A static page that checks a G-code program with nc-lint in the browser (CamCraftLabs#27). The engine (`camcraft-nclint`, with its built-in rule files) is compiled to WebAssembly. The program is read in the page and never sent anywhere; the site needs no server.

## Build and test

Needs Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`) and Node 20 or later for the test. No other tool and no npm package.

    sh crates/nclint-web/build.sh target/nclint-web
    node crates/nclint-web/web/test.mjs target/nclint-web
    cargo test -p nclint-web

The smoke test needs Node 22 or later (its built-in WebSocket) and a Google Chrome or Chromium install, and no package either: it serves the build, opens the page in headless Chrome over the DevTools protocol, and checks what a person checks by hand. Point it at another browser with `--chrome <path>` or `CHROME_PATH`.

    node crates/nclint-web/web/smoke.mjs target/nclint-web

It checks the three things the manual browser check of CamCraftLabs#96 recorded: the control picker lists every built-in rule set, equal to the engine's own list; the program with seeded faults shows the findings on lines 5 and 6 with document and page; and every control in the picker lints the program. It also fails on any console error or CSP violation, so the page stays upload-free in a real browser on the paths the smoke test drives.

To look at it, serve the folder with any static server and open it (the page needs `fetch`, so not `file://`):

    python3 -m http.server -d target/nclint-web 8080

The CI workflow, the `nclint_page` job of [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) (CamCraftLabs#860 folded it from `nclint-web.yml`), does all of this and keeps the build as an artifact.

## What is in the page

Control picker (every built-in rule set: one for each file in [`rules/generated/`](../rules/generated)), sorted by maker and then by title, both case-insensitive, grouped by maker with `<optgroup>`, starting on the Fanuc 0i-F machining-centre set, with the number of controls beside it (CamCraftLabs#520; `controls()` returns `[{id, title, maker}]` in that order). File drop or paste, findings with line, rule, message, document and page, a link to the rule file of the control, why it matters, and the suggested fixes. For a wire EDM control, three more fields (machine, part thickness, setup) and the [taper check](wire-taper-check.md) under the findings (`web/taper.js`, CamCraftLabs#1086). A button loads a program with seeded faults. The page text has the provenance, "not affiliated with any control maker or CAM vendor", and "findings are advice, not a guarantee".

No-upload and no-tracking are held by a Content-Security-Policy (`default-src 'none'`, `connect-src 'self'`, `form-action 'none'`), no external script, font or image, and a test that scans `index.html`, `app.js`, `glue.js`, `files.js` and `taper.js` and fails on an external script, a loosened policy, or the common request and navigation calls (a text scan: it is a guard, the policy is the real limit). Text is put in the page with `textContent` only.

## Interface of the module

No wasm-bindgen: `input_buffer(n)`, `controls()`, `machines()`, `lint(control_len, program_len)`, `taper(request_len, program_len)` and `output_ptr()` over one shared buffer each way (`crates/nclint-web/src/abi.rs`); `web/glue.js` wraps it.

A program may have at most 64 MB (CamCraftLabs#379). The page looks at a file's size before it reads it (`web/files.js`), and `input_buffer` refuses more than that before it takes memory: it returns a null address, and `glue.js` gives an error answer. That also covers a pasted program.

## Deployment

Live at https://labs.craftydevs.org/nclint-web/ (evaluation build, on Cloudflare Pages since CamCraftLabs#338). Publishing is OK'd ([decision](decisions/88-publishing-ok.md)). Build with `scripts/site/build.sh`; CI deploys it ([evaluation-site.md](evaluation-site.md), [site-deploy.md](site-deploy.md)). After a deploy, open the page, press "Load a program with seeded faults", and check that the Fanuc 0i-F set reports findings on lines 5 and 6. The CI smoke test runs this flow on every build (CamCraftLabs#96).

Two facts a deploy depends on:
- The server must serve `.wasm` as `application/wasm`; with a wrong type the page falls back.
- The rule links use `NCLINT_WEB_REF`, which defaults to `HEAD` in `crates/nclint-web/build.sh`. Build only from a pushed commit, or the rule links return 404.

Since CamCraftLabs#89, a push to `main` deploys the site from GitHub Actions (workflow `labs-site`).

Parts of the program that the rules did not read (a macro statement, an address given twice, a word that cannot be read, line ends of CR alone, no block at all) are listed below the findings as "not checked", and the status line counts them, so such a program never reads as clean.
