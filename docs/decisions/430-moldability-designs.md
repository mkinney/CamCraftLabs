---
issue: 430
summary: "the moldability page checks SolidCraft designs (`.sc`, `.solidcraft`) too, with the machinability page's one `design-reader/` folder, and takes a part or a design from a link (link box and `?url=`, the same `link.js` as CamCraftLabs#429), so its policy now allows `https:` requests, held to the one plain GET of `link.js`; replaces \"a design is not read\" and \"its own files only\" of the CamCraftLabs#428 decision"
---

## CamCraftLabs#430 - the moldability page opens SolidCraft designs and links

Follows [430-designs-on-the-page.md](430-designs-on-the-page.md), which did the same for the machinability page and made the shared reader.

**Decided.**

1. **The moldability page checks `.sc` and `.solidcraft` as well as STEP and STL**, dropped, chosen or from a link. The owner, 2026-12-11: *"yes they should both open sc files"* ([CamCraftLabs#430](https://github.com/mkinney/CamCraftLabs/issues/430)). This replaces "A SolidCraft design is not read; the page points to the plugin" of [428-moldability-web.md](428-moldability-web.md). The sentence about the plugin is now a tip. Nothing is uploaded, and the 64 MB limit of CamCraftLabs#379 holds for designs too.
2. **It uses the machinability page's reader where it is**: `import("../machinability/design-reader/design.js")`, with the first design and not before. The site has one copy, and a browser that fetched the engine for one page has it for the other. The code that loads it is shared too (`crates/machinability-web/web/design-step.js`); each page names the folder in its own `design-file.js`.
3. **The page has the link box and `?url=` of CamCraftLabs#429**, because CamCraftLabs#430 asks for designs through it on both pages. So its policy now allows `https:` requests, which replaces "requests to its own files only" of the CamCraftLabs#428 decision. [429-open-from-link.md](429-open-from-link.md) holds for this page as it is: the same `link.js`, public files only, no cookies, no referrer, SolidCraft Workshop pages still switched off. `page-scan.mjs` holds its build to that one request and scans the reader's scripts.

**Why.** The engine is about 39 MB to fetch; a copy in each page's folder would be sent and kept twice. The findings of a design are those of its STEP export: `crates/moldability-web/web/test-designs.mjs` checks every case of `data/mold/expected.json` that way.

**Dropped.**
- *A copy of the reader in the moldability build.* The build alone then reads designs, but the site has two engines.
- *A shared folder at the root of the site.* It would move an address that browsers already keep, and the deploy copies one folder for each tool.

**Partial.** A design's mold settings (material, pull) are not taken from the design: only the machinability plugin keeps an intent in it.

**Cost to change.** Moving the reader: the one path in each page's `design-file.js`, and the `reader` argument in `page-scan.test.mjs` and the moldability `test.mjs`. The moldability build alone has no reader beside it, so a design there gets "the design reader did not load"; `crates/moldability-web/build.sh` says how to put one there. A deploy of the moldability folder by itself uses the reader that the site already has.
