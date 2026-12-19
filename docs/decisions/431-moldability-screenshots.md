---
issue: 431
summary: "the moldability plugin repository may hold seven named README screenshots; `repo_files.py` lists each plugin's extra files by id (`EXTRAS`); tests hold the pictures to all or none and each README to its shipped pictures with alt text; the pictures wait for a desk session"
---

## CamCraftLabs#431 - what the moldability repository may hold: its README's screenshots

**Decided.** `repo_files.py` lists each plugin's extra public files by plugin id (`EXTRAS`, was the one set `EXTRA`), and moldability's are seven named PNGs in `docs/images/`. `ALLOWED` stays one set, the core plus every plugin's extras. Tests hold each template to its own extras, the moldability pictures to all or none, and each README to exactly the pictures its template ships, each with alt text. The pictures themselves are not taken yet; `docs/moldability-plugin.md` ("README screenshots") says how.

**Why.** `only_allowed` refuses a file outside the allowed set, so the pictures could not be published without this. The issue allows the SolidCraft window only in a session with a screen, so the publishing side is made ready first and the pictures follow as files and README text.

**Dropped.** Allowing any `docs/images/*.png` (a stray picture could go public). Choosing the allowed set by plugin inside `only_allowed` (it needs the plugin id from `publish.py`, which is at its 400-line limit; `refresh` already leaves only the template's own files in an existing repository). Pictures drawn by a script (the issue asks for SolidCraft itself). Picture links in the README before the files exist (broken images in public).

**Cost to change.** Another picture: its name in `EXTRAS`, in the list of `crates/plugin-release/tests/template.rs` and in the guide, with the file and the README text. Where [222-plugin-repo-sync.md](222-plugin-repo-sync.md) says `EXTRA`, read the plugin's own entry of `EXTRAS`.
