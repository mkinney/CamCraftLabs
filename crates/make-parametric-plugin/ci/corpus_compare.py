"""What the corpus run of Make Parametric compares (CamCraftLabs#742): the state of a design (its
bodies' measure and its failing features) and the change that each new parameter gets.
No calls to SolidCraft here; corpus_check.py makes them. Original code, against the replies of
SolidCraft 0.67.0's `document.inspect` and `inspect.measure`.
"""
import json

TOLERANCE = 1e-6


def near(a, b, scale=0.0):
    """Equal within 1e-6, relative to the larger of the two numbers, `scale` and 1."""
    if a is None or b is None:
        return a is b
    return abs(a - b) <= TOLERANCE * max(abs(a), abs(b), scale, 1.0)


def box_of(measure):
    """The box round every measured body: [min x, y, z, max x, y, z], or None with no body."""
    boxes = [b["bbox"] for b in measure.get("bodies", []) if b.get("bbox")]
    if not boxes:
        return None
    return ([min(b["min"][k] for b in boxes) for k in range(3)]
            + [max(b["max"][k] for b in boxes) for k in range(3)])


def centres_of(measure):
    """Each measured body's centre of mass, in the order SolidCraft lists them (None: not closed)."""
    return [b.get("center_of_mass") for b in measure.get("bodies", []) if b.get("bbox")]


def state(doc, measure):
    """A design's state from its `document.inspect` (timeline summary) and `inspect.measure`."""
    failing = {}
    for f in doc.get("timeline") or []:
        if f.get("error"):
            failing[f["name"]] = f["error"]
    # A sketch that does not solve keeps its old shape, with a warning and no error.
    for s in doc.get("sketches") or []:
        if s.get("status") not in (None, "solved"):
            failing.setdefault(s["name"], f"sketch {s['status']}")
    total = measure.get("total") or {}
    return {
        "features": len(doc.get("timeline") or []),
        "failing": failing,
        "unmeasured": sorted(u.get("body", "") for u in measure.get("unmeasured_bodies") or []),
        "body_count": measure.get("body_count"),
        "volume": total.get("volume_mm3"),
        "area": total.get("area_mm2"),
        "box": box_of(measure),
        "centres": centres_of(measure),
    }


def shape_differs(a, b):
    """What differs in size between two states: the body count, the volume and the area."""
    out = []
    if a["body_count"] != b["body_count"]:
        out.append(f"bodies {a['body_count']} -> {b['body_count']}")
    for key in ("volume", "area"):
        if not near(a[key], b[key]):
            out.append(f"{key} {a[key]} -> {b[key]}")
    return out


def place_differs(a, b):
    """What differs in place: the box round the bodies, and each body's centre of mass, which a
    hole or a pocket moves when it moves inside a plate."""
    if a["box"] is None or b["box"] is None:
        return [] if a["box"] is b["box"] else ["box: one has no body"]
    size = max(abs(x) for x in a["box"] + b["box"])
    out = []
    if not same_point(a["box"], b["box"], size):
        out.append(f"box {rounded(a['box'])} -> {rounded(b['box'])}")
    moved = [(x, y) for x, y in zip(a["centres"], b["centres"]) if not same_point(x, y, size)]
    if moved:
        out.append(f"centre of mass {rounded(moved[0][0])} -> {rounded(moved[0][1])}"
                   + (f" and {len(moved) - 1} more bodies" if len(moved) > 1 else ""))
    return out


def same_point(a, b, size):
    if a is None or b is None:
        return a is b
    return all(near(x, y, size) for x, y in zip(a, b))


def rounded(numbers):
    return None if numbers is None else [round(x, 6) for x in numbers]


def differs(a, b):
    return shape_differs(a, b) + place_differs(a, b)


def new_failures(before, after):
    """The features that fail in `after` and did not in `before`, with their reasons."""
    out = {n: e for n, e in after["failing"].items() if n not in before["failing"]}
    for body in after["unmeasured"]:
        if body not in before["unmeasured"]:
            out[f"body {body}"] = "cannot be measured"
    return out


def same_state(a, b):
    """The same bodies in the same place, with the same features failing."""
    return (not differs(a, b) and set(a["failing"]) == set(b["failing"])
            and a["unmeasured"] == b["unmeasured"])


def is_count(group):
    """A whole number with no unit: a count, which takes one more and not 10% more."""
    return group.get("unit") == "" and float(group["value"]).is_integer()


def is_full_turn(group):
    """An angle that 10% more takes past 360 degrees, which SolidCraft refuses for a revolve. The
    group's `display` has the unit; its `unit` is empty when the expression has its own."""
    size = abs(float(group["value"]))
    return group["display"].endswith(("deg", "°")) and size <= 360 < size * 1.1


def raised(expression, group):
    """`expression` changed: 10% more, one more for a count, or 10% less for a full turn."""
    if is_count(group):
        return f"({expression}) + 1"
    return f"({expression}) * {0.9 if is_full_turn(group) else 1.1}"


def by_parameter(group, up):
    """The changes that move `group`'s new parameter up, or back to its first value."""
    e = group["expression"]
    return {group["name"]: raised(e, group) if up else e}


def by_hand(group, up):
    """The same change typed into each input of `group`, as a person without the plugin would."""
    return {m["param"]: raised(m["expression"], group) if up else m["expression"]
            for m in group["members"]}


def retyped(groups):
    """Each input of `groups` set to the number it has, as an expression that is new to it: what an
    Apply does to the design, without the plugin."""
    return {m["param"]: f"({m['expression']}) * 1" for g in groups for m in g["members"]}


def names_of(groups):
    """The parameter that an Apply of `groups` gives each of their inputs, by the input's name."""
    return {m["param"]: g["name"] for g in groups for m in g["members"]}


def verdict(base, mine, hand, sketch=False, names=None):
    """One new parameter's result. `mine` is the parametrised design's change and `hand` the same
    change typed into the original design's inputs; each is {"up": state, "back": state,
    "error": text} as far as it came. Returns (result, reasons):
    - "ok": the part follows the parameter as it follows the typed numbers, and returns;
    - "no effect": the same, and the number moves nothing that can be measured;
    - "limit": the typed numbers do exactly the same, and that is a fault: both are refused for the
      same reason, both break the same features, or both do not return, and each time the two
      designs have the same bodies in the same place. SolidCraft or the design, not the plugin;
    - "moves": a sketch dimension (`sketch`) that gives the part the size that the typed number
      gives, in another place. SolidCraft does that, also without the plugin: a typed dimension
      keeps its first point, and one that names a parameter may move both ends (its
      crates/engine/src/cmd/parameters.rs, `keep_dimension_start`; reported:
      https://github.com/tangency-labs/solidcraft/issues/38040). Listed, not counted as follows;
    - "fail": the parameter does something else than the typed numbers, or nothing when they do
      something.
    `names` are the parameters that only the design of `mine` has (names_of)."""
    if "up" not in mine:
        why = refusal(mine)
        if "up" in hand:
            return "fail", [f"refused, but not when typed by hand: {why}"]
        if refusal(hand) != unnamed(why, names):
            return "fail", [f"refused: {why}; typed by hand, for another reason: {refusal(hand)}"]
        return "limit", [f"refused, also typed by hand: {why}"]
    if "up" not in hand:
        return "fail", [f"taken, but refused when typed by hand: {refusal(hand)}"]
    wrong = other_faults(base, mine["up"], hand["up"])
    if wrong:
        return "fail", [f"not as typed by hand: {w}" for w in wrong]
    limits = [f"{n}: {e}" for n, e in new_failures(base, mine["up"]).items()]
    moved = place_differs(hand["up"], mine["up"])
    stuck = back_problems(base, mine)
    if stuck:
        if not back_problems(base, hand):
            return "fail", [f"does not return, but does when typed by hand: {s}" for s in stuck]
        wrong, elsewhere = other_return(base, mine, hand, names)
        if wrong:
            return "fail", ([f"does not return, and not as typed by hand: {w}" for w in wrong]
                            + [f"typed by hand it does not return either: {s}"
                               for s in back_problems(base, hand)])
        limits += [f"does not return, also typed by hand: {s}" for s in stuck]
        moved += [f"set back: {m}" for m in elsewhere]
    if moved:
        follows = sketch and differs(base, mine["up"])
        return ("moves" if follows else "fail",
                [f"not where the typed numbers put it: {m}" for m in moved] + limits)
    if limits:
        return "limit", limits
    return ("ok" if differs(base, mine["up"]) else "no effect"), []


def refusal(run):
    """Why SolidCraft refused a change: its own words, without the number of the step in the script,
    which depends on the groups that were changed before this one."""
    why = run.get("error") or "not run"
    try:
        reply = json.loads(why)
    except ValueError:
        return why
    return str(reply["error"]) if isinstance(reply, dict) and reply.get("error") else why


def unnamed(why, names):
    """`why` as SolidCraft words it for the design without the plugin's parameters. Since 0.78.0 a
    refusal names the parameter behind each dimension, "`d1` (`sketch_angle`)", and "`d1`" where there
    is none. Only the name that the plugin gave to that very dimension is left out (CamCraftLabs#1605)."""
    for param, name in (names or {}).items():
        why = why.replace(f"`{param}` (`{name}`)", f"`{param}`")
    return why


def other_faults(base, mine, hand):
    """What is wrong in `mine` and not in `hand`, or the other way round: features that fail in only
    one of them, else another size."""
    a, b = new_failures(base, mine), new_failures(base, hand)
    if set(a) != set(b):
        return ([f"{n}: {e}" for n, e in a.items() if n not in b]
                + [f"only typed by hand: {n}: {e}" for n, e in b.items() if n not in a])
    return shape_differs(hand, mine)


def other_return(base, mine, hand, names=None):
    """Two changes that both did not come back: (what differs between their ends, what is only in
    another place)."""
    if "back" in mine and "back" in hand:
        return (other_faults(base, mine["back"], hand["back"]),
                place_differs(hand["back"], mine["back"]))
    if "back" not in mine and "back" not in hand and unnamed(refusal(mine), names) == refusal(hand):
        return [], []
    ends = ["it came to an end" if "back" in r else refusal(r) for r in (mine, hand)]
    return [f"{ends[0]}; typed by hand: {ends[1]}"], []


def back_problems(base, run):
    """What is not as it was once the number is set back."""
    if "back" not in run:
        return [refusal(run)]
    return ([f"{n}: {e}" for n, e in new_failures(base, run["back"]).items()]
            + differs(base, run["back"]))


def design_result(row):
    """A design's result from its row: "fail" for a fault of the plugin, "incomplete" when a group
    was not run or the time ran out, "not opened" when SolidCraft cannot open it, "nothing" with
    no number to parametrise, else "pass" (its limits are listed beside it)."""
    if row.get("not_opened"):
        return "not opened"
    if row.get("failures"):
        return "fail"
    if row.get("not_run") or row.get("out_of_time"):
        return "incomplete"
    return "pass" if row.get("inputs") else "nothing"


def unexpected(row, expected):
    """Why a design's row fails the run, as lines; none for "pass" and "nothing". `expected` is the
    config's list of reviewed exclusions, {"design", "result", "because", "why"}: such a design may
    have that one result, and each reason in its row must have the text `because` in it; groups
    that were not run are such a reason, also in a design that is expected to fail. With "applied",
    the design must also have that many groups applied."""
    result = row["result"]
    if result in ("pass", "nothing"):
        return []
    reasons = [f"{x['step']}: {x['parameter'] or ''} {x['why']}" for x in row.get("failures") or []]
    if row.get("not_opened"):
        reasons.append(row["not_opened"])
    if row.get("not_run") or row.get("out_of_time"):  # Also beside a failure, which names the result.
        reasons.append(f"{row.get('not_run', 0)} groups not run"
                       + (", out of time" if row.get("out_of_time") else ""))
    e = next((e for e in expected if e["design"] == row["design"]), None)
    if e and e["result"] == result and all(e["because"] in r for r in reasons):
        least, applied = e.get("applied", 0), row.get("applied", 0)
        if applied >= least:
            return []
        reasons.append(f"{applied} groups applied, not {least}")
    return [f"{row['design']}: {result}: {r}" for r in reasons]
