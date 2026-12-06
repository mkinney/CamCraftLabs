"""Reading an issue form body: sections, check boxes and the machine, control and material picks.

Provenance: our own tool for CamCraftLabs#39 and #40. The labels are those of the forms made by
support/gen_form.py. Python 3.11+, standard library only.
"""

import re

import statuslib as st

MACHINE_LABELS = ["Machine vendor", "Machine model", "Vendor and model not on the lists", "Machine type",
                  "Machine type not on the list", "Capabilities", "Other capabilities", "Control",
                  "Control not on the list", "NC software version"]


class IntakeError(Exception):
    pass


def parse_form(body, order):
    """Read the form's `### Label` sections, splitting only at the form's own labels.

    The labels are taken in form order; the last free-text section (Notes, or the one before
    `Before you send`) runs up to the next known label, so a `### ` line inside it stays text.
    A label that appears twice, or out of order, is refused: the body is not an untouched form.
    """
    text = body.replace("\r\n", "\n")
    heads = [(m.start(), m.end(), m.group(1).strip()) for m in re.finditer(r"^### +(.+?)\s*$", text, flags=re.M)]
    sections, nxt, marks = {}, 0, []
    for start, end, label in heads:
        if label not in order:
            continue  # free text inside a field
        idx = order.index(label)
        if any(l == label for _, _, l in marks):
            raise IntakeError(f"the section '{label}' appears twice: the body was edited, a person must look")
        if idx < nxt:
            raise IntakeError(f"the section '{label}' is out of order: the body was edited, a person must look")
        marks.append((start, end, label))
        nxt = idx + 1
    for i, (start, end, label) in enumerate(marks):
        stop = marks[i + 1][0] if i + 1 < len(marks) else len(text)
        value = text[end:stop].strip()
        if label != "Notes" and re.search(r"^### ", value, flags=re.M):
            raise IntakeError(f"the section '{label}' holds a '### ' line: the body was edited, a person must look")
        sections[label] = "" if value == "_No response_" else value
    return sections


def checked(value):
    """The labels of the ticked boxes of a check-box section."""
    return [m.group(1).strip() for m in re.finditer(r"^- \[[xX]\] (.+)$", value or "", flags=re.M)]


def one(sections, label):
    return " ".join((sections.get(label) or "").split())


def need(sections, order):
    missing = [lab for lab in order if lab not in sections]
    if missing:
        raise IntakeError(f"the form has no section {missing}: is this the right form?")


def split_other(text):
    return [x.strip() for x in text.split(",") if x.strip()]


def resolve_machine(s, machines, types, cap_names):
    """Machine, type and capabilities from a form. Returns a dict; `known` is the machine file entry or None.

    A free-text entry never fails the form: it becomes `unknown = True` and the intake script records a
    candidate. The names that look like a known one are in `suggestions`.
    """
    vendor, model = one(s, "Machine vendor"), one(s, "Machine model")
    typed = one(s, "Vendor and model not on the lists")
    known = None
    if model != st.OTHER:
        if vendor == st.OTHER:
            raise IntakeError("a model from the list needs the vendor from the list")
        known = next((m for m in machines if f"{m['vendor']} | {m['model']}" == model), None)
        if known is None:
            raise IntakeError(f"the model {model!r} is not on the list")
        if known["vendor"] != vendor:
            raise IntakeError(f"the model {model!r} is not a model of the vendor {vendor!r}")
        v, m = known["vendor"], known["model"]
    elif vendor != st.OTHER:
        v, m = vendor, typed
    else:
        head, _, tail = typed.partition(" ")
        v, m = (head, typed) if tail else ("", typed)
    if model == st.OTHER and not typed and vendor != st.OTHER:
        raise IntakeError("type the model of the machine in 'Vendor and model not on the lists'")
    names = [f"{x['vendor']} {x['model']}" for x in machines] + [x["model"] for x in machines]
    suggestions = st.suggest(names, typed) if known is None and typed else []
    other_type = one(s, "Machine type not on the list")
    mtype = one(s, "Machine type")
    if mtype == st.FILE_TYPE:
        if known is None:
            raise IntakeError("a machine that is not on the list needs a machine type")
        mtype = known["type"]
    elif mtype == st.OTHER:
        if not other_type:
            raise IntakeError("type the machine type in 'Machine type not on the list'")
        mtype = f"other: {other_type}"
    elif mtype not in types:
        raise IntakeError(f"the machine type {mtype!r} is not on the list")
    caps = [c for c in checked(s.get("Capabilities")) if c in cap_names]
    caps += [f"other: {c}" for c in split_other(s.get("Other capabilities", ""))]
    differences = []
    if known is not None and caps:
        got, was = {c for c in caps if not c.startswith("other: ")}, set(known["capabilities"])
        differences = sorted(f"+{c}" for c in got - was) + sorted(f"-{c}" for c in was - got)
    if known is not None and not caps:
        caps = list(known["capabilities"])
    if known is None and not caps:
        raise IntakeError("a machine that is not on the list needs at least one capability")
    return dict(vendor=v, model=m, machine=st.machine_name(v, m) if m else "",
                known=known, type=mtype, capabilities=caps, differences=differences, suggestions=suggestions,
                unknown=known is None and bool(typed))


def resolve_control(s, controls):
    pick, typed = one(s, "Control"), one(s, "Control not on the list")
    if pick == st.OTHER:
        if not typed:
            raise IntakeError("type the control in 'Control not on the list'")
        return typed, True, st.suggest(controls, typed)
    if pick not in controls:
        raise IntakeError(f"the control {pick!r} is not on the list")
    return pick, False, []


def resolve_material(s, options):
    pick, typed = one(s, "Material"), one(s, "Material not on the list")
    if pick == st.OTHER:
        if not typed:
            raise IntakeError("type the material in 'Material not on the list'")
        return f"other: {typed}"
    if pick not in options:
        raise IntakeError(f"the material {pick!r} is not on the list")
    return pick
