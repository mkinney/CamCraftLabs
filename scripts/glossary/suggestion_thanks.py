# Provenance: thanks the reader on a `translation-feedback` issue whose words are in data/glossary; our own code (CamCraftLabs#1256).
"""The workflow translation-thanks.yml runs it on main when such an issue is closed.

    python3 -I scripts/glossary/suggestion_thanks.py 12 [--dry-run]

It looks for the rows that name the issue as their source (suggestions.py writes them) and posts a comment with a link to
each word. No row, or thanks already said: it posts nothing. It reads no text of the issue, and the comment has only our
own words, so nothing from outside goes back out. It needs `gh` (GH_TOKEN, GH_REPO).
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import quote

sys.path.insert(0, str(Path(__file__).resolve().parent))
import termbase as tb  # noqa: E402

PAGE = 'https://labs.craftydevs.org/docs/glossary/'
SAID = '<!-- translation-thanks -->'
MOST = 20  # words in one comment


def words(number, glossary=tb.GLOSSARY):
    """[(language, term)] of the rows whose source is the issue."""
    source = re.compile(r'\b(?:native reader|reader suggestion), issue %d\b' % number)
    found = {(r['language'], r['term']): None for lang in tb.languages(glossary) for r in tb.language_rows(glossary, lang)
             if r['origin'] in ('native-review', 'reader') and source.search('%s; %s' % (r['source'], r['note']))}
    return list(found)


def text(found):
    links = ['- [%s (%s)](%s?lang=%s&q=%s)' % (re.sub(r'([\[\]\\*_`<>])', r'\\\1', term), lang, PAGE, lang, quote(term, safe=''))
             for lang, term in found[:MOST]]
    more = ['', 'and %d more.' % (len(found) - MOST)] if len(found) > MOST else []
    return '\n'.join([SAID, 'Thank you! What you told us is in the glossary now. The page shows it in a few minutes:', '',
                      *links, *more])


def gh(*args, stdin=None):
    return subprocess.run(['gh', *args], input=stdin, capture_output=True, encoding='utf-8', check=True).stdout


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('issue', type=int)
    ap.add_argument('--dry-run', action='store_true', help='print the comment, post nothing')
    args = ap.parse_args(argv)
    sys.stdout.reconfigure(encoding='utf-8')
    found = words(args.issue)
    if args.issue <= 0 or not found:
        print('no word of the glossary has issue %d as its source: nothing to say' % args.issue)
        return 0
    if args.dry_run:
        print(text(found))
        return 0
    try:
        before = json.loads(gh('issue', 'view', str(args.issue), '--json', 'comments'))['comments']
        if any(c['body'].startswith(SAID) for c in before):
            print('thanks already said')
            return 0
        gh('issue', 'comment', str(args.issue), '--body-file', '-', stdin=text(found))
    except (subprocess.CalledProcessError, OSError) as error:
        print('suggestion_thanks: %s' % (getattr(error, 'stderr', '') or error), file=sys.stderr)
        return 1
    print('thanks said, %d word(s)' % len(found))
    return 0


if __name__ == '__main__':
    sys.exit(main())
