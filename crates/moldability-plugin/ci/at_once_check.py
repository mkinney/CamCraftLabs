"""Checks of the Moldability plugin at the same time (CamCraftLabs#1631), for Linux, macOS and Windows.

    python3 -I at_once_check.py --zip FILE --designs DIR --solidcraft PROGRAM --scratch DIR

40 checks, 8 at a time, with one settings folder and one work folder: the check is the machinability
plugin's (its ci/at_once.py), and this file names the plugin and its parts. DIR has the designs of
tools/mold-parts that DESIGNS lists. Original code.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import at_once  # noqa: E402
import install_check  # noqa: E402

DESIGNS = ["clean", "draft", "undercut", "boss"]
MOLDABILITY = at_once.Plugin(
    "moldability", "check", DESIGNS, [{}, {"process": "gravity-sand", "material": "aluminium-a356"}],
    {"settings": {"process": "injection", "material": "ps", "language": "en"}, "language": "en"},
    ("texture_depth", [0.01, 0.02, 0.03]), install_check.STEP_FILE)


if __name__ == "__main__":
    sys.exit(at_once.main(sys.argv, MOLDABILITY, install_check.install_zip))
