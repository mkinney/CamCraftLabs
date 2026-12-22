# Postcheck list contract tests based on the repository's harness CLI.
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

REPO = Path(__file__).resolve().parents[1]


class PostcheckListTests(unittest.TestCase):
    def test_all_consumers_receive_only_programs(self):
        with tempfile.TemporaryDirectory() as folder:
            # The harness resolves physical paths (macOS temp folders are symlinked).
            repo = Path(folder).resolve()
            harness = repo / 'harness/postcheck-rs274'
            harness.mkdir(parents=True)
            shutil.copy(REPO / 'harness/postcheck-rs274/run.sh', harness)
            (repo / 'lane').mkdir()
            (repo / 'lane/nc-sim-rs274.sh').write_text(
                '#!/bin/sh\nset -eu\nmkdir -p "$3/canon"\ncp "$2" "$3/lane-list.txt"\n')
            # Stub only the external build/checker and comparison; run the real harness.
            binaries = repo / 'bin'
            binaries.mkdir()
            scripts = {
                'cargo': '#!/bin/sh\nexit 0\n',
                'python3': (
                    '#!/bin/sh\nif [ "$2" = "-c" ]; then\n'
                    '  exec "$TEST_PYTHON" "$@"\nfi\n'
                    'cp "$4" "$5/../compare-list.txt"\n'
                ),
            }
            for name, content in scripts.items():
                path = binaries / name
                path.write_text(content)
                path.chmod(0o755)
            example = repo / 'target/release/examples/postcheck'
            example.parent.mkdir(parents=True)
            example.write_text('#!/bin/sh\nprintf "%s\\n" "$4" >> "$CALLS"\n')
            example.chmod(0o755)
            programs = repo / 'parts'
            programs.mkdir()
            (programs / 'a.nc').write_text('G1 X1\n')
            (programs / 'sub').mkdir()
            (programs / 'sub/b.nc').write_text('G1 X2\n')
            source_list = repo / 'input.txt'
            source_list.write_text('# see x/y\n\na.nc\n# another\n\nsub/b.nc')
            out = repo / 'out'
            calls = repo / 'calls.txt'
            env = dict(os.environ, PATH=f'{binaries}:{os.environ["PATH"]}',
                       CALLS=str(calls), TEST_PYTHON=sys.executable)
            subprocess.run(['/bin/sh', str(harness / 'run.sh'), str(programs),
                            str(source_list), str(out), 'linuxcnc'],
                           env=env, check=True, capture_output=True, text=True)
            expected = 'a.nc\nsub/b.nc\n'
            self.assertEqual((out / 'lane-list.txt').read_text(), expected)
            self.assertEqual((out / 'compare-list.txt').read_text(), expected)
            self.assertEqual(calls.read_text().splitlines(),
                             [str(programs / 'a.nc'), str(programs / 'sub/b.nc')])
            self.assertTrue((out / 'postcheck/a.nc.json').exists())
            self.assertTrue((out / 'postcheck/sub/b.nc.json').exists())


if __name__ == '__main__':
    unittest.main()
