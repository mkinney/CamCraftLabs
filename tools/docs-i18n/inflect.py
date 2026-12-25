# Provenance: regular inflected forms of a glossary word whose first letters change (spaan -> spanen, ось -> осей), from common school grammar; our own code (CamCraftLabs#1113).
"""`glossary.uses` looks for the first letters of a word. This module gives the forms that do not have them.

Each language has a closed list of endings, and a form is compared with whole words of the text, with accents. So `dna` is
a form of `dno` and `dnes` is not. A word in capitals is a name (`OS`), not a form. Dutch and Swedish write compounds as one
word: there a form can also be the end of a word (`diepboren`, `borrcyklerna`).
A form that is not a word of the language does no harm. One that is another word loses a finding: leave it out (`OTHER`).
A verb counts for its noun only when both name a machining operation (Swedish `svarvning`, `svarva`): `réglez` ("set") is
no use of `réglage` (setup).
"""

from __future__ import annotations

import re
import unicodedata
from functools import lru_cache

WORD = re.compile(r'[^\W\d_]+')
CLAUSE = re.compile(r'[.,;:!?()\n]')
# (language, form) that is another word: "around", English "code" of "G-code", "most"
OTHER = {('cs', 'kolem'), ('it', 'code'), ('tr', 'çoğu'), ('tr', 'çoğunu')}
CONSONANT = 'bcdfghjklmnpqrstvwxz'


def _norm(s: str) -> str:
    """Composed and casefolded; `ё` is also written `е`, and Turkish `İ` leaves a dot behind."""
    return unicodedata.normalize('NFC', s.casefold().replace('i\u0307', 'i')).replace('ё', 'е')


def _add(base: str, endings: str) -> set[str]:
    """`_` is the empty ending."""
    return {base + e.strip('_') for e in endings.split()}


# --- Dutch -----------------------------------------------------------------------------------------------------------
# not `sneden` (the noun) and `slepen` (to drag)
NL_STRONG = {'trekken': 'trok trokken getrokken', 'steken': 'stak staken gestoken', 'snijden': 'gesneden',
             'slijpen': 'geslepen'}
NL_PARTICLES = ('terug', 'door', 'uit', 'aan', 'in', 'af', 'op')
NL_MACHINING = ('voor', 'na')  # of voorbewerken (to rough) and nabewerken (to finish)
# The verb stem before one of these names the action (freesbewerking); before another word it can be the tool (freeshouder)
NL_HEADS = ('afstand baan banen bewerking bewerkingen beweging bewegingen diepte gang gangen hoogte methode niveau niveaus '
            'punt punten radius snelheid tijd vlak voeding')


def _nl_stem(verb: str) -> str:
    """boren -> boor, frezen -> frees, trekken -> trek."""
    b = verb[:-2]
    if len(b) > 2 and b[-1] == b[-2]:
        return b[:-1]
    if re.search('(^|[%s])[aeou][%s]$' % (CONSONANT, CONSONANT), b) and not re.search('[aeiou].*e[lmnr]$', b):
        b = b[:-1] + b[-2] + b[-1]
    return b[:-1] + {'z': 's', 'v': 'f'}.get(b[-1], b[-1])


def _nl_verb(verb: str) -> set[str]:
    stem = _nl_stem(verb)
    if verb.startswith(('ver', 'be')):  # no ge-: verspaand, bewerkt
        return {stem + 't', stem + 'd'}
    return {stem + 't', 'ge' + stem + 't', 'ge' + stem + 'd'} | set(NL_STRONG.get(verb, '').split())


def _nl(w: str) -> set[str]:
    if m := re.fullmatch('(.*)(aa|ee|oo|uu)([%s])' % CONSONANT, w):  # spaan -> spanen, frees -> frezen
        return {m[1] + m[2][0] + c + 'en' for c in {m[3], {'s': 'z', 'f': 'v'}.get(m[3], m[3])}}
    if m := re.fullmatch('(.*(?:ui|ij|ei|oe|ie|eu|ou|[lnr]))([sf])', w):  # buis -> buizen
        return {m[1] + {'s': 'z', 'f': 'v'}[m[2]] + 'en'}
    return set()


def _nl_action(w: str) -> set[str]:
    if not w.endswith('en') or len(w) < 6:
        return set()
    split = _split(w, 'nl')
    return (_nl_verb(w) | _add(_nl_stem(w), NL_HEADS)
            | ({split[0] + f for f in _nl_verb(split[1])} if split else set()))


# --- German ----------------------------------------------------------------------------------------------------------
DE_STRONG = {'stechen': 'sticht stach stachen gestochen', 'schneiden': 'geschnitten'}  # not the noun `Schnitt`
DE_PARTICLES = ('ein', 'ab', 'an', 'auf', 'aus')


def _de_verb(verb: str) -> set[str]:
    return _add(verb[:-2], 'e t et en te ten') | set(DE_STRONG.get(verb, '').split())


def _de_action(w: str) -> set[str]:
    out = set(DE_STRONG.get(w, '').split())
    if split := _split(w, 'de'):
        out |= {split[0] + 'zu' + split[1]} | {split[0] + f for f in DE_STRONG.get(split[1], '').split()}
    return out


# --- Swedish ---------------------------------------------------------------------------------------------------------
def _sv(w: str) -> set[str]:
    if m := re.fullmatch(r'(.*[^aeiouyåäö])e[lr]', w):  # cykel -> cykler, axel -> axlar, nummer -> numret
        base = re.sub(r'(m|n)\1$', r'\1', m[1]) + w[-1]
        return _add(base, 'ar er arna erna ars ers arnas ernas et ets en ens')
    if w.endswith('a'):  # bana -> banor
        return _add(w[:-1], 'or ors orna ornas')
    if w.endswith('e') and not w.endswith('ämne'):  # båge -> bågar
        return _add(w[:-1], 'ar ars arna arnas')
    return set()


def _sv_action(w: str) -> set[str]:
    """färdigbearbetning -> färdigbearbeta. Not `fräsar`, `borrar`, `svarvar`: these are also the tools and machines."""
    m = re.fullmatch('(.*(bearbet|skär|svarv|borr|fräs))ning', w)
    if not m:
        return set()
    base, verb = m[1], m[2]
    if verb == 'skär':
        return _add(base[:-2], 'ära ärs äras urit uren uret urna') | ({base} if base != verb else set())
    return _add(base, 'a ade at ats as ad ande') | ({base + 'ar'} if verb == 'bearbet' else set())


# --- Romance and Turkish ---------------------------------------------------------------------------------------------
def _it(w: str) -> set[str]:
    if m := re.fullmatch('(.*)(co|go|ca|ga)', w):
        return {w[:-1] + ('hi' if w[-1] == 'o' else 'he')}
    return {w[:-1] + {'o': 'i', 'e': 'i', 'a': 'e'}[w[-1]]} if w[-1] in 'oea' else set()


def _fr_action(w: str) -> set[str]:
    """The path is offset: `décalé`."""
    return _add('décal', 'er é ée és ées ent ant ez') if w == 'décalage' else set()


TR_SOFT = {'p': 'b', 'ç': 'c', 't': 'd', 'k': 'ğ'}
TR_ENDINGS = ' '.join([*'aeıiuü'] + [v + e for v in 'ıiuü' for a in 'ae' for e in (
    'n', 'n' + v, 'n' + a, 'nd' + a, 'nd' + a + 'n', 'n' + v + 'n', 'yl' + a, 'm', 'm' + v + 'z')])


def _tr(w: str) -> set[str]:
    return _add(w[:-1] + TR_SOFT[w[-1]], TR_ENDINGS) if w[-1] in TR_SOFT else set()  # cep -> cebi


# --- Slavic ----------------------------------------------------------------------------------------------------------
# last letter of the word -> endings of its declension
ENDINGS = {
    'ru': {'а': 'ы и е у ой ою _ ам ами ах', 'я': 'и е ю ей ею ь ям ями ях', 'о': 'а у ом е ам ами ах',
           'ь': 'и ью ей ям ями ях', '': 'а у ом ем е и ы ов ев ей ам ами ах'},
    'uk': {'а': 'и і у ою _ ам ами ах', 'я': 'і ю ею ь ям ями ях', 'о': 'а у ом ам ами ах',
           'ь': 'і ю ей ям ями ях', '': 'а у ом ем ові еві і и ів ам ами ах'},
    'pl': {'a': 'y i ę ą o ie _ om ami ach', 'o': 'a u em ie om ami ach',
           '': 'a u owi em iem ie i y e ów om ami ach'},
    # not `dny`, `dnech`, `dnům`: these are days
    'cs': {'a': 'y i ě e u ou o _ ám ami ách', 'o': 'a u em ě', '': 'a u ovi em e ě i y ů ům ech ích'},
}
# consonant before the ending -> what it becomes, with the ending
SOFT = {'ru': {}, 'uk': {'к': 'ці', 'г': 'зі', 'х': 'сі'},
        'pl': {'k': 'ce', 'g': 'dze', 't': 'cie', 'd': 'dzie', 'r': 'rze', 'ł': 'le', 'ch': 'sze'},
        'cs': {'k': 'ce', 'h': 'ze', 'g': 'ze', 'ch': 'še', 'r': 'ře'}}
FLEETING = {'ru': 'ое', 'uk': 'ое', 'pl': 'e', 'cs': 'e'}  # rowek -> rowki
LONGER = {'uk': {'і': 'ое'}, 'pl': {'ó': 'o'}, 'cs': {'ů': 'o'}, 'ru': {}}  # отвір -> отвору
IRREGULAR = {('uk', 'вісь'): 'осі осей осям осями осях віссю', ('pl', 'dane'): 'danych danym danymi'}


def _slavic(w: str, lang: str) -> set[str]:
    if (lang, w) in IRREGULAR:
        return set(IRREGULAR[lang, w].split())
    ends, last = ENDINGS[lang], w[-1]
    if last in ends:
        base = w[:-1]
        out = _add(base, ends[last])
        if last in 'aа':
            out |= {base.removesuffix(c) + s for c, s in SOFT[lang].items() if base.endswith(c)}
            if lang in ('ru', 'uk') and re.search('[^аеиіоуыюя]к$', base):
                out.add(base[:-1] + 'ок')  # фаска -> фасок
        return out
    out = set()
    if len(w) > 3 and w[-2] in FLEETING[lang]:
        out |= _add(w[:-2] + last, ends[''])
    for long, short in LONGER[lang].items():
        if w[-2] == long:
            for s in short:
                out |= _add(w[:-2] + s + last, ends[''])
    return out


def _pl_action(w: str) -> set[str]:
    if w == 'frezowanie':
        return _add('frez', 'uje ują ując ować ował owała owało')
    if w in ('zagłębianie', 'skrawanie', 'wytaczanie', 'wygładzanie'):
        return _add(w[:-3], '_ ć ją jąc ł ła ło ły')
    return set()


def _cs_action(w: str) -> set[str]:
    return _add(w[:-5], 'uje ují ovat oval ovala ovalo ovaly') if w in ('frézování', 'hrubování', 'zanořování') else set()


# The forms of a noun, and of the verb of an operation
FORMS = {'nl': _nl, 'sv': _sv, 'it': _it, 'tr': _tr,
         **{lang: (lambda w, lang=lang: _slavic(w, lang)) for lang in ENDINGS}}
ACTIONS = {'nl': _nl_action, 'de': _de_action, 'sv': _sv_action, 'fr': _fr_action, 'pl': _pl_action, 'cs': _cs_action}
COMPOUNDS = {'nl', 'sv'}
# verspanen ("to machine") is no compound of spanen, and aanboren is a verb of its own
NOT_COMPOUND = {'be', 'ge', 'her', 'ont', 'ver', *NL_PARTICLES}
SEPARABLE = {'nl': (NL_PARTICLES + NL_MACHINING, _nl_verb), 'de': (DE_PARTICLES, _de_verb)}
AND = {'nl': 'en|of', 'de': 'und|oder|bzw', 'sv': 'och|eller'}
# After one of these words the particle before it cannot be a preposition: `steekt daarin in zonder schroeflijn`
AFTER = {'nl': 'en|of|als|langs|met|naar|tot|via|zonder', 'de': 'und|oder|bzw|bis|mit|ohne|von'}
NO_PREPOSITION = ('terug', 'af')  # `trekt terug tot`: these are particles in each place


def _split(w: str, lang: str) -> tuple[str, str] | None:
    """insteken -> (in, steken)."""
    p = next((p for p in SEPARABLE[lang][0] if w.startswith(p)), None)
    return (p, w[len(p):]) if p and w.endswith('en') and len(w) - len(p) > 5 else None


@lru_cache(maxsize=None)
def forms(word: str, lang: str) -> tuple[frozenset[str], frozenset[str]]:
    """(all inflected forms of one word, those that can end a compound). Forms that only add letters need no place here."""
    w = _norm(word)
    if len(w) < 3:
        return frozenset(), frozenset()
    nouns = FORMS[lang](w) if lang in FORMS else set()
    every = nouns | (ACTIONS[lang](w) if lang in ACTIONS else set())
    ends = {f for f in nouns if len(f) > 4 and f != 'steken'} if lang in COMPOUNDS else set()  # aanhalingsteken
    return frozenset(f for f in every if f != w and (lang, f) not in OTHER), frozenset(ends)


def _separated(text: str, w: str, lang: str) -> bool:
    """`in te steken`; `steekt recht naar beneden in.`: the particle ends the clause, else it is a preposition."""
    if lang not in SEPARABLE or not (split := _split(w, lang)):
        return False
    particle, verb = split
    if lang == 'nl' and re.search(r'\b%s te %s\b' % (particle, verb), text):
        return True
    finite = '|'.join(sorted(SEPARABLE[lang][1](verb) | {verb}))
    after = '' if particle in NO_PREPOSITION else r'(?:\s+(?:%s)\b.*)?\s*$' % AFTER[lang]
    end = r'\b(?:%s)\b.*\b%s\b%s' % (finite, particle, after)
    return any(re.search(end, clause) for clause in CLAUSE.split(text))


def _shared_ending(text: str, w: str, lang: str) -> bool:
    """`An- und Abfahrweg` is `Anfahrweg und Abfahrweg`."""
    if lang not in AND:
        return False
    for first, second in re.findall(r'\b([^\W\d_]{2,})-\s+(?:%s)\.?\s+([^\W\d_]+)' % AND[lang], text):
        rest = w[len(first):]
        if w.startswith(first) and len(rest) > 2 and re.search(re.escape(rest) + r'\w{0,3}$', second):
            return True
    return False


def inflected(text: str, word: str, lang: str) -> bool:
    """The text has a form of the word (one word, no spaces) that does not start as the word does."""
    if lang not in FORMS and lang not in ACTIONS:
        return False
    found, ends = forms(word, lang)
    for t in WORD.findall(unicodedata.normalize('NFC', text)):
        if len(t) > 1 and t.isupper():
            continue
        t = _norm(t)
        if t in found or any(t.endswith(f) and len(t) > len(f) + 2 and t[:-len(f)] not in NOT_COMPOUND for f in ends):
            return True
    low, w = _norm(text), _norm(word)
    return _separated(low, w, lang) or _shared_ending(low, w, lang)
