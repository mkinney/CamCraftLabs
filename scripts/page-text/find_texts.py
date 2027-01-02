# Provenance: finds the English texts of a tool page; our own code (CamCraftLabs#1676).
"""The texts of a tool page: what index.html holds, what its scripts show, and the labels of the sketches.

index.html is read by the rules of page-text.js, a sketch by those of sketch-text.js: both sides must give
the same English text, as it is the key of the catalog.
"""

from __future__ import annotations

import json
import re
import xml.etree.ElementTree as ET
from html.parser import HTMLParser
from pathlib import Path

ATTRIBUTES = ('title', 'aria-label', 'alt', 'placeholder', 'label', 'data-label', 'data-drop', 'data-to-dark', 'data-to-light')
NUMBER = re.compile(r'\d(?:[\d.,/-]*\d)?')
VOID = {'meta', 'link', 'input', 'br', 'img', 'hr'}
LETTERS = re.compile(r'[a-z]{2}', re.I)


class Element:
    def __init__(self, name: str, attributes: dict[str, str]) -> None:
        self.name, self.attributes, self.nodes = name, attributes, []

    def text(self) -> str:
        return ''.join(n if isinstance(n, str) else n.text() for n in self.nodes)

    def has(self, attribute: str) -> bool:
        return attribute in self.attributes or any(n.has(attribute) for n in self.nodes if isinstance(n, Element))


class Tree(HTMLParser):
    def __init__(self, source: str) -> None:
        super().__init__(convert_charrefs=True)
        self.root = Element('', {})
        self.open = [self.root]
        self.feed(source)
        self.close()

    def handle_starttag(self, tag, attrs):
        if tag == 'option' and self.open[-1].name == 'option':  # its end tag can be left out
            self.open.pop()
        element = Element(tag, {k: v or '' for k, v in attrs})
        self.open[-1].nodes.append(element)
        if tag not in VOID:
            self.open.append(element)

    def handle_endtag(self, tag):
        if tag == 'datalist' and self.open[-1].name == 'option':
            self.open.pop()
        if self.open[-1].name != tag:
            raise ValueError('</%s> closes <%s>' % (tag, self.open[-1].name))
        self.open.pop()

    def handle_data(self, data):
        self.open[-1].nodes.append(data)


def sentence(element: Element) -> str:
    """The text of an element with words of its own, its elements as <1>...</1> or <1/>."""
    def bare(node):
        return not (node if isinstance(node, str) else node.text()).strip()

    nodes = list(element.nodes)
    while bare(nodes[0]):
        nodes.pop(0)
    while bare(nodes[-1]):
        nodes.pop()
    count = 0

    def write(nodes):
        nonlocal count
        out = ''
        for node in nodes:
            if isinstance(node, str):
                out += node
                continue
            count += 1
            k = count
            fixed = node.name == 'code' or node.attributes.get('translate') == 'no' or bare(node)
            out += '<%d/>' % k if fixed else '<%d>%s</%d>' % (k, write(node.nodes), k)
        return out

    return re.sub(r'\s+', ' ', write(nodes)).strip()


def numbered(text: str) -> str:
    count = 0

    def name(_):
        nonlocal count
        count += 1
        return '{%d}' % count

    return NUMBER.sub(name, text)


def html_texts(source: str) -> list[str]:
    """The texts of a page, in its order."""
    root, out = Tree(source).root, []

    def walk(e):
        if e.name in ('script', 'style') or e.attributes.get('translate') == 'no' or e.attributes.get('data-code') == 'all':
            return
        if e.name == 'title':
            out.append(e.text())
            return
        out.extend(e.attributes[a] for a in ATTRIBUTES if LETTERS.search(e.attributes.get(a, '')))
        if 'data-code' in e.attributes:
            return
        if 'data-t' in e.attributes:
            out.append(numbered(e.text()))
        elif any(isinstance(n, str) and n.strip() for n in e.nodes) and not any(
                n.has('data-t') for n in e.nodes if isinstance(n, Element)):
            out.extend(x for x in [sentence(e)] if LETTERS.search(x))
        else:
            for n in e.nodes:
                if isinstance(n, Element):
                    walk(n)

    walk(root)
    return list(dict.fromkeys(out))


STRING = r'''("(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')'''
# A call of its own: not a method (a.t), but after a spread (...rich).
HEAD = r"(?<![\w$])(?<!(?<!\.\.)\.)"
CALL = re.compile(HEAD + r'(?:t|mark|english|rich|later|Told|LinkError)\(\s*' + STRING)
COUNT = re.compile(HEAD + r'tn\(\s*[\w.]+,\s*' + STRING + r',\s*' + STRING)
# A text that goes around the catalog, and a text that is put together from pieces.
DIRECT = re.compile(r'(?:\b(?:textContent|innerText|placeholder|title)\s*=|setAttribute\("(?:aria-label|title|placeholder)",)\s*["\'`](?=[^"\'`]*[A-Za-z]{2})')
BUILT = re.compile(HEAD + r'(?:(?:t|mark|rich|later|Told|LinkError)\(\s*`|tn\(\s*[\w.]+,\s*`)')


def unquote(literal: str) -> str:
    body = literal[1:-1]
    return json.loads('"%s"' % (body if literal[0] == '"' else body.replace("\\'", "'").replace('"', '\\"')))


def script_texts(source: str) -> tuple[list[str], dict[str, str], list[str]]:
    """(the texts, {text for many: text for one}, the lines that go around the catalog)."""
    source = re.sub(r'^\s*//.*$', '', source, flags=re.M)
    counts = {unquote(m[2]): unquote(m[1]) for m in COUNT.finditer(source)}
    wrong = [line.strip() for line in source.splitlines() if DIRECT.search(re.sub(r'\$\{[^{}]*\}', '', line)) or BUILT.search(line)]
    return [unquote(m[1]) for m in CALL.finditer(source)], counts, wrong


def sketch_phrases(source: str) -> list[str]:
    """The labels of a sketch. Lines under each other at one place are one phrase (sketch-text.js).

    The page gives a sketch its title in the chosen language; any other words would stay English."""
    if other := [e.tag.split('}')[-1] for e in ET.fromstring(source).iter()
                 if (e.text or '').strip() and not e.tag.endswith(('}title', '}text', '}tspan'))]:
        raise ValueError('a sketch has words in <%s>, which no catalog translates: use <text>' % other[0])
    lines = [(float(e.get('x')), float(e.get('y')), ''.join(e.itertext()))
             for e in ET.fromstring(source).iter() if e.tag.endswith('}text')]
    groups, before = [], None
    for x, y, text in lines:
        if before and before[0] == x and 0 < y - before[1] <= 20:
            groups[-1].append(text)
        else:
            groups.append([text])
        before = (x, y)
    return [p for p in map(' '.join, groups) if LETTERS.search(p)]


def read(path: Path) -> str:
    return path.read_text(encoding='utf-8')
