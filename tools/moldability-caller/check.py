#!/usr/bin/env python3
"""Call Moldability safely; provenance: SolidCraft v0.68.0 command schemas, Apache-2.0."""
import argparse
import json
import subprocess
import sys


def check(cli, plugins, design, call=None):
    """Discovery and grants are inspected before running any plugin code."""
    def execute(command, params):
        result = subprocess.run(
            [cli, '--plugins-dir', plugins, '--keep-plugin-approvals',
             'exec', '--in', design, command, json.dumps(params)],
            check=True, capture_output=True, text=True)
        return json.loads(result.stdout)
    call = call or execute
    listed = call('plugin.list', {})
    installed = next((p for p in listed['plugins']
                      if p['manifest']['id'] == 'moldability'), None)
    if installed is None:
        raise ValueError('Moldability is missing; install it first.')
    if installed['disabled']:
        raise ValueError('Moldability is disabled; enable it first.')
    grants = call('plugin.grants', {})
    grant = next((g for g in grants['grants'] if g['id'] == 'moldability'), {})
    folders = grant.get('folders', [])
    if (grant.get('status') != 'current' or not grant.get('package_hash')
            or 'file' not in grant.get('command_groups', [])
            or not any(f.get('name') == 'work-folder-for-step-export'
                       and f.get('read') and f.get('write') for f in folders)):
        raise ValueError('Moldability needs approval of its file group and STEP folder.')
    # Named tool discovery provides the current path/hash without guessing install layout.
    tool = call('plugin.tools', {'name': 'moldability.check'})['tools'][0]
    if tool.get('approval') != grant['package_hash']:
        raise ValueError('Moldability changed; review and approve it again.')
    result = call('moldability.check', {'approval': tool['approval'], 'params': {}})['result']
    if result.get('schema') != 1:
        raise ValueError('Unsupported Moldability reply schema.')
    if result.get('checked') is False:
        raise ValueError(result['error'])
    return [f for f in result['findings'] if f['severity'] == 'will_fail']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', default='solidcraft-cli')
    parser.add_argument('--plugins', required=True)
    parser.add_argument('design')
    args = parser.parse_args()
    try:
        print(json.dumps(check(args.cli, args.plugins, args.design), indent=2))
        return 0
    except (ValueError, KeyError, IndexError, OSError, subprocess.CalledProcessError) as error:
        print(str(error), file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
