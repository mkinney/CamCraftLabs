# Provenance: command line of the docs translation pipeline: plan, apply, build, check, status; our own code (CamCraftLabs#768).
# Standard library and git only; run with python3 -I. See README.md.
from __future__ import annotations

import argparse
import datetime
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # python3 -I leaves the script's folder off the path
import additions  # noqa: E402
import build  # noqa: E402
import changed  # noqa: E402
import jobs  # noqa: E402
import links  # noqa: E402
import mdbook  # noqa: E402
import segment  # noqa: E402
from glossary import REPO, Glossary  # noqa: E402
from memory import Memory  # noqa: E402
from pages import Source  # noqa: E402
from projects import PROJECTS  # noqa: E402


def _extra(a, src) -> tuple[str, ...]:
    return additions.texts(src.project, a.target)


def _additions(a, src, lang: str, memory: Memory) -> additions.Additions:
    return additions.Additions(src.project, a.target, src.path, src.commit, lang, a.layout, memory)


def cmd_status(a, src, pages) -> int:
    words = sum(len(t.split()) for t in pages.values())
    print('%s at %s: %d pages, %d words, %d segments' % (
        a.path, src.commit[:10], len(pages), words, sum(len(segment.segments(t)) for t in pages.values())))
    for lang in a.lang:
        todo = jobs.pending(pages, Memory(a.memory, lang), src.ui(lang), _extra(a, src))
        print('%s: %d segments to translate, %d words' % (lang, len(todo), sum(len(s['text'].split()) for s in todo)))
    return 0


def cmd_plan(a, src, pages) -> int:
    for lang in a.lang:
        memory = Memory(a.memory, lang)
        todo = jobs.pending(pages, memory, src.ui(lang), _extra(a, src))
        changed.add_before(todo, pages, memory, _extra(a, src))
        for name in jobs.write(a.jobs, lang, todo, Glossary(a.glossary, lang, src.project.skip_origins), a.words):
            print(name)
    return 0


def cmd_apply(a, src, pages) -> int:
    failed = False
    for lang in a.lang:
        memory = Memory(a.memory, lang)
        glossary = Glossary(a.glossary, lang, src.project.skip_origins)
        good, refused, wrong = jobs.take(a.jobs, lang, pages, src.ui(lang), memory, glossary, a.model, a.date,
                                         not a.dry_run, _extra(a, src))
        for line in refused:
            print('%s refused  %s' % (lang, line))
        for line in wrong:
            print('%s glossary %s' % (lang, line))
        print('%s: %d accepted%s, %d refusals, %d glossary violations' % (
            lang, good, ' (dry run, nothing stored)' if a.dry_run else '', len(refused), len(wrong)))
        failed = failed or bool(refused)
    return 1 if failed else 0


def cmd_build(a, src, pages) -> int:
    missing, all_adds = 0, []
    for lang in a.lang:
        memory, ui, linked = Memory(a.memory, lang), src.ui(lang), build.linked_ids(pages)
        adds = _additions(a, src, lang, memory)
        all_adds.append(adds)
        if adds.missing():
            print('%s: %d texts of the banner, notice or footer have no translation' % (lang, adds.missing()))
            missing += adds.missing()
        for path, text in pages.items():
            page, count = build.translate_page(text, memory, ui, a.layout, linked, path, adds)
            target = os.path.join(a.out, build.target_path(path, lang, a.layout))
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target, 'w', encoding='utf-8', newline='\n') as fh:
                fh.write(page)
            missing += count['missing']
            print('%s: %d segments, %d left in English, %d reviewed' % (
                target, count['segments'], count['missing'], count['reviewed']))
    if a.target == 'labs':
        build.write_index(a.out, pages, all_adds)
    return 1 if missing else 0


def cmd_check(a, src, pages) -> int:
    failed = False
    report = {}
    for lang in a.lang:
        memory, ui = Memory(a.memory, lang), src.ui(lang)
        errors = build.check_pages(pages, a.out, lang, a.layout, memory, ui, _additions(a, src, lang, memory))
        lost, good, without = links.check(pages, a.out, lang, a.layout, src.path)
        errors += lost
        missing = len(jobs.pending(pages, memory, ui, _extra(a, src)))
        terms = build.glossary_report(pages, memory, ui, Glossary(a.glossary, lang, src.project.skip_origins))
        report[lang] = {'page_errors': errors, 'missing': missing, 'glossary': terms}
        for e in errors:
            print('%s %s' % (lang, e))
        for v in terms['violations']:
            print('%s glossary: %s %s: "%s"' % (lang, v['page'], v['hash'], v['term']))
        print('%s: %d page errors, %d segments missing; glossary: %d uses, %d ok, %d declared another sense, '
              '%d violations' % (lang, len(errors), missing, terms['uses'], terms['ok'], terms['other_sense'],
                                 len(terms['violations'])))
        print('%s: %d links lead to a translated page, %d to a page with no translation' % (lang, good, without))
        if mdbook.SUMMARY in pages and src.project.mdbook:
            for c in mdbook.not_there(pages[mdbook.SUMMARY], os.path.join(a.out, lang)):
                print('%s: the menu names %s, which is not in the folder: mdBook stops or writes an empty page' % (lang, c))
        failed = failed or bool(errors or missing or (a.strict_glossary and terms['violations']))
    if a.report:
        with open(a.report, 'w', encoding='utf-8', newline='\n') as fh:
            json.dump({'commit': src.commit, 'languages': report}, fh, ensure_ascii=False, indent=1)
            fh.write('\n')
    return 1 if failed else 0


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description='Translate Markdown docs with a memory, a glossary and checks.')
    sub = ap.add_subparsers(dest='cmd', required=True)
    for name, text in (('status', 'count what is left to translate'), ('plan', 'write the job files'),
                       ('apply', 'check the answers and store them'), ('build', 'write the translated pages'),
                       ('check', 'compare the built pages with the English pages')):
        p = sub.add_parser(name, help=text)
        p.add_argument('--repo', required=True, help='a CamCraft or SolidCraft checkout (read with git only)')
        p.add_argument('--ref', required=True, help='the commit or branch to translate')
        p.add_argument('--path', required=True, help='the folder of pages, for example docs/user-guide')
        p.add_argument('--lang', action='append', required=True, help='a glossary language; repeat for more')
        p.add_argument('--memory', required=True, help='the folder of the translation memory')
        p.add_argument('--project', choices=sorted(PROJECTS), default='camcraft',
                       help='whose docs: the notice and the app label catalogue')
        p.add_argument('--target', choices=additions.TARGETS, default='labs',
                       help='labs: a preview with the banner, feedback to Labs; project: for the project\'s own repository')
        p.add_argument('--page', action='append', default=[], help='a page below --path to take; repeat (default: all)')
        if name in ('plan', 'apply', 'check'):
            p.add_argument('--glossary', default=os.path.join(REPO, 'data', 'glossary'))
        if name in ('plan', 'apply'):
            p.add_argument('--jobs', required=True, help='the folder of the job files')
        if name in ('build', 'check'):
            p.add_argument('--out', required=True, help='the folder of the translated pages')
            p.add_argument('--layout', choices=['folder', 'suffix'], default='folder')
        if name == 'plan':
            p.add_argument('--words', type=int, default=1500, help='words of English text per job')
        if name == 'apply':
            p.add_argument('--model', required=True, help='who translated, written into each record')
            p.add_argument('--date', default=datetime.date.today().isoformat())
            p.add_argument('--dry-run', action='store_true', help='check the answers only')
        if name == 'check':
            p.add_argument('--strict-glossary', action='store_true', help='fail on a glossary violation too')
            p.add_argument('--report', help='write the result as JSON')
    a = ap.parse_args(argv)
    try:
        src = Source(a.repo, a.ref, a.path, PROJECTS[a.project], a.page)
        if src.project.mdbook and getattr(a, 'layout', 'folder') != 'folder':
            raise ValueError('an mdBook has one folder for each language: use --layout folder')
        return {'status': cmd_status, 'plan': cmd_plan, 'apply': cmd_apply, 'build': cmd_build,
                'check': cmd_check}[a.cmd](a, src, src.pages())
    except (ValueError, OSError) as e:
        print('error: %s' % e, file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
