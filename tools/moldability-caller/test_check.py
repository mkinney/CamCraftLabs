"""Caller regressions; provenance: our SolidCraft v0.68.0 discovery contract."""
import unittest
from check import check


class Caller(unittest.TestCase):
    def run_case(self, installed=True, approved=True, disabled=False, schema=1,
                 changed=False, folder=True, refused=False):
        calls = []
        def call(command, params):
            calls.append(command)
            if command == 'plugin.list':
                return {'plugins': [{'manifest': {'id': 'moldability'},
                                     'disabled': disabled}] if installed else []}
            if command == 'plugin.grants':
                return {'grants': [{'id': 'moldability', 'status': 'current',
                                   'package_hash': 'fixture', 'command_groups': ['file'],
                                   'folders': [{'name': 'work-folder-for-step-export',
                                                'read': True, 'write': folder}]}]
                        if approved else []}
            if command == 'plugin.tools':
                return {'tools': [{'approval': 'changed' if changed else 'fixture'}]}
            self.assertEqual(command, 'moldability.check')
            self.assertEqual(params, {'approval': 'fixture', 'params': {}})
            if refused:
                return {'result': {'schema': 1, 'checked': False, 'error': 'Check refused'}}
            return {'result': {'schema': schema, 'findings': [
                {'severity': 'will_fail', 'rule_id': 'MOLD-WALL'},
                {'severity': 'costly'}]}}
        try:
            return check('', '', '', call), calls
        except ValueError:
            if schema == 1 and not refused:
                self.assertNotIn('moldability.check', calls)
            raise

    def test_missing(self):
        with self.assertRaisesRegex(ValueError, 'missing'):
            self.run_case(installed=False)

    def test_unapproved(self):
        with self.assertRaisesRegex(ValueError, 'approval'):
            self.run_case(approved=False)

    def test_disabled(self):
        with self.assertRaisesRegex(ValueError, 'disabled'):
            self.run_case(disabled=True)

    def test_installed(self):
        rows, calls = self.run_case()
        self.assertEqual(rows, [{'severity': 'will_fail', 'rule_id': 'MOLD-WALL'}])
        self.assertEqual(calls, ['plugin.list', 'plugin.grants', 'plugin.tools', 'moldability.check'])

    def test_unknown_schema(self):
        with self.assertRaisesRegex(ValueError, 'schema'):
            self.run_case(schema=2)

    def test_changed(self):
        with self.assertRaisesRegex(ValueError, 'changed'):
            self.run_case(changed=True)

    def test_folder_not_approved(self):
        with self.assertRaisesRegex(ValueError, 'approval'):
            self.run_case(folder=False)

    def test_check_refused(self):
        with self.assertRaisesRegex(ValueError, 'Check refused'):
            self.run_case(refused=True)
