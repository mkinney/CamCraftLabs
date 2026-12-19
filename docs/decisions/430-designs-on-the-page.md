---
issue: 430
summary: "the machinability page checks SolidCraft designs (`.sc`, `.solidcraft`) again, which reverses the file reading of CamCraftLabs#330: one shared `design-reader/` folder for the Labs pages, fetched with the first design; the engine in a web worker with time limits and as gzip parts under Cloudflare Pages' 25 MiB; the plugin pointer is a tip; a design's machining intent goes into the settings and is used at once; CI caches the built engine (about 40 MB) and runs the native reader tests on pull requests only when the reader changes"
---

## CamCraftLabs#430 - the Labs pages open SolidCraft designs again, with one shared reader

**Decided.**

1. **The machinability page checks `.sc` and `.solidcraft` as well as `.step` and `.stp`**, dropped or chosen. The owner, 2026-12-11: *"yes they should both open sc files"* ([CamCraftLabs#430](https://github.com/mkinney/CamCraftLabs/issues/430)). This reverses items 1 and 2 of [330-step-only-page.md](330-step-only-page.md), and the "unused by the page" of its item 3. Its item 4, the short text at the top of the page, stays. The design becomes STEP in the browser through `crates/machinability-sc` (CamCraftLabs#255), nothing is uploaded, and the STEP is checked like any other. The sentence that sent people to the plugin is now a tip.
2. **One reader for every page.** The machinability build has a folder `design-reader/`: `design.js`, its worker, the glue and the engine. A page imports `design.js` when the first design is dropped. The moldability page (CamCraftLabs#428) is to import `../machinability/design-reader/design.js`, so the site has, and a browser keeps, one copy.
3. **The engine runs in a web worker with time limits**: 60 s without a sign of life while it loads, 120 s for one design. Over a limit the worker is stopped, the page says so in one sentence, and the next design starts a new one. The limits are our own, round numbers; the largest test design takes a small part of them.
4. **The engine is sent as gzip parts of at most 24 MiB** (`engine.<n>.bin`), unpacked by the browser's own `DecompressionStream`. The module is about 152 MB and Cloudflare Pages (CamCraftLabs#338) refuses a file over 25 MiB.
5. **The machining intent of a dropped design** (CamCraftLabs#396) goes into the page's settings and the design is checked with them at once. The page no longer asks for the STEP export.
6. **CI keeps the built engine, not the build.** The composite action `.github/actions/design-reader` caches the engine (about 40 MB) under a hash of its sources, for the three jobs that build the page. The `design-reader` job builds SolidCraft natively on a pull request only when the reader or the workflow changes, and always on main; it has no debug data, no second clippy run for wasm32, and only main saves its cache.
7. **A link to a design is checked too.** The link box and `?url=` (CamCraftLabs#429, merged first) give the file to the function that a drop calls, so a linked design takes the same path and there is no plugin pointer in place of a result. That page's policy allows `https:` requests, so `web/page-scan.mjs` now reads the scripts of `design-reader/` as well: they fetch only their own files.

**Why.**
- *Worker.* In 255 the engine ran on the page's own thread: the page stood still while a design was read, and a design that did not end would have hung the tab. The issue asks for "a plain error, no hang"; only a worker can be stopped.
- *CI time.* The `design-reader` job took 73 of 75 minutes because its cache was 7.2 GB of GitHub's 10 GB for the whole repository, so it was pushed out and the job built SolidCraft three times. Measured on this PR: the `page` job 4 minutes with the engine in the cache; the native job 32 minutes in full, without a cache of the new build.
- *Lighter on pull requests.* The `page` job runs every test design through the built reader on every pull request (`web/test-designs.mjs`), so the native run adds something only when the reader itself changes.

**Dropped.**
- *Revert CamCraftLabs#330 as its file describes.* It would bring back the 152 MB file that Pages refuses, the reader on the page's thread, and the long text.
- *A reader in each page's folder.* Two copies to build, send and keep in step.
- *The engine as a release asset or on another host.* Another place to publish and trust, and the page's policy allows its own site only.
- *Brotli.* Smaller, but browsers cannot unpack it from a script everywhere, and Pages limits the size of the stored file, not of the sent one.

**Partial.** A fix on the page changes the STEP made from the design, not the design; thread and hole data of a design are not read yet (as in 255).

**Cost to change.** A new SolidCraft version is the `rev` in `crates/machinability-sc/Cargo.toml` and its lock: the cache key changes with them, and the first run after it builds the engine (22 minutes when measured). Another page that reads designs needs one import and the `createDesignReader()` call of `web/design-file.js`. To take designs off the page again, remove the design path of `app.js` and the line of `build.sh` that builds the reader.
