"""What the SolidCraft Workshop shows for each plugin: the summary, the tags, the page and the gallery
(CamCraftLabs#558, #708, #742, #1166). workshop.py makes `solidcraft-workshop.json` from these and
checks them. Original code.
"""

import json
import os

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# The page of the Workshop's About tab: a short page written for the Workshop, with the cover first
# and then one section and one picture per feature; the README stays the full manual.
DESCRIPTION = "docs/workshop.md"
# The gallery after the cover, in the order of the sections of DESCRIPTION, which shows each once:
# PNGs of the reviewed template, each listed when the template ships it. Machinability's and
# moldability's are their README pictures of the panel (SolidCraft 0.68.0, CamCraftLabs#708);
# make-parametric's are its panel on the sample plate, taken at a desk (CamCraftLabs#708), then the
# headless renders of that plate (CamCraftLabs#742). Its cover is its panel after Apply (it was 05).
# nc2sc's are the headless renders of mkinney/nc2sc#143, each with a caption (CamCraftLabs#1166).
GALLERY = {
    "machinability": ("docs/images/05-rated-score-and-findings.png",
                      "docs/images/07-apply-fix-result.png",
                      "docs/images/08-clean-part-no-problems.png"),
    "moldability": ("docs/images/07-undercut-marked-on-model.png",
                    "docs/images/06-draft-marked-on-model.png",
                    "docs/images/08-thin-wall-marked-on-model.png",
                    "docs/images/09-clean-part-no-problems.png"),
    "make-parametric": ("docs/images/03-scanned-rows.png",
                        "docs/images/04-rename-a-row.png",
                        "docs/images/01-plate-as-drawn.png",
                        "docs/images/02-plate-after-the-change.png"),
    "nc2sc": ("docs/images/01-program-as-part.png",
              "docs/images/02-toolpath-by-tool.png",
              "docs/images/03-fault-and-message.png"),
}


def catalog_text(crate, key):
    """A listing text that the plugin keeps in its English catalog with its other texts
    (CamCraftLabs#742: all user-visible text is in the catalog, the Workshop's too)."""
    with open(os.path.join(ROOT, "crates", crate, "locales", "en.json"), encoding="utf-8") as f:
        return json.load(f)[key]


# What the Workshop shows for each plugin. It began as the values of the first listings (owner commits
# 4a66fe4 and 3ea625e in the plugin repositories); the summaries name the checks of 0.4.0 and 0.3.0
# (CamCraftLabs#708). Change them when a release adds a kind of check. Each uses all 10 tags, with
# the words people search for (the Workshop listing study of 2026-12-20).
META = {
    "machinability": {
        "summary": "Rates how easy a part is to mill on a 3-axis mill: setups, walls, corners, holes, threads "
                   "and bent sheet, with findings on the faces and one-click fixes.",
        "description": DESCRIPTION,
        "category": "productivity",
        "tags": ["machining", "cnc", "milling", "dfm", "manufacturability", "3-axis", "cam", "design-check",
                 "aluminum", "fillet"],
    },
    "moldability": {
        "summary": "Checks injection, rotational, rubber and cast parts: draft, undercuts, walls, corners, ribs, "
                   "bosses, holes, threads, snap fits, living hinges.",
        "description": DESCRIPTION,
        "category": "productivity",
        "tags": ["molding", "casting", "injection-molding", "rotational-molding", "rubber", "draft", "dfm",
                 "mold-design", "parting-line", "undercut"],
    },
    "make-parametric": {
        "summary": catalog_text("make-parametric-plugin", "workshop.summary"),
        "description": DESCRIPTION,
        "category": "productivity",
        "tags": ["parameters", "parametric", "dimensions", "expressions", "cleanup", "variables", "rename",
                 "refactor", "parameter-table", "sketch"],
    },
    # CamCraftLabs#1166: the plugin's other texts are in the catalog of mkinney/nc2sc.
    "nc2sc": {
        "summary": "Opens a 3-axis milling program (.nc, .tap, .ngc) as the part it cuts, with its toolpath. "
                   "Programs with errors are shown too, with the line.",
        "description": DESCRIPTION,
        "category": "importers",
        "tags": ["g-code", "gcode", "cnc", "milling", "machining", "importer", "toolpath", "simulation", "3-axis",
                 "nc-program"],
    },
}
