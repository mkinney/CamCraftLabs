"""Runs the Moldability plugin's click-through sequences in CI (CamCraftLabs#1305).

    python3 -I sequences_check.py --zip FILE --sequences DIR --designs DIR --solidcraft PROGRAM --scratch DIR

Installs the release zip and runs each sequence of DIR the way the machinability plugin's CI runs
its own (plugin_sequences.py), with the plugin id `moldability`: the jaw of the first sequence is
the fixture of CamCraftLabs#1305, and **Round corners** must round the part alone. The install,
the runner and the step checks are the machinability plugin's; this file names the plugin. Commands
run as argument lists, never through a shell. Original code.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import plugin_ci  # noqa: E402
import plugin_sequences  # noqa: E402

PLUGIN_ID = "moldability"


def main(argv):
    names = ["--zip", "--sequences", "--designs", "--solidcraft", "--scratch"]
    a = plugin_ci.flags(argv, names)
    fails = plugin_sequences.sequences(
        a["--zip"], a["--sequences"], a["--designs"], a["--solidcraft"], a["--scratch"], PLUGIN_ID
    )
    for f in fails:
        print("FAIL:", f)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
