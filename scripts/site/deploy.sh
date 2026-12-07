#!/bin/sh
# Copies the built evaluation site (CamCraftLabs#88) to a target with rsync. CI never runs this:
# the repo owner's session runs it after review. The repository holds no host, user or path.
# Usage: scripts/site/deploy.sh <target> [site-dir]
#   <target>    an rsync destination (a local path or host:path); or set SITE_DEPLOY_TARGET
#   [site-dir]  the folder that build.sh wrote (default: target/site)
# Set SITE_DRY_RUN=1 to list what would change. The site is checked before it is copied.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
target=${1:-${SITE_DEPLOY_TARGET:-}}
site=${2:-$root/target/site}
if [ -z "$target" ]; then
  echo "deploy.sh: no target. Give it as the first argument or in SITE_DEPLOY_TARGET." >&2
  exit 2
fi
if [ ! -f "$site/index.html" ]; then
  echo "deploy.sh: $site has no index.html. Run scripts/site/build.sh first." >&2
  exit 2
fi
python3 -I "$here/check_site.py" "$site"
dry=
[ "${SITE_DRY_RUN:-}" = 1 ] && dry=--dry-run
# --delete keeps the target equal to the build; the trailing slashes copy the contents.
# shellcheck disable=SC2086
rsync -rt --delete --chmod=D755,F644 $dry "$site/" "$target/"
