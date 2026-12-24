"""Every tracked file keeps its bytes in a clone on Windows (CamCraftLabs#1132).

Git's default for Windows (`core.autocrlf=true`) gives each text file CRLF, unless
`.gitattributes` says otherwise; 402 tests failed on that alone. These tests write the
index out as such a clone does, on any system, and compare each file with its blob.
Original tests; the rules follow Git's published gitattributes documentation.
"""

import os
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def git(*args: str, data: bytes | None = None) -> bytes:
    done = subprocess.run(["git", "-C", ROOT, *args], input=data, capture_output=True, check=True)
    return done.stdout


def names(*args: str) -> list[str]:
    return [os.fsdecode(name) for name in git(*args, "-z").split(b"\0") if name]


class LineEnds(unittest.TestCase):
    def test_a_clone_with_autocrlf_has_the_committed_bytes(self):
        files = names("ls-files", "--cached")
        self.assertGreater(len(files), 1000)
        with tempfile.TemporaryDirectory() as folder:
            git("-c", "core.autocrlf=true", "checkout-index", "--all", f"--prefix={folder}/")
            # --no-filters: the hash of the bytes as they are on the disk.
            paths = "".join(f"{folder}/{name}\n" for name in files)
            disk = git("hash-object", "--no-filters", "--stdin-paths", data=os.fsencode(paths))
        stored = {}
        for line in git("ls-files", "--stage", "-z").split(b"\0"):
            if line:
                meta, name = line.split(b"\t", 1)
                stored[os.fsdecode(name)] = meta.split()[1]
        changed = [name for name, sha in zip(files, disk.split(), strict=True) if stored[name] != sha]
        self.assertEqual(changed, [], f"{len(changed)} of {len(files)} files change in such a clone")

    def test_every_binary_file_is_named(self):
        unnamed = []
        for line in git("ls-files", "--eol", "-z").split(b"\0"):
            if not line:
                continue
            info, name = line.split(b"\t", 1)
            fields = info.split()
            if fields[0] == b"i/-text" and b"attr/-text" not in fields:
                unnamed.append(os.fsdecode(name))
        self.assertEqual(unnamed, [], "name these binary files in .gitattributes")


if __name__ == "__main__":
    unittest.main()
