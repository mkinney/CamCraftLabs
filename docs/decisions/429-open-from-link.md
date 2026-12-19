---
issue: 429
summary: "machinability web and moldability web take a part from a link (link box and `?url=`, one `link.js` for both): each page's policy allows `https:` requests, held to one plain GET in `link.js` without cookies or referrer; no server of ours, a site that refuses gets \"download it, then drop it here\"; SolidCraft Workshop model pages are built on the Workshop's documented public index but switched off until its maintainers agree"
---

## CamCraftLabs#429 - machinability and moldability web: a part from a link

**Decided.**

1. **The page's policy allows `https:` requests** (`connect-src 'self' https:`, was `'self'`). A link can name any public site, so a list of hosts cannot work. Scripts still come from the page's own site only, forms stay off, and `web/page-scan.mjs` holds what the policy no longer does: one `fetch` in one file (`web/link.js`), a plain GET with `credentials: "omit"` and `referrerPolicy: "no-referrer"`, no body, and two fixed addresses. The site check (`scripts/site/check_site.py`) lets `link.js`, and no other file, name those two hosts.
2. **Nothing goes through a server of ours.** The browser asks the other site itself. When that site does not allow it (CORS), the page says so and asks the person to download the file and drop it. A browser gives the same error for "not allowed" and "no answer", so the message names both.
3. **The file then goes the way of a dropped file** (`useFile`), so types, the 64 MB limit (CamCraftLabs#379) and the messages are the page's own. The type is checked by name before the request; the size by `Content-Length`, and again while reading, because a site may state none.
4. **SolidCraft Workshop model pages are built but switched off** (`WORKSHOP_AGREED` in `web/link.js`). The issue says to use only public, documented endpoints and to ask the Workshop's maintainers before relying on them. The endpoint is public and documented: `GET /api/index.json`, "Public API (JSON, no sign-in)" in [workshop-docs AGENTS.md](https://github.com/tangency-labs/workshop-docs/blob/HEAD/AGENTS.md). The maintainers have not been asked yet. Until they agree, a Workshop link gets "Download the model there, then drop it here" and no request is made.
5. **With the switch on**, the page takes the newest version that is not withdrawn, its STEP file if the index lists one, else its design, only from the Workshop's own host, and checks the file's SHA-256 against the index.
6. **The moldability page (CamCraftLabs#428) gets the same box and `?url=`, with the same policy and the same `link.js`**, copied by its `build.sh` (one source). Items 1 to 5 hold for it as they are: the same page scan runs on its build, and its own file rule (`notChecked` in `mold-files.js`) says which files it takes: STEP, STL and, since CamCraftLabs#430, SolidCraft designs ([430-moldability-designs.md](430-moldability-designs.md)).

**Why.** The issue asks for a link box and a `?url=` form with public files only, no sign-in and no cookies.

**Not known.** Whether the Workshop lets another site's page read its index and files. Its public documentation does not say, and it was not measured. If it does not, switching item 4 on changes only the message.

**Dropped.**
- *A proxy of ours for sites without CORS*: the page has no server, and a proxy would fetch any address for anyone.
- *Checking the index's Ed25519 signature*, as SolidCraft does: the page installs nothing and runs nothing from the file, and the index comes over https from the same host as the file.
- *The item API* (`/api/items/at/model/<user>/<name>`): its documentation does not name the field with a file's address; SolidCraft's published reader of the index does.

**Cost to change.** Turning the Workshop on: `WORKSHOP_AGREED = true`, the one test that pins it, and a link to the maintainers' answer here. Taking the feature out: `link.js`, its box, and `https:` from the policy, on both pages.
