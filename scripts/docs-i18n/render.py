# Provenance: writes the translated page `name.<lang>.md` from the English page and the memory; our own code, from Zola's public docs on multilingual sites and heading ids (CamCraftLabs#768).
# Library for docs_i18n.py. Standard library only.
import posixpath
import re
import unicodedata

import mdpage
from keep import needs_translation, parts

# What Zola's slugs make of the signs in our headings that Unicode does not decompose to ASCII.
SIGNS = {'×': 'x', '–': '-', '—': '-', '’': '-', 'ø': 'o', 'Ø': 'o', '°': 'deg', 'µ': 'u', 'ß': 'ss'}


def plain(text):
    """The words of a heading without its Markdown."""
    text = re.sub(r'!?\[([^\]]*)\]\([^)]*\)', r'\1', text)
    return re.sub(r'`+|\*\*|(?<!\w)[*_]|[*_](?!\w)', '', text)


def zola_slug(text):
    text = ''.join(SIGNS.get(c, c) for c in plain(text))
    text = unicodedata.normalize('NFKD', text).encode('ascii', 'ignore').decode('ascii')
    return re.sub(r'[^a-z0-9]+', '-', text.lower()).strip('-')


def github_slug(text):
    return re.sub(r'[^\w\- ]', '', plain(text).lower()).strip().replace(' ', '-')


def anchors(pieces, slug):
    """The id of each heading of the English page, by piece index; a repeated heading gets -1, -2, as both sites do."""
    taken, out = {p.anchor for p in pieces if p.anchor}, {}
    for i, p in enumerate(pieces):
        if p.kind != 'heading':
            continue
        name = base = p.anchor or slug(p.text)
        n = 0
        while not p.anchor and name in taken:
            n += 1
            name = '%s-%d' % (base, n)
        taken.add(name)
        out[i] = name
    return out


def sibling(page, lang):
    return page[:-len('.md')] + '.%s.md' % lang


def local_target(page, target):
    """(page of the docs that a link names, its #anchor), or (None, '') for any other link."""
    path, mark, anchor = target.partition('#')
    if not path.endswith('.md') or re.match(r'[a-z]+:', path):
        return None, ''
    if path.startswith('@/'):
        return 'site/content/' + path[2:], mark + anchor
    return posixpath.normpath(posixpath.join(posixpath.dirname(page), path)), mark + anchor


def relink(page, text, lang, done):
    """Points each link to a page that is translated too at its translation; other links stay."""
    for kind, value, start, end in reversed(parts(text)):
        if kind != 'link':
            continue
        target = value[1:-1].split(' ')[0]
        if local_target(page, target)[0] in done:
            path, mark, anchor = target.partition('#')
            text = text[:start] + value.replace(target, sibling(path, lang) + mark + anchor, 1) + text[end:]
    return text


def front_line(raw, lang):
    """A front matter line that a translation cannot share: aliases stay with the English page, a fixed path moves."""
    if re.match(r'aliases\s*=', raw):
        if not re.match(r'aliases\s*=\s*\[[^\]]*\]\s*$', raw):
            raise ValueError('aliases over several lines are not supported')
        return ''
    return re.sub(r'^(path\s*=\s*")/?', lambda m: m.group(1) + lang + '/', raw)


def notice(reviewed):
    """For the site's template: it shows a machine translation notice while `translation_reviewed` is false."""
    return 'machine_translated = true\ntranslation_reviewed = %s\n' % ('true' if reviewed else 'false')


def render(page, pieces, lang, find, done):
    """(text of the translated page, segments still in English). `done` holds the pages that have a translation."""
    zola = bool(pieces) and pieces[0].raw.rstrip() == '+++'
    ids = anchors(pieces, zola_slug if zola else github_slug)
    reviewed = reviewed_all(pieces, page, find)
    out, missing, front, extra = [], 0, zola, False
    for i, p in enumerate(pieces):
        if p.text is None:
            raw = p.raw
            if front and i:
                if raw.rstrip() == '+++':
                    front = False
                    raw = ('' if extra else '\n[extra]\n' + notice(reviewed)) + raw
                elif raw.strip() == '[extra]':
                    extra = True
                    raw += notice(reviewed)
                else:
                    raw = front_line(raw, lang)
            out.append(raw)
            continue
        entry = find(page, p.hash) if needs_translation(p.text) else None
        if entry is None and needs_translation(p.text):
            missing += 1
        text = relink(page, entry['text'] if entry else p.text, lang, done)
        if p.kind == 'heading' and not p.anchor:
            if zola:
                out.append(mdpage.fill(p, text, ' {#%s}' % ids[i]))
                continue
            # Always, also without a link on this page: other pages link here. Inside the heading, so no block changes.
            # After the text of an underlined heading: a line that starts with a tag can read as HTML.
            tag = '<a id="%s"></a>' % ids[i]
            text = text + tag if p.underlined else tag + text
        out.append(mdpage.fill(p, text))
    if not zola:
        out.insert(0, '<!-- machine translated from %s; reviewed: %s -->\n\n' % (
            posixpath.basename(page), 'yes' if reviewed else 'no'))
    return ''.join(out), missing


def reviewed_all(pieces, page, find):
    entries = [find(page, p.hash) for p in pieces if p.text is not None and needs_translation(p.text)]
    return all(e and e['reviewed'] for e in entries)


def verify(pieces, text):
    """Reads the written page again: its blocks and everything that is not a segment are the English page's."""
    body = re.sub(r'\A<!-- machine translated from .*? -->\n\n', '', text)
    want, got = after_front(pieces), after_front(mdpage.parse(body))
    if mdpage.skeleton(want) != mdpage.skeleton(got):
        for a, b in zip(mdpage.skeleton(want), mdpage.skeleton(got)):
            if a != b:
                raise ValueError('the page changed its form: %r became %r' % (a, b))
        raise ValueError('the page changed its number of blocks')


def after_front(pieces):
    if not pieces or pieces[0].raw.rstrip() != '+++':
        return pieces
    end = next(i for i, p in enumerate(pieces[1:], 1) if p.raw.rstrip() == '+++')
    return pieces[end + 1:]
