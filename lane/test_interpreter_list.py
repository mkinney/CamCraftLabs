# LF-only selection regressions based on Python text-I/O and tarfile contracts.
import io
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest

EXTRACTOR = Path(__file__).with_name('extract-interpreter.py')


class ListBoundaryTests(unittest.TestCase):
    def test_non_lf_separators_remain_in_requested_archive_names(self):
        for kind in ('rs274', 'grbl'):
            for separator in ('\r', '\v', '\f', '\x85', '\u2028', '\u2029'):
                for ending in ('', '\n'):
                    with self.subTest(kind=kind, separator=separator, ending=ending):
                        self.check_selection(kind, separator, ending)

    def check_selection(self, kind, separator, ending):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            # A CR immediately before LF also covers literal CRLF list entries.
            names = [f'part{separator}.nc', f'last.nc{separator}']
            listing = root / 'programs.txt'
            contents = ('\n'.join(names) + ending).encode('utf-8')
            listing.write_bytes(contents)
            suffixes = ('.canon',) if kind == 'rs274' else ('.blocks', '.resp')
            members = [name + suffix for name in names for suffix in suffixes]
            if kind == 'rs274':
                members.append('rs274-version.txt')
            data = io.BytesIO()
            with tarfile.open(fileobj=data, mode='w') as archive:
                for name in members:
                    member = tarfile.TarInfo(name)
                    member.size = 2
                    archive.addfile(member, io.BytesIO(b'ok'))
            output = root / 'output'
            result = subprocess.run(
                [sys.executable, '-I', str(EXTRACTOR), kind, str(listing), str(output)],
                input=data.getvalue(), capture_output=True, check=False)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual({p.name for p in output.iterdir()}, set(members))
            for name in members:
                self.assertEqual((output / name).read_bytes(), b'ok')
            self.assertEqual(listing.read_bytes(), contents)


if __name__ == '__main__':
    unittest.main()
