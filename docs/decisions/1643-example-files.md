---
issue: 1643
summary: "a plugin repository may hold `examples/`: a page and, for each part, a SolidCraft design, a STEP file and pictures; the release check wants every file linked by the page, at most 1 MiB, and looks for secrets and local paths inside the design's zip too"
---

## CamCraftLabs#1643 - the examples folder of a plugin repository

**Decided.** The release check (`release/solidcraft-machinability/repo_files.py`) lets one more folder go public: `examples/` with `README.md` and files named `<name>.sc`, `<name>.step` and `<name>.png`. `example_files.py` holds it to these rules: the page links every file of the folder and no file that is missing; a file is at most 1 MiB; a picture passes the checks of the other pictures; a design must be a zip, and each member of it is unpacked and searched for the same secrets and local paths as the text files. A repository without the folder passes as before.

**Why.** The owner wants parts that a person can open (CamCraftLabs#1643). A design is a packed file, so the present look at the raw bytes would not see a path or a token in it.

**Dropped.** Naming each file in `EXTRAS`: a list that every new example has to edit. Taking the files into the plugin's package: it would grow for everybody who installs it.

**Cost to change.** Small: the names and limits are constants in one file with its own tests.
