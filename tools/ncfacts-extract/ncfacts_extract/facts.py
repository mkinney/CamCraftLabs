"""In-memory fact model and field checks for ncfacts-extract.

Provenance: our own control-fact format notes (subject / predicate / object with a page citation).
This is NOT the ncfacts schema of CamCraftLabs#2; only ncfacts_extract/adapter.py maps these objects to the file format.
"""

from __future__ import annotations

from dataclasses import dataclass, field

# Relations a fact may use. Kept small on purpose; `note` takes anything that fits no other relation.
PREDICATES = frozenset({
    "is_a", "in_modal_group", "modal", "power_on_default", "takes_word", "requires_word", "word_meaning",
    "unit_of", "needs_decimal_point", "cancels", "cancelled_by", "same_block", "conflicts_with",
    "parameter_controls", "alarm_if", "limit", "note",
})
VERIFIED = ("no", "yes", "fixed")
MAX_SUBJECT_WORDS = 8
MAX_QUALIFIER_WORDS = 8
MAX_OBJECT_WORDS = 12
MAX_NOTE_WORDS = 25


@dataclass
class Fact:
    control: str
    subject: str
    predicate: str
    object: str
    page: int
    doc: str = ""
    edition: str = ""
    qualifier: str = ""
    note: str = ""
    extractor: str = ""
    verifier: str = ""
    verified: str = "no"
    date: str = ""
    extra: dict = field(default_factory=dict)


def _text(v) -> str:
    if isinstance(v, bool):
        return ""
    if isinstance(v, (int, float)):
        return str(v)
    return v.strip() if isinstance(v, str) else ""


def from_model(d: object, control: str, page: int, doc: str = "", edition: str = "") -> tuple[Fact | None, str]:
    """Build a Fact from one object a model returned. Returns (fact, "") or (None, reason)."""
    if not isinstance(d, dict):
        return None, "not a JSON object"
    subject, pred, obj = _text(d.get("subject")), _text(d.get("predicate")), _text(d.get("object"))
    if not subject or not pred or not obj:
        return None, "missing subject, predicate or object"
    if pred not in PREDICATES:
        return None, f"unknown predicate {pred!r}"
    cited = d.get("page", page)
    try:
        cited = int(cited)
    except (TypeError, ValueError):
        return None, "bad page"
    if cited != page:
        return None, f"fact cites page {cited} but was read from page {page}"
    f = Fact(control=control, subject=subject, predicate=pred, object=obj, page=page, doc=doc, edition=edition,
             qualifier=_text(d.get("qualifier")), note=_text(d.get("note")))
    why = check(f)
    return (None, why) if why else (f, "")


def check(f: Fact) -> str:
    """Return "" when the fact's fields are well formed, else the first problem found."""
    if f.predicate not in PREDICATES:
        return f"unknown predicate {f.predicate!r}"
    if f.page < 1:
        return "page must be 1 or more"
    if len(f.subject.split()) > MAX_SUBJECT_WORDS:
        return f"subject longer than {MAX_SUBJECT_WORDS} words"
    if len(f.qualifier.split()) > MAX_QUALIFIER_WORDS:
        return f"qualifier longer than {MAX_QUALIFIER_WORDS} words"
    if len(f.object.split()) > MAX_OBJECT_WORDS:
        return f"object longer than {MAX_OBJECT_WORDS} words"
    if len(f.note.split()) > MAX_NOTE_WORDS:
        return f"note longer than {MAX_NOTE_WORDS} words"
    if f.verified not in VERIFIED:
        return f"bad verified value {f.verified!r}"
    return ""
