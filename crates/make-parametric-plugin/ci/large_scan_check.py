"""The scan of CamCraftLabs#797's design finishes in SolidCraft with the shipped manifest.

    python3 -I large_scan_check.py --package DIR --solidcraft PROGRAM --scratch DIR

The design: the test plate and a box with a long name, where the name the scan proposes for the
box's length and its numbered names _2 .. _999 are all user parameters. The package is installed
as it is, so its own `runtime.limits` count: with SolidCraft's default fuel (10,000,000) this scan
is stopped, so a manifest that loses its limits fails here.
1. a scan without the parameters gives the proposed name;
2. the parameters are added, and a scan must return with the length under a new, unused name, and
   must have used more than the default fuel (else the check would test nothing).
Commands run as argument lists, never through a shell. Original code.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import plugin_ci  # noqa: E402
import plugin_sequences  # noqa: E402
import sequence_check  # noqa: E402

OWNER = "PlateWithAVeryLongNameThatTheUserTypedForDocumentationPurposesOnly"
DEFAULT_FUEL = 10_000_000
NUMBERED = 999
BOX = {"command": "solid.box", "params": {"name": OWNER, "length": 21, "width": 33, "height": 47,
                                          "corner": [200, 0, 0]}}


def length_name(scan):
    """The name a scan reply proposes for the box's length; None when it does not list it."""
    for g in scan.get("groups", []):
        if any(m.get("owner") == OWNER and m.get("field") == "Length" for m in g.get("members", [])):
            return g.get("name")
    return None


def numbered(base):
    """`base` and its numbered names, as far as a three-digit number goes."""
    return [base] + [f"{base}_{k}" for k in range(2, NUMBERED + 1)]


def check(reply, taken):
    """What is wrong with the last scan's `plugin.run` reply, when the names `taken` are used."""
    fails = []
    name = length_name(plugin_sequences.step_result(reply))
    if not name:
        fails.append("the scan does not list the box's length")
    elif name in taken:
        fails.append(f"the proposed name {name} is taken")
    fuel = (reply.get("usage") or {}).get("fuel_consumed")
    if not isinstance(fuel, int):
        fails.append(f"no usage.fuel_consumed in the reply: {reply.get('usage')}")
    elif fuel <= DEFAULT_FUEL:
        fails.append(f"the scan used {fuel} fuel, within the default {DEFAULT_FUEL}: it tests no limit")
    return fails


def scan_large(sc, installed, approval, design, scratch):
    def run(steps, n):
        script = plugin_sequences.script(steps, installed, approval)
        return plugin_sequences.run_steps(sc, script, design, scratch, n, None, sequence_check.PLUGIN_ID)

    scan = {"entry": "scan"}
    results, error = run([BOX, scan], 1)
    if error is not None:
        return [f"first scan: {error}"]
    base = length_name(plugin_sequences.step_result(results[-1]))
    if not base:
        return ["first scan: it does not list the box's length"]
    taken = numbered(base)
    adds = [{"command": "parameters.add", "params": {"name": n, "expression": "1", "unit": ""}} for n in taken]
    results, error = run([BOX] + adds + [scan], 2)
    if error is not None:
        return [f"scan with {len(taken)} names taken: {error}"]
    last = results[-1]
    print(f"proposed {base}; with {len(taken)} names taken {length_name(plugin_sequences.step_result(last))}; "
          f"usage {last.get('usage')}")
    return check(last, set(taken))


def main(argv):
    f = plugin_ci.flags(argv[1:], ["--package", "--solidcraft", "--scratch"])
    scratch = os.path.abspath(f["--scratch"])
    zip_path = sequence_check.make_zip(f["--package"], os.path.join(scratch, "dist"))
    sc, installed, approval, fails = sequence_check.install(zip_path, f["--solidcraft"], scratch)
    design = os.path.abspath(os.path.join(f["--package"], "tests", "plate.sc"))
    if not fails:
        fails = scan_large(sc, installed, approval, design, os.path.join(scratch, "large"))
    for e in fails:
        print("FAIL", e)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
