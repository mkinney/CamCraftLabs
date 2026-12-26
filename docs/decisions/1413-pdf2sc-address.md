---
issue: 1413
summary: "pdf2sc is an external tool of the site; /pdf2sc/ is a static page that sends the browser to its registered address, the only refresh tag to another site that the check allows"
---

## CamCraftLabs#1413 - pdf2sc on the Labs site, and its short address

**Decided.** pdf2sc is an external tool as nc2sc is (CamCraftLabs#994): one file in `tools.d/`, one in `home.d/`. It has a group of its own, "Shop drawings", on the home page and in the menu. `short = true` in the registry also gives a tool the address `<site>/<id>/`: a static page with the banner, the description, a link and `<meta http-equiv="refresh">`, so it works without a script. `check_site.py` allows the outside address in that one tag, on that one page, and only when it is exactly the registered `url`. Any other address there, or that tag on another page, fails as before. The texts say that pdf2sc is a first version, does not read the numbers by itself yet, and is independent of Tangency Labs. They do not say that it makes parts.

**Why.** The page lives in its own repository, and people should find it from the Labs site. The other groups name G-code or checks of a part, and pdf2sc does neither. The site had one way for an address that goes on, `docs_moved.py`, but only from an old docs page to a page of the guide; the same tag is used here.

**Dropped.** A `_redirects` file: `pages.py` refuses it, and it works on one host only. A script: the address must work without one. Allowing the whole host in `check_site.py`: that would let any page send people to any address there.

**Cost to change.** Without `short` the page is gone, and links that people saved to `/pdf2sc/` break. A new address of the tool is one line in `tools.d/pdf2sc.toml`.
