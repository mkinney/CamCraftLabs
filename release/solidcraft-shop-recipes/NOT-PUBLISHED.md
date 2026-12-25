# Shop Recipes has no public repository yet

This folder has the files of the future repository `mkinney/solidcraft-shop-recipes`
(CamCraftLabs#1297). The repository does not exist, and making it is the owner's step. While this
file is here, the home page does not link the plugin (`scripts/site/home.py`).

The pull request of the first release does the rest, and deletes this file:

1. Take pictures of the form and the panel in SolidCraft's window: a cover and a gallery.
2. Write `repo/docs/workshop.md`, and add this plugin to the last section of the other plugins'
   pages: `test_workshop_page.py` wants each page to link all the others.
3. Add the plugin to `release/solidcraft-machinability/{plugins,listings,repo_files}.py`, to their
   tests, and to `crates/plugin-release/tests/template.rs`.
4. Add `scripts/site/home.d/plugin-shop-recipes.toml` and the name in `scripts/site/test_home.py`.
5. Release with `publish.py --plugin shop-recipes`, as `docs/machinability-plugin-release.md` says.
