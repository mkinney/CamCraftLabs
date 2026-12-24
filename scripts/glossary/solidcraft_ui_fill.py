# Provenance: writes data/glossary/<lang>-solidcraft.tsv from SolidCraft's assets/locales catalogs: the messages whose English string is exactly a glossary term, in the glossary sense; our own code (CamCraftLabs#593).
# Usage: python3 -I solidcraft_ui_fill.py <solidcraft checkout> <commit> data/glossary
# Reads the catalogs with git only. Prints, per language, the rows written and the messages still in English.
import json, os, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import word_case  # noqa: E402

SC, REF, GDIR = sys.argv[1:4]
CONF, NOTE = 'app UI string', 'CAD sense; not shop-reviewed'
# catalog file -> glossary language (31 catalogs; ja, ar, de and ko have their reviewed catalog files only)
CATALOGS = {c: c for c in 'bg bs ca cs da es eu fi fr gl he hr hu id it ka lo lv ms nl ro ru sr sv tr uk vi'.split()}
CATALOGS.update({'nb': 'no', 'pt-BR': 'pt', 'zh': 'zh-CN'})
REVIEWED = {'zh-CN'}  # has a sense-reviewed catalog file already: keep its rows, add only the terms it lacks
# messages in another sense than the glossary meaning (read where SolidCraft uses the key): left out
DROP_PREFIX = ('render.', 'camera.', 'ui.3d_mouse_', 'ui.view_angles_', 'ui.weld.')
KEEP = {'render.pick_face', 'render.pick_body', 'render.pick_component'}  # picking a design entity: the CAD sense
DROP_TERM = {
    'finish': 'surface finish fields and a Finish button, not the finishing pass', 'link': 'UI link',
    'tab': 'sheet-metal tab, not a holding tab', 'tabs': 'UI page tabs', 'insert': 'insert a component, not a cutting insert',
    'clearance': 'gap between parts, not the rapid clearance height', 'rest': 'a plastic-part rest pad, not rest machining',
    'roll': 'view roll, not rolling the tool', 'square': 'a square shape, not "at 90 degrees"', 'home': 'home view or tab',
    'path': 'sweep or pattern path, not a toolpath', 'flush': 'flush constraint, not EDM flushing',
    'boundary': 'boundary surface, not a toolpath limit', 'contour': 'contour flange', 'scale': 'scale transform',
    'parallel': 'parallel constraint, not a raster toolpath', 'projection': 'camera projection', 'trace': 'trace an image',
    'chord': 'airfoil chord', 'overlap': 'sheet-metal corner overlap', 'start point': 'start of a path pattern',
    'corner radius': 'corner radius of a frame or cell', 'operator': 'a logical operator', 'zigzag': 'a break-line look',
    'morph': 'surface morph', 'extents': 'how far a hole goes', 'linear': 'falloff or linear dimension, not a G1 move',
    'ISO': 'isometric view', 'exit': 'leave a ribbon panel', 'job': 'render job',
}
DROP_KEY = {
    'cmd.view_fit': 'fit to view', 'navbar.fit': 'fit to view', 'ui.fit': 'fit to view', 'sheet_views.fit': 'fit to view',
    'forms.prototype.fit': 'fit button', 'prefs.sketch.drawing': 'sketching preferences',
    'cmd.drawing.dimension.chain': 'chain dimensioning', 'ui.plate_round': 'round plate shape',
    'render.quality_draft': 'render quality', 'forms.prototype.operation': 'forms operation', 'ui.operation': 'boolean operation',
    'cmd.diagnostics_profile': 'performance profile', 'prefs.structure.profile': 'settings profile',
    'ui.cell_grid.cut': 'cell grid', 'ui.cut': 'clipboard cut', 'prefs.axis': '3D mouse axis', 'ui.comb_teeth': 'curvature comb',
    'import_options.kicad_solid': 'board import option', 'navbar.home': 'home view', 'navbar.projection': 'camera projection',
    'navbar.projection_heading': 'camera projection', 'ui.tab_view': 'the View ribbon tab', 'VIEW': 'the View ribbon tab',
    'forms.prototype.view': 'forms view mode', 'appearance.roughness': 'render material roughness, not Ra',
    'report.type_feature': 'a feature request', 'solid': 'solid (filled) style', 'ui.solid': 'solid (filled) style',
}


def git(*a):
    return subprocess.run(['git', '-C', SC, *a], capture_output=True, check=True).stdout.decode('utf-8')


def tsv(path):
    lines = [l.rstrip('\n') for l in open(path, encoding='utf-8') if l.strip() and not l.startswith('#')]
    head = lines[0].split('\t')
    return [dict(zip(head, l.split('\t'))) for l in lines[1:]]


def clean(s):
    return ' '.join(str(s).replace('\t', ' ').split())


def sense_keys(term, keys):
    if term in DROP_TERM:
        return []
    return [k for k in keys if k not in DROP_KEY and (k in KEEP or not k.startswith(DROP_PREFIX))]


terms = [t for name in ('terms.tsv', 'terms-more.tsv') for t in tsv(os.path.join(GDIR, name))]
sha = git('rev-parse', '--short=10', REF).strip()
en = json.loads(git('show', REF + ':assets/locales/en.json'))
by_en = {}
for k, v in en.items():
    by_en.setdefault(clean(v).lower(), []).append(k)
COLS = 'rank term meaning language native_term source confidence note'.split()
for cat, lg in sorted(CATALOGS.items(), key=lambda x: x[1]):
    loc = json.loads(git('show', '%s:assets/locales/%s.json' % (REF, cat)))
    rows, english, books = [], [], {}
    for name in (lg + '-books.tsv', lg + '-books-2.tsv'):
        if os.path.exists(os.path.join(GDIR, name)):
            for b in tsv(os.path.join(GDIR, name)):
                seen = books.setdefault(b['term'], [])
                if b['native_term'] not in seen:
                    seen.append(b['native_term'])
    for t in terms:
        keys = sense_keys(t['term'], by_en.get(t['term'].lower(), []))
        groups = {}  # casefolded translation -> keys
        for k in keys:
            tr = clean(loc.get(k, ''))
            if not tr:
                continue
            if tr.lower() == clean(en[k]).lower():
                english.append(t['term'] + ' ' + k)
                continue
            groups.setdefault(tr.casefold(), []).append((k, tr))
        if not groups:
            continue
        ranked = sorted(groups.values(), key=lambda g: -len(g))
        best = ranked[0]
        shown = [x for x in best if not x[1].isupper()] or best  # prefer the form that is not all capitals
        key, native = shown[0]
        others = [g[0][1] for g in ranked[1:]]
        note = NOTE + ('; catalog varies; also: ' + '; '.join(others) if others else '')
        bk = books.get(t['term'])
        if bk:  # book rows come first; say whether this UI string agrees with them
            same = native.casefold() in {b.casefold() for b in bk}
            note += '; same as book' if same else '; differs from book: ' + '; '.join(bk)
        rows.append({'rank': t['rank'], 'term': t['term'], 'meaning': t['meaning'], 'language': lg,
                     'native_term': word_case.expected(native, lg, t['term']),  # a label starts with a capital
                     'source': 'SolidCraft assets/locales/%s.json@%s %s' % (cat, sha, key), 'confidence': CONF,
                     'note': note})
    out = os.path.join(GDIR, lg + '-solidcraft.tsv')
    line = ('shop-term glossary (CamCraftLabs#593), %s terms from the SolidCraft UI catalog assets/locales/%s.json at '
            'SolidCraft commit %s (SolidCraft, MIT OR Apache-2.0, https://github.com/bherbruck/solidcraft): messages '
            'whose English string is exactly the term, read for the sense; native term and message id only; app UI '
            'strings in the CAD sense, not shop-reviewed.' % (lg, cat, sha))
    head = ['# provenance: ' + line]
    if lg in REVIEWED:
        head = [l for l in open(out, encoding='utf-8').read().splitlines() if l.startswith('#')][:1] + ['# added: ' + line]
        old = [r for r in tsv(out) if r['confidence'] != CONF]
        have = {r['term'] for r in old}
        rows = old + [r for r in rows if r['term'] not in have]
    rows.sort(key=lambda r: int(r['rank']))
    with open(out, 'w', encoding='utf-8') as fh:
        fh.write('\n'.join(head + ['\t'.join(COLS)] + ['\t'.join(r[c] for c in COLS) for r in rows]) + '\n')
    print('%s\t%d rows\t%d messages still in English' % (lg, len(rows), len(english)))
