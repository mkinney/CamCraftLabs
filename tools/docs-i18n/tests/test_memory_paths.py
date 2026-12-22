# Provenance: memory-directory refusal through the docs-i18n CLI; our synthetic git fixture (CamCraftLabs#768).
from pathlib import Path
import subprocess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import test_pipeline
from memory import Memory


class MemoryPaths(test_pipeline.Pipeline):
    def test_invalid_memory_directory_preserves_built_pages_and_reports(self):
        self.translate()
        self.assertEqual(self.run_tool('build')[0], 0)
        root = Path(self.tmp.name)
        report = root / 'report.json'
        report.write_bytes(b'previous report\n')
        original = {p.relative_to(root): p.read_bytes() for p in root.rglob('*') if p.is_file()}
        script = Path(test_pipeline.docs_i18n.__file__)
        for level in ('root', 'language'):
            for kind in ('file', 'dangling-link'):
                with self.subTest(level=level, kind=kind):
                    memory = root / ('invalid-' + level + '-' + kind)
                    invalid = memory if level == 'root' else memory / 'de'
                    invalid.parent.mkdir(parents=True, exist_ok=True)
                    if kind == 'file':
                        invalid.write_bytes(b'not a memory directory\n')
                    else:
                        invalid.symlink_to(root / 'missing-link-target', target_is_directory=True)
                    for command in ('status', 'plan', 'apply', 'build', 'check'):
                        with self.subTest(command=command):
                            args = [command, '--repo', self.repo, '--ref', 'HEAD', '--path', 'docs',
                                    '--lang', 'de', '--memory', str(memory)]
                            if command in ('plan', 'apply', 'check'):
                                args += ['--glossary', str(root)]
                            if command in ('plan', 'apply'):
                                args += ['--jobs', str(root / 'new-jobs')]
                            if command == 'apply':
                                args += ['--model', 'test']
                            if command in ('build', 'check'):
                                args += ['--out', str(root / 'out')]
                            if command == 'check':
                                args += ['--report', str(report)]
                            result = subprocess.run([sys.executable, '-I', str(script), *args],
                                                    capture_output=True, text=True)
                            self.assertEqual(result.returncode, 2, result.stderr)
                            self.assertIn(str(invalid), result.stderr)
                            self.assertIn('translation memory must be a directory', result.stderr)
                            self.assertNotIn('Traceback', result.stderr)
                            self.assertFalse((root / 'new-jobs').exists())
                            self.assertEqual({p: (root / p).read_bytes() for p in original}, original)
                            if kind == 'file':
                                self.assertEqual(invalid.read_bytes(), b'not a memory directory\n')
                            else:
                                self.assertTrue(invalid.is_symlink())
                                self.assertFalse((root / 'missing-link-target').exists())

    def test_missing_and_empty_directories_still_allow_first_run(self):
        root = Path(self.tmp.name) / 'fresh'
        self.assertEqual(Memory(str(root), 'de').records, {})
        self.assertFalse(root.exists())
        (root / 'de').mkdir(parents=True)
        self.assertEqual(Memory(str(root), 'de').records, {})

    def test_directory_symlinks_load_existing_translations(self):
        self.translate()
        root = Path(self.tmp.name)
        alias = root / 'memory-alias'
        alias.symlink_to(root / 'memory', target_is_directory=True)
        (root / 'memory' / 'fr').symlink_to(root / 'memory' / 'de', target_is_directory=True)
        expected = Memory(str(root / 'memory'), 'de').records
        self.assertTrue(expected)
        self.assertEqual(Memory(str(alias), 'de').records, expected)
        self.assertEqual(Memory(str(root / 'memory'), 'fr').records, expected)

    def test_trailing_separator_and_file_ancestor_do_not_hide_invalid_paths(self):
        root = Path(self.tmp.name)
        file = root / 'not-a-directory'
        file.write_bytes(b'keep\n')
        link = root / 'dangling'
        link.symlink_to(root / 'missing', target_is_directory=True)
        for path in (str(file) + '/', str(file / 'nested'), str(link) + '/'):
            with self.subTest(path=path), self.assertRaisesRegex(
                    ValueError, 'translation memory must be a directory'):
                Memory(path, 'de')
        self.assertEqual(file.read_bytes(), b'keep\n')


def load_tests(loader, _tests, _pattern):
    return unittest.TestSuite(MemoryPaths(n) for n in vars(MemoryPaths) if n.startswith('test_'))
