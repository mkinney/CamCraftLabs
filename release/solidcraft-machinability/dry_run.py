"""Dry run of the plugin release (CamCraftLabs#222, item 4), headless.

In a scratch plugins folder and a scratch settings folder, with SolidCraft's
command line (`solidcraft-cli`, SolidCraft docs/plugins.md, Installing and
Headless use, read 2026-12-10):

1. review the repository's latest release from its URL: it must be NEW;
2. install OLD from its release URL (review, then install with the two hashes);
3. install NEW over it (`replace`), as the card's update does: same id, the
   installed version must become NEW.

The "Update to x.y.z" offer itself is drawn by the desktop app; checking it is
a manual step (docs/machinability-plugin-release.md for machinability,
docs/moldability-plugin.md for moldability). Nothing is written outside the
scratch folders; the user's plugins and settings are not touched.

    python3 -I dry_run.py owner/repo v1.0.0 v1.0.1 [--plugin moldability] [--cli solidcraft-cli]

`--plugin` names the plugin whose manifest id is checked (default machinability;
CamCraftLabs#371), as publish.py's option of the same name does.

Original script.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plugins  # noqa: E402

PLUGIN_ID = "machinability"


def use(name):
    """Looks for plugin `name`'s manifest id after each install (one of plugins.PLUGINS)."""
    global PLUGIN_ID
    if name not in plugins.PLUGINS:
        raise SystemExit(f"--plugin must be one of {', '.join(sorted(plugins.PLUGINS))}, not {name!r}")
    PLUGIN_ID = plugins.PLUGINS[name][2]


def find(value, key):
    """The first value of `key` anywhere in a JSON reply, or None."""
    if isinstance(value, dict):
        if key in value:
            return value[key]
        children = value.values()
    elif isinstance(value, list):
        children = value
    else:
        return None
    for child in children:
        found = find(child, key)
        if found is not None:
            return found
    return None


class Run:
    def __init__(self, cli, work):
        self.cli = cli
        self.plugins = os.path.join(work, "plugins")
        self.env = dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=os.path.join(work, "settings"))

    def exec(self, command, params):
        args = [self.cli, "--plugins-dir", self.plugins, "exec", command, json.dumps(params)]
        done = subprocess.run(args, env=self.env, capture_output=True, text=True, check=False)
        if done.returncode != 0:
            raise SystemExit(f"{command} failed ({done.returncode}): {done.stderr.strip() or done.stdout.strip()}")
        try:
            return json.loads(done.stdout)
        except json.JSONDecodeError as e:
            raise SystemExit(f"{command}: the reply is not JSON: {e}") from e

    def review(self, url):
        reply = self.exec("plugin.install", {"url": url, "dry_run": True})
        if find(reply, "installed") is not False:
            raise SystemExit(f"the review of {url} did not say installed: false")
        return reply

    def install(self, url, replace):
        reply = self.review(url)
        approval, archive = find(reply, "approval"), find(reply, "archive")
        if not isinstance(approval, str) or not isinstance(archive, str):
            raise SystemExit(f"the review of {url} gave no approval and archive hashes")
        # Grant nothing: the dry run checks install and update, not a run.
        params = {"url": url, "approval": approval, "archive": archive, "approve": {"command_groups": []}}
        if replace:
            params["replace"] = True
        self.exec("plugin.install", params)

    def installed_version(self):
        for plugin in find(self.exec("plugin.list", {}), "plugins") or []:
            manifest = plugin.get("manifest", {}) if isinstance(plugin, dict) else {}
            if manifest.get("id") == PLUGIN_ID:
                return manifest.get("version")
        return None


def reviewed_version(reply):
    """The `version` of the reviewed package: a top-level field of the reply
    (inside `result` when the command line wraps it), never one found deeper,
    such as the replacement information, which can name another version."""
    body = reply.get("result", reply) if isinstance(reply, dict) else None
    version = body.get("version") if isinstance(body, dict) else None
    if not isinstance(version, str):
        raise SystemExit("the review reply has no top-level version")
    return version


def bare(tag):
    return tag[1:] if tag.startswith("v") else tag


def dry_run(cli, repo, old, new, work):
    if not re.fullmatch(r"[A-Za-z0-9-]+/[A-Za-z0-9._-]+", repo):
        raise SystemExit(f"not a repository: {repo!r}")
    for tag in (old, new):
        if not re.fullmatch(r"v?\d+\.\d+\.\d+", tag):
            raise SystemExit(f"not a release tag: {tag!r}")
    run = Run(cli, work)
    base = f"https://github.com/{repo}"
    steps = []

    latest = reviewed_version(run.review(base))
    if latest != bare(new):
        raise SystemExit(f"the latest release of {repo} is {latest}, expected {bare(new)}")
    steps.append(f"latest release reviewed from {base}: {latest}")

    run.install(f"{base}/releases/tag/{old}", replace=False)
    got = run.installed_version()
    if got != bare(old):
        raise SystemExit(f"after installing {old} the installed version is {got}")
    steps.append(f"installed {old} from its URL: {got}")

    run.install(f"{base}/releases/tag/{new}", replace=True)
    got = run.installed_version()
    if got != bare(new):
        raise SystemExit(f"after updating to {new} the installed version is {got}")
    steps.append(f"updated {old} -> {new} from its URL: {got}")
    return steps


def main(argv):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("repo")
    p.add_argument("old")
    p.add_argument("new")
    p.add_argument("--cli", default="solidcraft-cli")
    p.add_argument("--plugin", default="machinability", choices=sorted(plugins.PLUGINS),
                   help="which plugin: its manifest id is looked for after each install")
    a = p.parse_args(argv)
    use(a.plugin)
    with tempfile.TemporaryDirectory(prefix="plugin-dry-run-") as work:
        for line in dry_run(a.cli, a.repo, a.old, a.new, work):
            print(line)
    print("dry run passed")


if __name__ == "__main__":
    main(sys.argv[1:])
