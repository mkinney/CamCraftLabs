## CamCraftLabs#88 - Support-tiers page on the evaluation site

**Decided.**

- **The support page is a web tool under the #88 rules.** The rule is "only tools that run in the browser have a page and a row" (owner, 2026-12-07). The support-tiers page (CamCraftLabs#39) is a static page that a person reads and filters in the browser; it has no command-line form that a user runs. So its `tools.toml` row gets `web = true` and the index links it, in the group "Review and project tools".
- **Folder `support/`.** `scripts/site/build.sh` runs `support/build_page.py --site <site>/support --commit <sha>` after the index, so `deploy.sh <target>/camcraft/labs support` copies it. The `tools.toml` id of the row `support-tiers` is now `support` (the id is the folder).
- **support-status keeps no row.** Its sections (machines, stages, help asks; CamCraftLabs#40) are part of the same page, and the registry requires one id per row (`tool ids must be unique`). The index row of support-tiers links the whole page.
- **Site form of the page.** `build_page.py --site` writes `index.html`, `style.css` and `filter.js`. The page carries the site banner and the build commit from `scripts/site/sitelib.py` (`banner()`), a link to the index, and keeps the notices "A tier is not a safety certificate" and "A software check is not a cut". No inline style or script: the CSP is the site CSP plus `script-src 'self'`, the same as the nclint-web page. The local form (`--out`, default `site-out/support/index.html`) is unchanged. `build.sh` passes one commit to the index and the support page, so the check sees one build commit.
- **Output check: host names.** A bare dotted name in prose is still a host name unless its last label is a file extension; `cps` (CamCraft posts) and `mch` (CamCraft machines) join the extension list, because the page lists those files by name. In code (`.js`, `.mjs`, `.css` files and the `<script>`/`<style>` parts of a page) a bare name counts only when its last label is a common real top-level domain (`com`, `org`, `net`, `io`, `dev`, `local`, `lan`, `internal`, ...). Before, `.js` and `.css` files skipped the bare-name rule completely, so this is stricter there. URLs, e-mail addresses, `user@host:` targets and home paths are checked in every part of every text file, as before. A protocol-relative URL (`//cdn.example.net/x`) is now caught too; it was missed before.

**Why.** On `main`, `check_site.py` on a site with the support page fails with no banner, no build commit and about 115 false host names: 98 file names (`x.cps`, `x.mch`) and 17 JavaScript member accesses (`d.type`, `r.hidden`). The file names are CamCraft's own file types. In code, `object.member` looks exactly like a host name, so there only a real top-level domain can tell them apart. Tests (`scripts/site/test_check_hosts.py`) prove that `example.org`, `user@host:path`, a URL and a protocol-relative URL are still caught in prose, in an inline script and in a `.js` file, and that `x.cps`, `x.mch` and `d.type` are not.

**Dropped.**

- Removing the filters from the site page to keep "no script": the machine and post filters are the part of the page that runs in the browser. A script file of the same folder makes no external request; the nclint-web page already does the same.
- Inline script with `'unsafe-inline'` in the site CSP: weaker than a file of the same folder.
- Checking every bare name only against a list of real top-level domains: `nc`, `py`, `rs`, `sh` and `md` are both file extensions and country domains, and an unknown suffix (`buildbox.lan2`) would pass. The extension list keeps prose strict.
- Skipping the `<script>` part of a page entirely, as `.js` files did: a host name in code would pass.
- A second row for support-status pointing at the same folder: ids are unique, and two rows for one page say nothing new.

**Not decided here.** Publishing: `docs/support-tiers.md` says the page goes on the owner's site only with the owner's OK and the CamCraft maintainer's OK, because it names CamCraft posts. This PR makes the page deployable; it deploys nothing. Deploy the `support` folder before an index that links it, or the index link is broken on the server.

**Cost to change.** Dropping the page from the index is `web = true` off in `tools.toml` (and the folder stays out of a deploy). The extension and domain lists are two sets in `check_site.py`, each with tests.
