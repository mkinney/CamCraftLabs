"""Trial edits and wrong-on-purpose trees for step_replay_check.py (CamCraftLabs#1116). Original code.

A pair of the pairs file can say more than "this script rebuilds this STEP":

    "expect": "right"          (default) the script rebuilds the STEP, and every trial edit holds
              "wrong_shape"    the tree is wrong on purpose: body names, volume, area, face count
                               and box are those of the STEP, and the comparison must still fail it
              "wrong_on_edit"  the tree rebuilds the STEP, and at least one trial edit must fail
    "edits": [{"edit": COMMAND, "holds": [...], "gives": [...]}, ...]

COMMAND changes one dimension of the replayed design: a `timeline.edit` that sets one field, or a
`parameters.change` of one parameter. "holds" names what must be the same after it: "envelope"
(the box of every body), or a cylinder {"through": [x, y, z], "radius": r}, `through` being any
point on its axis. A held cylinder keeps its axis, radius and area, so its length too. "gives"
names the cylinders that the edit must make and that were not there before, so an edit that
changes nothing fails.
"""
import math

EXPECT = ("right", "wrong_shape", "wrong_on_edit")
PAIR_KEYS = {"step", "script", "expect", "edits"}
TOLERANCE = 0.01  # mm, and mm2 for the area of a held cylinder: inspect.compare's own default
SAME_SIZE = 1e-6  # relative for volume and area, mm for the box


def is_number(x):
    return isinstance(x, (int, float)) and not isinstance(x, bool) and math.isfinite(x)


def cylinder_problem(c):
    if not isinstance(c, dict) or set(c) != {"through", "radius"}:
        return f'{c!r} is not {{"through": [x, y, z], "radius": r}}'
    p = c["through"]
    if not isinstance(p, list) or len(p) != 3 or not all(is_number(x) for x in p):
        return f'"through" {p!r} is not a point [x, y, z]'
    if not is_number(c["radius"]) or c["radius"] <= 0:
        return f'"radius" {c["radius"]!r} is not a positive number'
    return None


def command_problem(command):
    """Why `command` is not a change of exactly one dimension, or None."""
    params = command.get("params") if isinstance(command, dict) else None
    if isinstance(params, dict):
        if command.get("command") == "timeline.edit" and set(params) == {"feature", "set"} \
                and isinstance(params["set"], dict) and len(params["set"]) == 1:
            return None
        if command.get("command") == "parameters.change" and set(params) == {"name", "expression"}:
            return None
    return '"edit" must be a timeline.edit that sets one field, or a parameters.change of one parameter'


def edit_problem(edit):
    if not isinstance(edit, dict) or set(edit) != {"edit", "holds", "gives"}:
        return 'a trial edit needs exactly "edit", "holds" and "gives"'
    for key in ("holds", "gives"):
        if not isinstance(edit[key], list) or not edit[key]:
            return f'"{key}" must be a non-empty list'
    cylinders = [h for h in edit["holds"] if h != "envelope"] + edit["gives"]
    return command_problem(edit["edit"]) or next(filter(None, map(cylinder_problem, cylinders)), None)


def pair_problem(entry):
    """What is wrong with the extra keys of a pairs-file entry, or None. An unknown key is a
    problem: a misspelt "edits" would otherwise skip the edits and pass."""
    unknown = sorted(set(entry) - PAIR_KEYS)
    if unknown:
        return f"unknown key {unknown[0]!r}"
    expect, edits = entry.get("expect", "right"), entry.get("edits", [])
    if expect not in EXPECT:
        return f'"expect" {expect!r} is not one of {", ".join(EXPECT)}'
    if not isinstance(edits, list):
        return '"edits" must be a list'
    if expect == "wrong_shape" and edits:
        return 'a "wrong_shape" tree takes no "edits"'
    if expect == "wrong_on_edit" and not edits:
        return 'a "wrong_on_edit" tree needs "edits"'
    return next(filter(None, map(edit_problem, edits)), None)


def size_differences(results, names):
    """How the bodies differ in the simple sizes: volume, area, face count and box. Empty for a
    tree that only a comparison of the shapes can fail."""
    by_name = {r["b"]["name"]: r for r in results if isinstance(r, dict) and "verdict" in r}
    out = []
    for name in names:
        r = by_name.get(name)
        if r is None:
            out.append(f"{name}: no inspect.compare result")
            continue
        a, b = r["a"], r["b"]
        for key in ("volume_mm3", "area_mm2"):
            if not math.isclose(a[key], b[key], rel_tol=SAME_SIZE):
                out.append(f"{name}: {key} {a[key]:.6f} / {b[key]:.6f}")
        if a["faces"] != b["faces"]:
            out.append(f"{name}: faces {a['faces']} / {b['faces']}")
        d = r["difference"]
        if any(abs(x) > SAME_SIZE for x in d["bbox_min"] + d["bbox_max"]):
            out.append(f"{name}: box difference min {d['bbox_min']} max {d['bbox_max']}")
    return out


def wrong_shape_fails(results, names, compare_fails):
    """The failures of a pair that is wrong on purpose: it passed, or a size check already sees it."""
    fails = [f"wrong on purpose, but not the same size as the STEP: {d}"
             for d in size_differences(results, names)]
    if not compare_fails:
        fails.append("wrong on purpose, but the comparison passed it")
    return fails


def edit_script(cmds, names, command):
    """The design, its measures, the one edit, and the measures again."""
    measure = [{"command": "inspect.measure", "params": {}}]
    measure += [{"command": "model.faces", "params": {"body": name}} for name in names]
    return {"commands": [dict(c) for c in cmds] + measure + [command] + measure}


def split_results(results, n_cmds, n_names):
    """(before, reply of the edit, after) of an edit_script run."""
    n = 1 + n_names
    if len(results) != n_cmds + 2 * n + 1:
        raise ValueError(f"{len(results)} results for {n_cmds + 2 * n + 1} steps")
    tail = results[n_cmds:]
    return tail[:n], tail[n], tail[n + 1:]


def envelopes(measured):
    return {b["name"]: b["bbox"]["min"] + b["bbox"]["max"] for b in measured[0]["bodies"]}


def find_cylinder(measured, want, axis=None):
    """(axis, area) of the cylindrical faces of radius `want["radius"]` whose axis goes through
    `want["through"]` (and is parallel to `axis`, when given), or None."""
    area, found = 0.0, None
    for face in (f for body in measured[1:] for f in body["faces"]):
        c = face.get("cylinder")
        if not c or abs(c["radius"] - want["radius"]) > TOLERANCE:
            continue
        to_point = [p - o for p, o in zip(want["through"], c["origin"])]
        if math.hypot(*cross(to_point, c["axis"])) > TOLERANCE:
            continue
        ref = found or axis
        if ref and math.hypot(*cross(ref, c["axis"])) > 1e-6:
            continue
        found, area = ref or c["axis"], area + face["area"]
    return None if found is None else (found, area)


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def show(c):
    return f"cylinder R{c['radius']:g} through {c['through']}"


def edit_fails(edit, before, reply, after):
    """(broken, spec): what the edit moved or did not make, and what the pairs file got wrong
    about the part before the edit. A spec problem never counts as a wrong tree found."""
    broken, spec = [], []
    for f in (reply.get("failing") or []) + (reply.get("errors") or []):
        broken.append(f"{f.get('feature')} no longer builds: {f.get('error')}")
    for held in edit["holds"]:
        if held == "envelope":
            old, new = envelopes(before), envelopes(after)
            if set(old) != set(new):
                broken.append(f"bodies {sorted(old)} became {sorted(new)}")
            for name in sorted(set(old) & set(new)):
                if any(abs(x - y) > TOLERANCE for x, y in zip(old[name], new[name])):
                    broken.append(f"{name}: the envelope changed from {old[name]} to {new[name]}")
            continue
        was = find_cylinder(before, held)
        if was is None:
            spec.append(f"no {show(held)} to hold before the edit")
            continue
        now = find_cylinder(after, held, was[0])
        if now is None:
            broken.append(f"the {show(held)} did not stay")
        elif abs(now[1] - was[1]) > TOLERANCE:
            broken.append(f"the {show(held)} changed its area from {was[1]:.3f} to {now[1]:.3f} mm2")
    for made in edit["gives"]:
        if find_cylinder(before, made):
            spec.append(f"the {show(made)} is there before the edit")
        elif not find_cylinder(after, made):
            broken.append(f"the edit did not give a {show(made)}")
    return broken, spec


def label(command):
    p = command["params"]
    if command["command"] == "timeline.edit":
        (field, value), = p["set"].items()
        return f"{p['feature']}.{field} = {value}"
    return f"{p['name']} = {p['expression']}"
