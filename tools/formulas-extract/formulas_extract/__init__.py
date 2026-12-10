"""formulas-extract: formula records with page citations from documents you own (CamCraftLabs#134, #185).

Provenance: our own package. It reuses the intake, pdftext and backend modules of the sibling
tools/ncfacts-extract (CamCraftLabs#6); in a checkout of this repository that package is found next to
this one, otherwise install it first (pip install ./tools/ncfacts-extract).
"""

from __future__ import annotations

import importlib.util
import os
import sys

__version__ = "0.1.0"

if importlib.util.find_spec("ncfacts_extract") is None:
    _SIBLING = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
                            "ncfacts-extract")
    if os.path.isdir(os.path.join(_SIBLING, "ncfacts_extract")):
        sys.path.insert(0, _SIBLING)
