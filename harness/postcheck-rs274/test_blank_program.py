"""Blank source refusal using our own synthetic evidence (CamCraftLabs#663)."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).with_name('compare.py')


class BlankProgramTests(unittest.TestCase):
    def test_blank_source_preserves_reports_and_inputs(self):
        for source in (b'', b' ', b'\t\r\n\n'):
            for existing in (False, True):
                with self.subTest(source=source, existing=existing):
                    with tempfile.TemporaryDirectory() as directory:
                        root = Path(directory)
                        canon, pc = root / 'canon', root / 'pc'
                        canon.mkdir()
                        pc.mkdir()
                        listing = root / 'programs.txt'
                        listing.write_text('first.nc\nblank.nc\n', encoding='utf-8')
                        for name, data in [('first.nc', b'G0 X1\n'), ('blank.nc', source)]:
                            (root / name).write_bytes(data)
                            (canon / (name + '.canon')).write_bytes(b'executing\n')
                            (pc / (name + '.json')).write_text(
                                '{"findings": []}', encoding='utf-8')
                        output = pc / 'compare.json'
                        previous = b'previous report\n'
                        if existing:
                            output.write_bytes(previous)
                        inputs = {p: p.read_bytes() for p in root.rglob('*') if p.is_file()}
                        run = subprocess.run(
                            [sys.executable, '-I', str(SCRIPT), str(root), str(listing),
                             str(canon), str(pc)], capture_output=True, text=True, check=False)
                        self.assertEqual(run.returncode, 2, run.stdout + run.stderr)
                        self.assertEqual(run.stdout, '')
                        self.assertIn(str(root / 'blank.nc'), run.stderr)
                        self.assertIn('no program text', run.stderr)
                        self.assertNotIn('Traceback', run.stderr)
                        for path, data in inputs.items():
                            self.assertEqual(path.read_bytes(), data)
                        self.assertEqual(output.exists(), existing)

    def test_nonblank_no_motion_program_remains_supported(self):
        # Refusal checks text presence, not whether a program performs motion.
        import importlib.util
        spec = importlib.util.spec_from_file_location('compare_blank', SCRIPT)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'end.nc').write_text('M2\n', encoding='utf-8')
            (root / 'end.nc.canon').write_text('executing\n', encoding='utf-8')
            (root / 'end.nc.json').write_text(json.dumps({'findings': []}), encoding='utf-8')
            result = module.compare(root, 'end.nc', root, root)
            self.assertEqual(result['postcheck_errors'], 0)
            self.assertEqual(result['rs274_errors'], 0)
