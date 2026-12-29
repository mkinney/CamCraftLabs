---
issue: 1530
summary: "nc2sc and pdf2sc on Cloudflare Pages: the files of each version stand in a folder named by the commit, found through `<base>` (their policy gets `base-uri 'self'`), and are sent with `no-cache`, not a year's `immutable`; after a deploy each file is compared with the release"
---

## CamCraftLabs#1530 - A tool page stays whole while it is updated

**Decided.**

- When the site is staged for Pages, `scripts/site/tool_versions.py` moves the files of a taken page to `<tool>/<first 12 digits of the commit>/`. `index.html` stays at `<tool>/`, so the address does not change, and gets `<base href="<version>/">`. The files are byte for byte those of the tool's release. Links that lead out of the folder are written again to lead where they led.
- The page's Content-Security-Policy gets `base-uri 'self'` in place of `'none'`, because `'none'` stops every `<base>`. Nothing else in it changes. The page can still take no script and no address from another host.
- `_headers` sends everything below `/nc2sc/` and `/pdf2sc/` with `no-cache`. An unchanged file answers 304.
- `pages_check.py` asks for each of these files after a deploy at the address that the page names, and compares it with the file that was deployed.

**Why.** A deploy does not reach every address at the same moment. On 2026-12-28 `index.html` of pdf2sc was new while `save.js?v=<new commit>` still gave the old text, with a year's `immutable`. A browser that got that pair kept the page broken. With a folder for each version, the build before can only answer "not found", never an old file. `_headers` goes by the address and not by the answer, and we have not established that Pages leaves a year's header off a "not found". So a long cache in the version folder could bring the same fault back. `scripts/site/tool-update-test.mjs` plays that minute in Chrome, also in the old layout, where the page stays broken.

**Dropped.**

- *Files first, `index.html` last.* A Pages deploy is one upload of the whole site. Two deploys would need the old pages again, and with one folder the old page would then name new files.
- *Writing the folder into the names in the scripts.* A name in a script can be meant from the page or from a worker, and the text does not say which. `<base>` leaves that to the browser and the scripts as they were tested.
- *The version folder with a year's cache.* See above. The cost of not having it: the browser asks for each script again at each visit, more than 100 small requests for pdf2sc.

**Limits.** In the minute of the deploy the page can still fail to start; opening it again mends it. The pages that are built here (machinability, moldability, the checkers, formulas) keep their content hash and the year's cache of CamCraftLabs#329 and CamCraftLabs#338. The same minute can reach them, and this does not change it: a `no-cache` for them would undo the long cache that the owner asked for in CamCraftLabs#329, so it is the owner's choice.

**Cost to change.** `tool_versions.py`, its call in `pages.py`, and two rules in `pages_headers`. A new tool with `repo` needs a rule there too; a test asks for it.
