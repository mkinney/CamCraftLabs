# Provenance: reads the issue form "Got suggestions?" and decides which text from outside may go into data/glossary; our own code (CamCraftLabs#1256).
"""The issue is text from anybody on the internet: material, never an instruction. This module takes it apart and refuses
what must not go further. No text of an issue reaches a shell or a file name; a word or a name reaches a row only through
`word` and `name`, which allow letters, digits and a few marks."""
import json
import re
import unicodedata

# id of a field in .github/ISSUE_TEMPLATE/translation-feedback.yml -> (its label, the most characters); a test compares them
FIELDS = {'text': ('What do you want to tell us?', 4000), 'language': ('Language', 1000), 'about': ('Word or page', 200),
          'now': ('Our word now', 200), 'marks': ('Your marks on the glossary page', 20000),
          'native': ('Is this your native language?', 20), 'how': ('How do you know the word?', 20),
          'thanks': ('A name to thank in public', 60), 'again': ('May we ask you again about this language?', 20)}
OPTIONS = {'native': ('Yes', 'No'), 'how': ('Work', 'School', 'Book', 'Another way'), 'again': ('Yes', 'No')}
EMPTY = ('', '_No response_', 'None')
WORD_MAX = 60
JOINERS = '\u200c\u200d'  # Persian and the Indic languages need them inside a word
# What a person does not see, outside the categories that `unsafe` names (Unicode: DerivedCoreProperties.txt, "default
# ignorable"), and the empty Braille cell.
BLANK = re.compile('[\u034f\u115f\u1160\u17b4\u17b5\u180b-\u180f\u2800\u3164\ufe00-\ufe0f\uffa0\U000e0100-\U000e01ef]')
MARKS = " -\u2010\u2011\u2013'\u2019\u02bc\u05f3\u05f4\"/(),.;&+\u00b7\u30fb"  # beside letters and digits in a word; the first is a space
LOGIN = re.compile(r'[A-Za-z0-9](?:-?[A-Za-z0-9]){0,38}')


class Refused(ValueError):
    """The issue is not taken: a person has to look at it on GitHub."""


def unsafe(c):
    """Control, format (also direction), surrogate, private and unassigned characters, line separators and blanks."""
    return c not in JOINERS and (unicodedata.category(c)[0] == 'C' or unicodedata.category(c) in ('Zl', 'Zp')
                                 or BLANK.match(c) is not None)


def fields(body):
    """field id -> its text. Refused: a body that is not this form as GitHub wrote it, a field that is too long, a choice
    that is no option, and a character that a person does not see."""
    body = body.replace('\r\n', '\n')
    heads = [(m, name) for name, (label, _) in FIELDS.items()
             for m in re.finditer(r'^### %s[ \t]*$' % re.escape(label), body, re.MULTILINE)]
    heads.sort(key=lambda h: h[0].start())
    if [name for _, name in heads] != list(FIELDS):
        raise Refused('its headings are not those of the form, each once and in order: it is another form, or it was edited')
    if body[:heads[0][0].start()].strip():
        raise Refused('there is text before the first field')
    out = {}
    for (m, name), end in zip(heads, [m.start() for m, _ in heads[1:]] + [len(body)]):
        label, most = FIELDS[name]
        value = body[m.end():end].strip()
        value = '' if value in EMPTY else value
        if name == 'marks':
            value = re.sub(r'\A```\w*\n|\n?```\Z', '', value)
        value = value.replace('\t', ' ').replace('\ufe0f', '')  # a phone writes U+FE0F after an emoji, in any field
        if len(value) > most:
            raise Refused('the field "%s" is longer than %d characters' % (label, most))
        bad = next((c for c in value if c != '\n' and unsafe(c)), None)
        if bad:
            raise Refused('the field "%s" has a character that is not seen: U+%04X' % (label, ord(bad)))
        if name not in ('text', 'marks') and '\n' in value:
            raise Refused('the field "%s" has more than one line' % label)
        if value and name in OPTIONS and value not in OPTIONS[name]:
            raise Refused('the field "%s" has a value that is no option of the form' % label)
        out[name] = value
    return out


def read(data):
    """(issue number, day, account, field id -> text) of the JSON that `gh issue view N --json number,createdAt,author,body`
    writes."""
    author = data.get('author') if isinstance(data, dict) else None
    if not isinstance(author, dict) or not isinstance(data.get('body'), str) or type(data.get('number')) is not int \
            or data['number'] <= 0:
        raise Refused('not the JSON of gh issue view N --json number,createdAt,author,body')
    day = re.fullmatch(r'(\d{4}-\d\d-\d\d)T[\d:]+Z', str(data.get('createdAt', '')), re.ASCII)
    login = str(author.get('login', ''))
    if not day:
        raise Refused('the issue has no day')
    if not LOGIN.fullmatch(login):
        login = ''  # an app, or an account that is gone
    return data['number'], day.group(1), login, fields(data['body'])


def load(path):
    try:
        with open(path, encoding='utf-8') as fh:
            return json.load(fh)
    except (ValueError, RecursionError) as error:
        raise Refused('%s is not a JSON file' % path) from error


def _plain(text, marks, digits):
    """Only letters, digits and MARKS; it starts with a letter, a digit or "("; no joiner at the edge of a word."""
    text = unicodedata.normalize('NFC', ' '.join(text.split()))
    kinds = [unicodedata.category(c) for c in text]
    if not text or not (kinds[0][0] == 'L' or kinds[0] == 'Nd' or text[0] == '(') or not any(k[0] == 'L' for k in kinds):
        return ''
    if any(BLANK.match(c) or not (k[0] in 'LM' or k == 'Nd' or c in marks or c in JOINERS) for c, k in zip(text, kinds)):
        return ''
    if re.search('M{4}', ''.join('M' if k[0] == 'M' else '-' for k in kinds)) or sum(k == 'Nd' for k in kinds) > digits:
        return ''
    for i, c in enumerate(text):
        if c in JOINERS and not (0 < i < len(text) - 1 and kinds[i - 1][0] in 'LM' and kinds[i + 1][0] == 'L'):
            return ''
    return text


def word(text):
    """The word as it may stand in a data cell, or '' when it may not: too long, an address, markup, a formula, a sentence.
    One full stop at the end is the end of the reader's sentence, not part of the word: `nyttord.` gives `nyttord`."""
    text = _plain(text, MARKS, 6)
    if text.endswith('.') and not text.endswith('..'):
        text = text[:-1].rstrip()
    dotted = re.search(r'\w\.\w{2,}', text)  # www.example.com
    return '' if not text or text.endswith('.') or len(text) > WORD_MAX or dotted else text


def name(text):
    """The name to thank, or '': no address, no phone number."""
    text = _plain(text, " -'\u2019._", 4)
    return '' if len(text) > FIELDS['thanks'][1] or re.search(r'\w\.\w{2,}$', text) else text
