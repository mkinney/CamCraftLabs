"""Record: one recorded run of intake, extract, verify and audit on a document you own.

Provenance: our own driver (CamCraftLabs#187), the shape of ncfacts-extract's recorded run
(docs/decisions/6-ncfacts-extract-part2.md): two different models, `audit --strict`, and only the
records that passed every check are kept. It writes two files for the repository:

  <name>.candidates.jsonl  the records that passed, in the form crates/formulas/tests/candidates.rs reads;
  <name>.run.json          the commands, the model names and the counts of each step.

The draft, the checked file and the page text stay in the local work folder. The run record holds no
URL, key, page text or local path: commands are written with `<pdf>` and `<work>` in place of paths.
`check_run` re-checks a committed pair without the document (CI).
"""

from __future__ import annotations

import json
import os
import shlex

from formulas_extract import __version__, audit, extract, verify
from formulas_extract.verify import model_of
from ncfacts_extract import intake
from ncfacts_extract.backend import Backend

ISSUE = "CamCraftLabs#187"
RUN_SUFFIX = ".run.json"
CANDIDATES_SUFFIX = ".candidates.jsonl"


def _write(path: str, records: list[dict]) -> None:
    with open(path, "w", encoding="utf-8") as f:
        for r in records:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")


def _commands(a, pdf_given: bool) -> list[str]:
    """The four CLI commands that do the same as this run, with placeholders in place of local paths."""
    cite = ["--ref", a.ref] if a.ref else ["--citation", a.citation] + (["--isbn", a.isbn] if a.isbn else [])
    draft_f, checked_f = f"<work>/{a.name}.formulas.draft.jsonl", f"<work>/{a.name}.formulas.checked.jsonl"
    cmds = []
    if pdf_given:
        cmds.append(["formulas-extract", "intake", "<pdf>", "--name", a.name, "--doc", a.doc, "--ocr", a.ocr,
                     "--work", "<work>"])
    cmds += [["formulas-extract", "extract", "<work>", "--backend", a.extract_backend, "--pages", a.pages, *cite,
              "--out", draft_f],
             ["formulas-extract", "verify", draft_f, "--work", "<work>", "--backend", a.verify_backend,
              "--out", checked_f],
             ["formulas-extract", "audit", checked_f, "--work", "<work>", "--strict",
              "--pass-out", a.name + CANDIDATES_SUFFIX]]
    return [shlex.join(c) for c in cmds]


def run(a, extractor: Backend, verifier: Backend, refs: set[str] | None, log=print) -> int:
    """One recorded run. Exit code: 0 when at least one record passed and the written candidates
    audit clean, 1 when none passed, 2 when a step could not run (nothing is written then)."""
    if model_of(extractor.ident) == model_of(verifier.ident):
        log(f"record: the verifier must be another model than the extractor ({extractor.ident}, {verifier.ident})")
        return 2
    pdf_given = not os.path.isdir(a.source)
    work = a.source if not pdf_given else (a.work or os.path.join("formulas-extract-work", a.name))
    if pdf_given:
        info = intake.run(a.source, work, a.name, a.doc, a.edition, a.ocr, a.split, log=log)
        log(f"record: intake {info['pages']} pages -> {work}")
    last = int(intake.load(work)["pages"])

    drafts, x_stats = extract.run(work, extractor, a.pages, a.ref or "", a.citation or "", a.isbn or "", log=log)
    if x_stats["pages"] and x_stats["failed_pages"] == x_stats["pages"]:
        log(f"record: every page failed in extract, nothing written: {json.dumps(x_stats, sort_keys=True)}")
        return 2
    draft_f = os.path.join(work, f"{a.name}.formulas.draft.jsonl")
    _write(draft_f, drafts)

    checked, v_stats = verify.run(work, drafts, verifier, False, log=log)
    if not checked and v_stats.get("unchecked", 0):
        log(f"record: nothing passed verify and some records went unchecked: {json.dumps(v_stats, sort_keys=True)}")
        return 2
    checked_f = os.path.join(work, f"{a.name}.formulas.checked.jsonl")
    _write(checked_f, checked)

    findings, a_stats, passed = audit.run(checked_f, work, refs)
    os.makedirs(a.out_dir, exist_ok=True)
    cand_f = os.path.join(a.out_dir, a.name + CANDIDATES_SUFFIX)
    _write(cand_f, passed)
    # The file that goes to the repository is audited again on its own, with the page text.
    again, _, _ = audit.run(cand_f, work, refs)

    record = {
        "issue": ISSUE,
        "tool": f"formulas-extract {__version__}",
        "date": extract.today(),
        "document": {"name": a.name, "title": a.doc, "pdf_pages": last},
        "pages": a.pages,
        "extractor": extractor.ident,
        "verifier": verifier.ident,
        "commands": _commands(a, pdf_given),
        "counts": {"extract": x_stats, "verify": v_stats, "audit": a_stats},
        "audit_findings": sorted({f"{f.check}:{f.field}" for f in findings}),
        "candidates": {"file": os.path.basename(cand_f), "records": len(passed), "audit_findings": len(again)},
    }
    run_f = os.path.join(a.out_dir, a.name + RUN_SUFFIX)
    with open(run_f, "w", encoding="utf-8") as f:
        json.dump(record, f, ensure_ascii=False, indent=1, sort_keys=True)
        f.write("\n")
    log(f"record: {len(passed)} of {len(checked)} checked records passed the audit -> {cand_f}, {run_f}")
    if again:
        # Exit 2 means nothing was written: remove the pair so a bad run cannot be committed by mistake.
        for p in (cand_f, run_f):
            os.remove(p)
        log(f"record: the written candidates have {len(again)} audit findings; nothing kept: "
            f"{json.dumps(sorted({f'{f.check}:{f.field}' for f in again}))}")
        return 2
    return 0 if passed else 1


def check_run(run_f: str, refs: set[str] | None) -> list[str]:
    """Problems of a committed run record and its candidates file, without the document. Empty: fine."""
    with open(run_f, encoding="utf-8") as f:
        raw = f.read()
    rec = json.loads(raw)
    out = []
    for rx, why in audit.PRIVATE:
        if rx.search(raw):
            out.append(f"run record: {why}")
    out += [f"run record: {x.check} ({x.detail})" for x in audit.nc_audit.scan_text(0, "(run)", raw, [])]
    if "://" in raw:
        out.append("run record: holds a URL")
    for k in ("issue", "date", "document", "pages", "extractor", "verifier", "commands", "counts", "candidates"):
        if k not in rec:
            out.append(f"run record: no {k!r}")
    if out:
        return out
    if model_of(rec["extractor"]) == model_of(rec["verifier"]):
        out.append("run record: extractor and verifier are the same model")
    cand = rec["candidates"]
    cand_f = os.path.join(os.path.dirname(run_f), cand["file"])
    if not os.path.isfile(cand_f):
        return out + [f"no candidates file {cand['file']}"]
    findings, stats, passed = audit.run(cand_f, None, refs)
    out += [f"{cand['file']} line {x.line}: {x.check} {x.field}: {x.detail}" for x in findings]
    if stats["records"] == 0:
        out.append(f"{cand['file']}: no record passed")
    if stats["records"] != cand["records"] or cand["records"] != rec["counts"]["audit"]["passed"]:
        out.append(f"{cand['file']}: {stats['records']} records, the run record says {cand['records']}")
    if cand.get("audit_findings") != 0:
        out.append("run record: the candidates did not audit clean")
    if not rec["counts"]["audit"].get("wording_checked"):
        out.append("run record: the audit ran without the page text (--strict needs --work)")
    for r in passed:
        c = r.get("checked", {})
        if (c.get("extractor"), c.get("verifier")) != (rec["extractor"], rec["verifier"]):
            out.append(f"{cand['file']} {r.get('id')}: checked block names other models than the run record")
    return out
