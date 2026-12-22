"""Program-root identity from our rs274 lane contract; no interpreter/container run."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

REPO = Path(__file__).resolve().parents[1]


class RootIdentityTests(unittest.TestCase):
    def test_newline_root_supplies_selected_program_to_container(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            lane = root / 'lane'
            lane.mkdir()
            shutil.copy(REPO / 'lane/nc-sim-rs274.sh', lane)
            (lane / 'interpreter-container.sh').write_text('''
setup_interpreter() { :; }
cleanup_interpreter() { :; }
on_host() {
  case "$1" in
    *'tar xf'*) tar -xOf - part.nc > "$TEST_SOURCE" ;;
    'docker exec -i '*) cat >/dev/null ;;
    *) : ;;
  esac
}
''')
            (lane / 'extract-interpreter.py').write_text(
                'import sys\nsys.stdin.buffer.read()\n')
            for name, content in [('parts', 'M2\n'), ('parts\n', 'G1 X999\n')]:
                (root / name).mkdir()
                (root / name / 'part.nc').write_text(content)
            listing = root / 'list.txt'
            listing.write_text('part.nc\n')
            captured = root / 'captured.nc'
            # Keep the writer open: non-interactive exec calls must not read
            # inherited stdin, even when an interactive caller leaves it open.
            read_fd, write_fd = os.pipe()
            try:
                result = subprocess.run(
                    ['sh', str(lane / 'nc-sim-rs274.sh'), str(root / 'parts\n'),
                     str(listing), str(root / 'out'), '-'],
                    env=dict(os.environ, TEST_SOURCE=str(captured)),
                    stdin=read_fd, timeout=10,
                    capture_output=True, text=True, check=False,
                )
            finally:
                os.close(read_fd)
                os.close(write_fd)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(captured.read_text(), 'G1 X999\n')


if __name__ == '__main__':
    unittest.main()
