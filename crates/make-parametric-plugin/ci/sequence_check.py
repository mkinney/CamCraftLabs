"""Click-through sequences of the Make Parametric SolidCraft plugin (CamCraftLabs#742).

    python3 -I sequence_check.py --package DIR --sequences DIR --solidcraft PROGRAM --scratch DIR

Zips the package folder (plugin.json and the component, without tests/), installs the zip the way
Install does, and runs each sequence: entries and plain commands one after the other on one open
design, through one `solidcraft-cli run` script, as the machinability plugin's sequences do
(its ci/plugin_sequences.py, whose script, run and check steps are used here). On top of those:
- a step's params may name a group of an earlier scan by its proposed name:
  {"$group": {"step": k, "name": "pocket_depth"}} is that group's id, and
  {"$param": {"step": k, "name": "m6_clearance"}} the parameter of its first input;
- a step's "same_as": "<design>.sc" compares its `inspect.measure` result with that design's,
  made from designs/*.json: the same body count and the same volume within 1e-6 (relative).
  This is how "the part follows the parameter" is checked: the parametrised plate with a
  parameter changed must measure like the plate drawn with that number;
- a step's "expect_count": {"min": n} wants a reply `count` of at least n.
Commands run as argument lists, never through a shell. Original code.
"""
import json
import os
import sys
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import plugin_ci  # noqa: E402
import plugin_sequences  # noqa: E402

PLUGIN_ID = "make-parametric"
TOLERANCE = 1e-6


def make_zip(package, out_dir):
    """The package's plugin.json, component and icon in a zip, as a release has them."""
    os.makedirs(out_dir, exist_ok=True)
    path = os.path.join(out_dir, f"{PLUGIN_ID}.zip")
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for name in ("plugin.json", f"{PLUGIN_ID}.wasm", f"icons/{PLUGIN_ID}.svg"):
            z.write(os.path.join(package, name), name)
    return path


def install(zip_path, solidcraft, scratch):
    """Installs the zip into `scratch` the way Install does; the plugin asks for no command group
    and no folder. Returns the command prefix, the installed folder, the approval and problems."""
    plugins = os.path.join(scratch, "plugins")
    os.makedirs(plugins, exist_ok=True)
    zip_path = os.path.abspath(zip_path)
    sc = [solidcraft, "--plugins-dir", plugins, "--keep-plugin-approvals"]
    review = plugin_ci.first_json(plugin_ci.run(
        sc + ["exec", "plugin.install", json.dumps({"path": zip_path, "dry_run": True})]))
    print("install review:", json.dumps(plugin_ci.dialog_fields(review))[:1500])
    done = plugin_ci.first_json(plugin_ci.run(sc + ["exec", "plugin.install", json.dumps(
        {"path": zip_path, "approval": review["approval"], "archive": review["archive"],
         "approve": {"command_groups": []}})]))
    fails = [] if done.get("installed") is True else [f"plugin.install: {done}"]
    return sc, os.path.join(plugins, PLUGIN_ID), review["approval"], fails


def scan_group(ref, results):
    """The group of an earlier scan that `ref` names, or None while that step has not run."""
    k, name = ref["step"], ref["name"]
    if len(results) < k:
        return None
    reply = plugin_sequences.step_result(results[k - 1])
    for g in reply.get("groups", []):
        if g.get("name") == name:
            return g
    raise ValueError(f"step {k} has no group {name}")


def resolve(value, results):
    """`value` with each group reference replaced; None when one needs a step not yet run."""
    if isinstance(value, dict):
        if set(value) == {"$group"}:
            g = scan_group(value["$group"], results)
            return None if g is None else g["id"]
        if set(value) == {"$param"}:
            g = scan_group(value["$param"], results)
            return None if g is None else g["members"][0]["param"]
        out = {}
        for k, v in value.items():
            r = resolve(v, results)
            if r is None and v is not None:
                return None
            out[k] = r
        return out
    if isinstance(value, list):
        out = [resolve(v, results) for v in value]
        return None if any(r is None and v is not None for r, v in zip(out, value)) else out
    return value


def close(a, b):
    return abs(a - b) <= TOLERANCE * max(abs(a), abs(b), 1.0)


def same_measure(got, want):
    """What differs between two `inspect.measure` results: body count and total volume."""
    fails = []
    if got.get("body_count") != want.get("body_count"):
        fails.append(f"body_count {got.get('body_count')} != {want.get('body_count')}")
    gv = (got.get("total") or {}).get("volume_mm3")
    wv = (want.get("total") or {}).get("volume_mm3")
    if not isinstance(gv, (int, float)) or not isinstance(wv, (int, float)) or not close(gv, wv):
        fails.append(f"volume_mm3 {gv} != {wv}")
    return fails


class References:
    """The `inspect.measure` result of each reference design, measured once."""

    def __init__(self, sc, designs, scratch):
        self.sc, self.designs, self.scratch, self.got = sc, designs, scratch, {}

    def measure(self, name):
        if name not in self.got:
            design = os.path.abspath(os.path.join(self.designs, name))
            script = {"commands": [{"command": "inspect.measure", "params": {}}]}
            results, error = plugin_sequences.run_steps(
                self.sc, script, design, self.scratch, f"ref-{name}", None, PLUGIN_ID)
            if error is not None or not results:
                raise ValueError(f"measuring {name}: {error}")
            self.got[name] = plugin_sequences.step_result(results[0])
        return self.got[name]


def extra_checks(steps, results, refs):
    fails = []
    for i, s in enumerate(steps[:len(results)]):
        got = plugin_sequences.step_result(results[i])
        label = f"step {i + 1} ({s.get('entry') or s.get('command')})"
        if "same_as" in s:
            fails += [f"{label}: like {s['same_as']}: {e}"
                      for e in same_measure(got, refs.measure(s["same_as"]))]
        if "expect_count" in s and not got.get("count", -1) >= s["expect_count"]["min"]:
            fails.append(f"{label}: count {got.get('count')} < {s['expect_count']['min']}")
    return fails


def show(results):
    """Each step's result in short, for the log."""
    for i, r in enumerate(results):
        print(f"  step {i + 1}: {json.dumps(plugin_sequences.step_result(r))[:2000]}")


def sequence(seq, sc, installed, approval, designs, scratch, refs):
    design = os.path.abspath(os.path.join(designs, seq["design"]))
    steps, results, n, last = seq["steps"], [], 0, -1
    while True:
        resolved = [resolve(s, results) for s in steps]
        todo = next((i for i, s in enumerate(resolved) if s is None), None)
        n += 1
        upto = len(steps) if todo is None else todo
        # Each run must get further than the one before; a step that refers to itself or to a
        # later step would replay the same prefix for ever.
        if todo is not None and upto <= last:
            return [f"step {todo + 1} refers to a result of a step that has not run before it"]
        last = upto
        script = plugin_sequences.script(resolved[:upto], installed, approval)
        results, error = plugin_sequences.run_steps(sc, script, design, scratch, n, None, PLUGIN_ID)
        if todo is None or error is not None:
            show(results)
            fails = plugin_sequences.check_steps(steps[:upto], results, error)
            return fails + extra_checks(steps, results, refs)


def main(argv):
    f = plugin_ci.flags(argv[1:], ["--package", "--sequences", "--solidcraft", "--scratch"])
    scratch = os.path.abspath(f["--scratch"])
    zip_path = make_zip(f["--package"], os.path.join(scratch, "dist"))
    sc, installed, approval, fails = install(zip_path, f["--solidcraft"], scratch)
    designs = os.path.join(f["--package"], "tests")
    refs = References(sc, designs, os.path.join(scratch, "refs"))
    names = sorted(x for x in os.listdir(f["--sequences"]) if x.endswith(".json"))
    if not names:
        fails.append(f"no sequence in {f['--sequences']}")
    for name in names:
        with open(os.path.join(f["--sequences"], name), encoding="utf-8") as fh:
            seq = json.load(fh)
        print(f"{name}: {seq.get('description', '')}")
        got = sequence(seq, sc, installed, approval, designs, os.path.join(scratch, name[:-5]), refs)
        print(f"{name}: {'ok' if not got else 'FAILED'} ({len(seq['steps'])} steps)")
        fails += [f"{name}: {e}" for e in got]
    for e in fails:
        print("FAIL", e)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
