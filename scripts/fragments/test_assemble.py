"""Provenance: our own fragment regression cases for CamCraftLabs#695."""
import importlib.util
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("assemble", Path(__file__).with_name("assemble.py"))
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class AssemblyTests(unittest.TestCase):
    def test_order_and_history(self):
        base = "# Changelog\n\n## [Unreleased]\n\n- Existing\n\n## [1.0]\n\n- Released\n"
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "20-second.md").write_text("- Second\n")
            (root / "10-first.md").write_text("- First\n")
            result = MODULE.assemble(base, root)
            self.assertIn("- First\n- Second\n\n- Existing", result)
            self.assertEqual(base.split("## [1.0]")[1], result.split("## [1.0]")[1])

    def test_empty_and_invalid(self):
        base = "## [Unreleased]\n"
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.assertEqual(MODULE.assemble(base, root), base)
            with self.assertRaises(ValueError):
                MODULE.assemble("## [1.0]\n", root)
            fragment = root / "1-example.md"
            for text in ("", "## [1.0]", "- Entry\n## [1.0]"):
                fragment.write_text(text)
                with self.assertRaises(ValueError):
                    MODULE.assemble(base, root)


if __name__ == "__main__":
    unittest.main()
