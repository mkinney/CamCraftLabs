# Provenance: command line of the docs translation pipeline: plan, apply, build, check, status, feedback; our own code (CamCraftLabs#768).
# Standard library and git only; run with python3 -I. See README.md.
from __future__ import annotations

import argparse
import datetime
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # python3 -I leaves the script's folder off the path
import additions  # noqa: E402
import build  # noqa: E402
import changed  # noqa: E402
import checks  # noqa: E402
import feedback  # noqa: E402
import jobs  # noqa: E402
import links  # noqa: E402
import mdbook  # noqa: E402
import rendered  # noqa: E402
import report  # noqa: E402
import segment  # noqa: E402
import terms as term_uses  # noqa: E402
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
        tag = report.TAGS.get(lang, lang)
        memory, ui = Memory(a.memory, lang), src.ui(tag)
        todo = jobs.pending(pages, memory, ui, _extra(a, src))
        print('%s: %d segments to translate, %d words' % (lang, len(todo), sum(len(s['text'].split()) for s in todo)))
        glossary = Glossary(a.glossary, tag, src.project.skip_origins) if a.term else None
        for term in a.term:
            found = term_uses.segments(term, pages, memory, ui, glossary, _extra(a, src))
            print('%s: "%s" (%s) is in %d segments' % (
                lang, term, '; '.join(glossary.entries[term].words) or 'no enforced word', len(found)))
            for h, on, state, text in found:
                print('%s %s  %s  %s\n    %s' % (lang, h, ', '.join(on), state, feedback.printable(text)))
    return 0


def cmd_plan(a, src, pages) -> int:
    for lang in a.lang:
        memory = Memory(a.memory, lang)
        todo = jobs.pending(pages, memory, src.ui(lang), _extra(a, src))
        changed.add_before(todo, pages, memory, _extra(a, src))
        for name in jobs.write(a.jobs, lang, todo, Glossary(a.glossary, lang, src.project.skip_origins), a.words, a.rules or lang):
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
        errors += ['the page %s is on the generated list, but the book has it as a source page now: the list is '
                   'stale, take the page out of it and translate it' % p
                   for p in sorted(src.project.generated & set(pages))]
        if mdbook.SUMMARY in pages and src.project.mdbook:
            errors += ['the menu names %s, which is not in the folder: mdBook stops or writes an empty page' % c
                       for c in mdbook.not_there(pages[mdbook.SUMMARY], os.path.join(a.out, lang),
                                                 src.project.generated)]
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
        failed = failed or bool(errors or missing or (a.strict_glossary and terms['violations']))
    if a.report:
        with open(a.report, 'w', encoding='utf-8', newline='\n') as fh:
            json.dump({'commit': src.commit, 'languages': report}, fh, ensure_ascii=False, indent=1)
            fh.write('\n')
    return 1 if failed else 0


def cmd_feedback(a, src, pages) -> int:
    number, f = feedback.read_issue(a.issue)
    lang, what, show = f['language'], f['what'].casefold(), feedback.printable
    path = feedback.page_of(f['page'], src.project.name, src.path, pages)
    if what not in ('translation', 'english text'):
        raise ValueError('the issue does not say if it is about the translation or the English text: "%s"' % show(f['what']))
    if not re.fullmatch(r'[A-Za-z]+(-[A-Za-z]+)*', lang):  # it becomes the name of a folder
        raise ValueError('the issue names no language: "%s"' % show(lang))
    tag = report.TAGS.get(lang, lang)
    glossary = Glossary(a.glossary, tag, src.project.skip_origins)
    memory, ui, url = Memory(a.memory, lang), src.ui(tag), src.project.official(src.path, path)
    found = feedback.places(path, pages, memory, ui, _extra(a, src), url)
    hits = [p for p in found if p.record['hash'] == (a.segment or f.get('segment'))]
    if not hits and not a.segment:  # no id in the issue, or the English text of the segment changed after the issue
        hits = feedback.find(f['paragraph'], found)
    if not hits and not f['paragraph'] and not a.segment:
        raise ValueError('segment %s is not on %s (%s) now, and the issue has no sentence to look for: the English text '
                         'changed after the issue. Ask which text is wrong, or name it with --segment' % (
                             show(f.get('segment', '')), path, lang))
    if len(hits) != 1:
        near = feedback.nearest(f['paragraph'], found)
        for p in hits[:10] or ([near] if near else []):
            print('%s  %s' % (p.record['hash'], show(p.text)))
        raise ValueError('%d paragraphs of %s (%s) have the text of the issue%s; name one with --segment. The page of '
                         'the issue is from commit %s, --ref is %s' % (
                             len(hits), path, lang, '' if hits else ' (the most similar one is above)' if near else '',
                             show(f['commit']) or '(not given)', src.commit))
    place = hits[0]
    h, old = place.record['hash'], place.record
    on, kinds = feedback.uses(h, pages, _extra(a, src))
    print('issue %s: %s (%s), segment %s, reviewed: %s, on %d page%s' % (
        number, path, lang, h, old['reviewed'], len(on), '' if len(on) == 1 else 's: ' + ', '.join(on)))
    print('English  %s\nnow      %s' % (show(place.seg.text), show(place.text)))
    if what == 'english text':
        print('wanted   %s\nThis is about the English text: change it at %s. Nothing is stored here.' % (
            show(f['suggestion']), url))
        return 2 if a.accept else 0
    if a.text:
        try:
            with open(a.text, encoding='utf-8') as fh:
                text = fh.read().strip()
        except UnicodeDecodeError as e:
            raise ValueError('%s: replacement text file is not valid UTF-8; '
                             'see docs/tools/docs-i18n-feedback-input.md' % a.text) from e
    else:
        text = feedback.whole(f['paragraph'], f['suggestion'], place)
    print('new      %s' % show(text))
    if 2 * len(text) < len(place.text):
        print('note     the new text is much shorter than the text of now: if it is for one sentence only, use --text')
    new, terms = feedback.stored(text, place, url), glossary.enforced(feedback.hide(place.seg.text, ui)[0])
    other = sorted(set(old['other_sense']) | set(a.other_sense))
    adds = additions.Additions(src.project, a.target, src.path, src.commit, lang, 'folder', memory)
    why = rendered.refusal(h, new, on, pages, ui, adds)
    bad = ([why] if why else []) + feedback.errors(place, new, kinds, ui)
    bad += ['--other-sense: the segment does not have the term %s' % t for t in a.other_sense if t not in terms]
    if terms and not a.accept:
        for t in terms:
            print('term     "%s": %s' % (t, '; '.join(glossary.entries[t].words)))
        print('         A wrong word here: correct data/glossary first, then `status --term` lists its segments.')
    for e in bad:
        print('refused  %s' % show(e))
    for t in feedback.violations(place, new, other, ui, glossary):
        print('glossary "%s" needs one of %s' % (t, glossary.entries[t].words))
    if bad:
        print('Nothing is stored. Write the whole paragraph with its Markdown to a file and give it with --text.')
        return 1
    if not a.accept:
        print('Nothing is stored. If the new text is right, run this again with --accept.')
        return 0
    memory.review(h, new, 'feedback CamCraftLabs#%s' % number, a.date, other)
    memory.save([])  # no order: the records stay where they are in the files
    print('stored as reviewed; build the pages again')
    return 0


def language_tag(value: str) -> str:
    """Use the feedback command's language spelling for folder selectors too."""
    if not re.fullmatch(r'[A-Za-z]+(-[A-Za-z]+)*', value):
        raise argparse.ArgumentTypeError('language must be ASCII letters separated by single hyphens (for example de or zh-CN)')
    return value


def calendar_date(value: str) -> str:
    """Keep provenance dates in the documented, unambiguous calendar form."""
    try:
        if not re.fullmatch(r'[0-9]{4}-[0-9]{2}-[0-9]{2}', value):
            raise ValueError('not YYYY-MM-DD')
        datetime.date.fromisoformat(value)
    except ValueError as e:
        raise argparse.ArgumentTypeError('date must be a real calendar date in YYYY-MM-DD form') from e
    return value


def read_pair_page(path: str) -> str:
    """Read local Markdown with its original line endings and name decoding failures."""
    try:
        with open(path, encoding='utf-8', newline='') as fh:
            return fh.read()
    except UnicodeDecodeError as e:
        raise ValueError('%s: Markdown input is not valid UTF-8' % path) from e


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description='Translate Markdown docs with a memory, a glossary and checks.')
    sub = ap.add_subparsers(dest='cmd', required=True)
    for name, text in (('status', 'count what is left to translate'), ('plan', 'write the job files'),
                       ('apply', 'check the answers and store them'), ('build', 'write the translated pages'),
                       ('check', 'compare the built pages with the English pages'),
                       ('feedback', 'take a "Suggest a change" or "wrong translation" issue into the memory')):
        p = sub.add_parser(name, help=text)
        p.add_argument('--repo', required=True, help='a CamCraft or SolidCraft checkout (read with git only)')
        p.add_argument('--ref', required=True, help='the commit or branch to translate')
        p.add_argument('--path', required=True, help='the folder of pages, for example docs/user-guide')
        if name != 'feedback':  # the issue names its language and page
            p.add_argument('--lang', type=language_tag, action='append', required=True, help='a glossary language; repeat for more')
            p.add_argument('--page', action='append', default=[], help='a page below --path to take; repeat (default: all)')
        p.add_argument('--memory', required=True, help='the folder of the translation memory')
        p.add_argument('--project', choices=sorted(PROJECTS), default='camcraft',
                       help='whose docs: the notice and the app label catalogue')
        p.add_argument('--target', choices=additions.TARGETS, default='labs',
                       help='labs: a preview with the banner, feedback to Labs; project: for the project\'s own repository')
        if name == 'status':
            p.add_argument('--term', action='append', default=[],
                           help='list each segment that uses this glossary term (English); repeat for more')
        if name in ('status', 'plan', 'apply', 'check', 'feedback'):
            p.add_argument('--glossary', default=os.path.join(REPO, 'data', 'glossary'))
        if name in ('plan', 'apply'):
            p.add_argument('--jobs', required=True, help='the folder of the job files')
        if name in ('build', 'check'):
            p.add_argument('--out', required=True, help='the folder of the translated pages')
            p.add_argument('--layout', choices=['folder', 'suffix'], default='folder')
        if name == 'plan':
            p.add_argument('--words', type=int, default=1500, help='words of English text per job')
            p.add_argument('--rules', type=language_tag, metavar='TAG',
                           help='take rules.d/TAG.md, for a --lang with another name there: pt-BR or pt-PT for pt, nb for no')
        if name == 'apply':
            p.add_argument('--model', required=True, help='who translated: nonblank UTF-8 text, written into each record')
            p.add_argument('--dry-run', action='store_true', help='check the answers only')
        if name in ('apply', 'feedback'):
            p.add_argument('--date', type=calendar_date, default=datetime.date.today().isoformat(),
                           help='provenance date as YYYY-MM-DD (default: today)')
        if name == 'feedback':
            p.add_argument('--issue', required=True, help='the file of `gh issue view N --json number,body`')
            p.add_argument('--segment', help='the id of the segment, when the text of the issue does not find it')
            p.add_argument('--text', help='a file with the whole new paragraph, instead of the suggestion of the issue')
            p.add_argument('--other-sense', action='append', default=[], metavar='TERM',
                           help='a glossary term that has another meaning in this segment; repeat for more')
            p.add_argument('--accept', action='store_true',
                           help='store the new text as reviewed; for a person who read it and knows the language')
        if name == 'check':
            p.add_argument('--strict-glossary', action='store_true', help='fail on a glossary violation too')
            p.add_argument('--report', help='write the result as JSON')
    pair = sub.add_parser('check-pair', help='compare two local Markdown pages without a memory')
    pair.add_argument('source', help='English Markdown file')
    pair.add_argument('translation', help='translated Markdown file')
    a = ap.parse_args(argv)
    if hasattr(a, 'lang'):
        a.lang = list(dict.fromkeys(a.lang))
    try:
        if a.cmd == 'check-pair':
            source = read_pair_page(a.source)
            target = read_pair_page(a.translation)
            errors = checks.page_errors(source, target)
            for error in errors:
                print(error)
            return 1 if errors else 0
        if a.cmd == 'apply' and (not a.model.strip() or re.search(r'[\ud800-\udfff]', a.model)):
            raise ValueError('--model must name the translator using nonblank UTF-8 text')
        if a.cmd == 'plan' and a.words <= 0:
            raise ValueError('--words must be a positive integer')
        if a.cmd == 'plan' and a.rules and (
                len(a.lang) > 1 or jobs.TAGS.get(a.rules, a.rules.split('-')[0]) != a.lang[0].split('-')[0]
                or not os.path.exists(os.path.join(jobs.LANG_RULES, a.rules + '.md'))):
            raise ValueError('--rules %s: rules.d has no such file for the one --lang' % a.rules)
        src = Source(a.repo, a.ref, a.path, PROJECTS[a.project], getattr(a, 'page', []))
        if src.project.mdbook and getattr(a, 'layout', 'folder') != 'folder':
            raise ValueError('an mdBook has one folder for each language: use --layout folder')
        return {'status': cmd_status, 'plan': cmd_plan, 'apply': cmd_apply, 'build': cmd_build,
                'check': cmd_check, 'feedback': cmd_feedback}[a.cmd](a, src, src.pages())
    except (ValueError, OSError) as e:
        print('error: %s' % e, file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
