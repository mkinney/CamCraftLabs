## CamCraftLabs#329 - Labs pages: versioned CSS, JS and wasm links, pages sent with no-cache

**Decided.**
- `scripts/site/versions.py` runs last in `build.sh`. Each relative link of a page to a `.css`, `.js`, `.mjs` or `.wasm` file of the site, and each relative import, `fetch("x")` and `new URL("x", ...)` of a script, gets `?v=` plus the first 12 hex digits of the SHA-256 of the file. A script is hashed after its own imports got their versions, so a change in any imported module reaches the page's `app.js?v=...`. An import cycle stops the build. `versions.py --check` runs in `build.sh` and in `deploy.sh`. It refuses a link with no version or a stale one.
- The labs folder gets an `.htaccess` (`scripts/site/htaccess`, deployed with the `index` item): `Cache-Control: no-cache` and no `Expires` for `.html`, and `AddType application/wasm .wasm`. CSS, JS and wasm keep the server's 30-day cache; their address changes when their content does.
- The workflow deploys in two passes, assets of every item, then pages (`SITE_DEPLOY_PART`). `deploy.sh` sends a tool's assets from a local copy without its `.html` files, so it needs no rsync filter option.
- The post-deploy smoke test also requires each live page to be byte for byte the built page, with `no-cache`, `no-store` or `max-age` of at most 300 s.

**Why.** The server sends CSS, JS and wasm with `max-age=2592000` (30 days) under fixed names. On 2026-12-10 a user saw the new theme buttons (new HTML) with the old style sheet, and the toggle did nothing. A hard reload fixed it ([owner's comment](https://github.com/mkinney/CamCraftLabs/issues/329#issuecomment-7609113041)), so the cause is the cache, not the toggle. The issue asks for content-hash versions, a long cache for the hashed files and a short cache for the pages.

**Dropped.**
- Hashed file names (`style.1a2b.css`): the generated wasm-bindgen glue and the Node tests name the files, and old names would pile up on the server, because the deploy never deletes. A query keeps the names.
- One version for the whole folder: every deploy would make every browser fetch the 100 MB+ SolidCraft design reader again.
- `max-age=31536000, immutable` for versioned requests: Apache can match a query only with `<If>`, and a directive that the host rejects would break the whole folder (HTTP 500). The existing 30-day cache is long enough.
- rsync `--exclude` or `--delay-updates` for the ordering: the deploy tests forbid filter options, and the rrsync on the server might refuse an option that the tests cannot check.

**Cost to change.** Moving the site to another host (CamCraftLabs#338) keeps `versions.py` and swaps the `.htaccess` for the host's header file. A different version form is a change in `versions.py` and the formulas-web fetch pattern in its `test.mjs`.
