"""The plugins that publish.py releases, each from its own public repository with the same files
and workflow (CamCraftLabs#222, CamCraftLabs#371, CamCraftLabs#742): the release folder in CamCraftLabs, the
repository, the plugin id and the repository's description. `publish.py --plugin <name>` picks
one; machinability is the default. The owner created mkinney/solidcraft-moldability empty.

    python3 -I publish.py --plugin moldability --commit <sha> --tag v0.1.0 --notes notes.md [--go]

Original code.
"""

import source_repo

PLUGINS = {
    "machinability": ("release/solidcraft-machinability", "mkinney/solidcraft-machinability", "machinability",
                      "Machinability rating for SolidCraft (plugin releases)"),
    "moldability": ("release/solidcraft-moldability", "mkinney/solidcraft-moldability", "moldability",
                    "Moldability checks for SolidCraft (plugin releases)"),
    "make-parametric": ("release/solidcraft-make-parametric", "mkinney/solidcraft-make-parametric", "make-parametric",
                        "Make Parametric for SolidCraft: turns a design's fixed numbers into named parameters "
                        "(plugin releases, from CamCraft Labs)"),
    "nc2sc": ("release/solidcraft-nc2sc", "mkinney/solidcraft-nc2sc", "nc2sc",
              "nc2sc for SolidCraft: opens a G-code milling program as the part that it cuts "
              "(plugin releases, from CamCraft Labs)"),
}

# The repository of a plugin's code, when it is not CamCraftLabs (CamCraftLabs#1166). A release takes
# the code from here and from nowhere else: no option of publish.py can name a repository.
SOURCES = {"nc2sc": "mkinney/nc2sc"}

# The guide that a stopped or refused run points to, per plugin.
GUIDES = {
    "machinability": "docs/machinability-plugin-release.md",
    "moldability": "docs/moldability-plugin.md",
    "make-parametric": "docs/make-parametric-plugin.md",
    "nc2sc": "docs/nc2sc-plugin-release.md",
}


def use(publish, name):
    """Points the publish module (`publish`) and its dry run at plugin `name`."""
    if name not in PLUGINS:
        raise SystemExit(f"--plugin must be one of {', '.join(sorted(PLUGINS))}, not {name!r}")
    publish.REL, publish.PLUGIN_REPO, publish.PLUGIN_ID, publish.DESCRIPTION = PLUGINS[name]
    publish.GUIDE = GUIDES[name]
    publish.SOURCE_REPO = SOURCES.get(name, source_repo.LABS)
    publish.dry_run.PLUGIN_ID = publish.PLUGIN_ID
