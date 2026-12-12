"""Tests of the workflow pin check (CamCraftLabs#377). Our own code.

Run: python3 -I -m unittest discover -s scripts/workflows -p 'test_*.py'
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import pinned  # noqa: E402

SHA = "3d3c42e5aac5ba805825da76410c181273ba90b1"
HEAD = "name: t\non: push\npermissions:\n  contents: read\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n"


def wf(*steps: str, head: str = HEAD) -> str:
    return head + "".join(f"      {s}\n" for s in steps)


class Problems(unittest.TestCase):
    def test_a_pinned_action_with_its_version_passes(self):
        self.assertEqual(pinned.problems(wf(f"- uses: actions/checkout@{SHA} # v7.0.1")), [])

    def test_a_pinned_action_in_a_subfolder_passes(self):
        self.assertEqual(pinned.problems(wf(f"- uses: github/codeql-action/init@{SHA} # v4.1.0")), [])

    def test_a_moving_tag_is_found(self):
        found = pinned.problems(wf("- uses: actions/checkout@v4"))
        self.assertEqual(found, [(9, "actions/checkout@v4: not pinned to a full commit SHA")])

    def test_a_branch_is_found(self):
        found = pinned.problems(wf("- uses: dtolnay/rust-toolchain@stable"))
        self.assertEqual(len(found), 1)
        self.assertIn("not pinned", found[0][1])

    def test_a_short_sha_is_found(self):
        found = pinned.problems(wf(f"- uses: actions/checkout@{SHA[:12]} # v7.0.1"))
        self.assertIn("not pinned", found[0][1])

    def test_an_upper_case_sha_is_found(self):
        found = pinned.problems(wf(f"- uses: actions/checkout@{SHA.upper()} # v7.0.1"))
        self.assertIn("not pinned", found[0][1])

    def test_no_ref_at_all_is_found(self):
        found = pinned.problems(wf("- uses: actions/checkout"))
        self.assertIn("not pinned", found[0][1])

    def test_a_sha_without_a_version_comment_is_found(self):
        found = pinned.problems(wf(f"- uses: actions/checkout@{SHA}"))
        self.assertEqual(len(found), 1)
        self.assertIn("no version comment", found[0][1])

    def test_an_empty_comment_is_no_version(self):
        found = pinned.problems(wf(f"- uses: actions/checkout@{SHA} #"))
        self.assertIn("no version comment", found[0][1])

    def test_a_quoted_reference_is_read(self):
        self.assertEqual(pinned.problems(wf(f"- uses: \"actions/checkout@{SHA}\" # v7.0.1")), [])
        found = pinned.problems(wf("- uses: 'actions/checkout@v4'"))
        self.assertIn("not pinned", found[0][1])

    def test_uses_as_a_second_key_of_a_step_is_read(self):
        found = pinned.problems(wf("- name: x", "  uses: actions/upload-artifact@v4"))
        self.assertEqual(found[0][0], 10)

    def test_every_other_yaml_form_of_the_key_is_found(self):
        ref = "actions/checkout@v4"
        forms = {
            "double quoted": [f'- "uses": {ref}'],
            "single quoted": [f"- 'uses': {ref}"],
            "quoted, no space": [f'- {{"uses":"{ref}"}}'],
            "quoted second key": ["- name: x", f'  "uses": {ref}'],
            "space before the colon": [f"- uses : {ref}"],
            "flow mapping": [f"- {{uses: {ref}}}"],
            "flow mapping, second key": [f"- {{name: x, uses: {ref}}}"],
            "flow mapping over lines": ["- {name: x,", f"   uses: {ref}}}"],
            "explicit key": ["- ? uses", f"  : {ref}"],
            "explicit key over lines": ["- ?", "    uses", f"  : {ref}"],
            "tag": [f"- !!str uses: {ref}"],
            "anchor": [f"- &k uses: {ref}"],
            "alias": [f"- *k : {ref}"],
            "escape": [f'- "\\x75ses": {ref}'],
            "unicode escape": [f'- "\\u0075ses": {ref}'],
            "quoted key over lines": ['- {"us\\', f'   es": {ref}}}'],
            "nested list item": [f"- - uses: {ref}"],
            "value on the next line": ["- uses:", f"    {ref}"],
            "folded value": ["- uses: >-", f"    {ref}"],
        }
        for name, steps in forms.items():
            with self.subTest(name):
                self.assertEqual(len(pinned.problems(wf(*steps))), 1)

    def test_a_reusable_workflow_of_a_job_is_read(self):
        head = HEAD.replace("    runs-on: ubuntu-latest\n    steps:\n", "")
        for line in ("    uses: o/r/.github/workflows/x.yml@main\n",
                     '    "uses": o/r/.github/workflows/x.yml@main\n'):
            with self.subTest(line):
                self.assertEqual([n for n, _ in pinned.problems(head + line)], [7])

    def test_other_text_with_the_word_uses_is_no_finding(self):
        steps = ("- name: what the job uses", '  "shell": bash', "  run: |",
                 '    echo "the job uses: nothing"', "    test -n \"$x\" && echo '{\"a\": 1}'")
        self.assertEqual(pinned.problems(wf(*steps)), [])

    def test_a_commented_out_uses_is_ignored(self):
        self.assertEqual(pinned.problems(wf("# - uses: actions/checkout@v4")), [])

    def test_a_local_action_needs_no_pin(self):
        self.assertEqual(pinned.problems(wf("- uses: ./.github/actions/setup")), [])

    def test_a_docker_image_needs_a_digest(self):
        digest = "a" * 64
        self.assertEqual(pinned.problems(wf(f"- uses: docker://alpine@sha256:{digest}")), [])
        found = pinned.problems(wf("- uses: docker://alpine:3.20"))
        self.assertIn("digest", found[0][1])

    def test_a_workflow_without_top_level_permissions_is_found(self):
        head = HEAD.replace("permissions:\n  contents: read\n", "")
        found = pinned.problems(wf(f"- uses: actions/checkout@{SHA} # v7.0.1", head=head))
        self.assertEqual(found, [(1, "no top-level permissions: (the default token can write)")])

    def test_job_permissions_alone_are_not_top_level(self):
        head = HEAD.replace("permissions:\n  contents: read\n", "") + ""
        head = head.replace("    runs-on:", "    permissions:\n      contents: read\n    runs-on:")
        found = pinned.problems(wf(f"- uses: actions/checkout@{SHA} # v7.0.1", head=head))
        self.assertEqual(len(found), 1)


class Check(unittest.TestCase):
    def test_the_plugin_release_repositories_are_read(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            labs = root / ".github/workflows"
            plugin = root / "release/solidcraft-x/repo/.github/workflows"
            labs.mkdir(parents=True)
            plugin.mkdir(parents=True)
            (labs / "ci.yml").write_text(wf(f"- uses: actions/checkout@{SHA} # v7.0.1"))
            (plugin / "release.yml").write_text(wf("- uses: actions/checkout@v4"))
            count, report = pinned.check(root)
        self.assertEqual(count, 2)
        self.assertEqual(report, ["release/solidcraft-x/repo/.github/workflows/release.yml:9: "
                                  "actions/checkout@v4: not pinned to a full commit SHA"])

    def test_no_workflow_files_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(pinned.main(["pinned.py", tmp]), 1)

    def test_this_repository_is_clean(self):
        root = Path(__file__).resolve().parents[2]
        count, report = pinned.check(root)
        self.assertGreater(count, 2)
        self.assertEqual(report, [])


if __name__ == "__main__":
    unittest.main()
