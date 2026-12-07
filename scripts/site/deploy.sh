#!/bin/sh
# Copies ONE part of the built evaluation site (CamCraftLabs#88) into the camcraft/labs subtree of a
# server with rsync. CI never runs this: the repo owner's session runs it after review.
# The repository holds no host, user or path.
#
# Usage: scripts/site/deploy.sh <target> <item> [site-dir]
#   <target>    [host:]<path>/camcraft/labs  or  [host:]<path>/camcraft/labs/<tool>
#               Any other target is refused. SITE_DEPLOY_TARGET gives it when the argument is "-".
#   <item>      "index" (index.html and site.css) or one tool folder of the site, for example nclint-web.
#               With a target of the form .../camcraft/labs/<tool>, the item must be that tool.
#   [site-dir]  the folder that build.sh wrote (default: target/site)
# Set SITE_DRY_RUN=1 to list what would change.
#
# Safety: nothing outside camcraft/labs is written. The script never deletes on the target (no rsync
# delete option): a file that the build no longer makes stays on the server until the owner removes it.
set -eu
# The name checks use bracket ranges. Fix the locale so that a-z means only lower case letters.
LC_ALL=C
export LC_ALL
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)

refuse() {
  echo "deploy.sh: refused: $1" >&2
  echo "deploy.sh: the target must end in /camcraft/labs or /camcraft/labs/<tool>; the item is 'index' or one tool folder." >&2
  exit 2
}

target=${1:-}
[ "$target" = - ] && target=${SITE_DEPLOY_TARGET:-}
item=${2:-}
site=${3:-$root/target/site}
[ -n "$target" ] || refuse "no target"
[ -n "$item" ] || refuse "no item (index or a tool folder)"

# Validate everything before anything is read or written.
t=${target%/}
case "$t" in
  *..* | *[[:space:]]*) refuse "the target has '..' or a space: $target" ;;
  -*) refuse "the target starts with '-': $target" ;;
esac
case "$item" in
  *[!a-z0-9-]* | -*) refuse "bad item name: $item" ;;
esac
if [ "${t%/camcraft/labs}" != "$t" ]; then
  labs=$t
  tool=
elif [ "${t%/camcraft/labs/*}" != "$t" ] && [ "${t%/camcraft/labs/*}/camcraft/labs/${t##*/}" = "$t" ]; then
  labs=${t%/*}
  tool=${t##*/}
  case "$tool" in
    *[!a-z0-9-]* | -*) refuse "bad tool folder in the target: $tool" ;;
  esac
  [ "$item" = "$tool" ] || refuse "the target names the tool '$tool' but the item is '$item'"
else
  refuse "the target does not end in /camcraft/labs or /camcraft/labs/<tool>: $target"
fi

if [ ! -f "$site/index.html" ]; then
  echo "deploy.sh: $site has no index.html. Run scripts/site/build.sh first." >&2
  exit 2
fi
if [ "$item" != index ] && [ ! -d "$site/$item" ]; then
  echo "deploy.sh: $site has no folder '$item'." >&2
  exit 2
fi
python3 -I "$here/check_site.py" "$site"

dry=
[ "${SITE_DRY_RUN:-}" = 1 ] && dry=--dry-run
if [ "$item" = index ]; then
  [ -z "$tool" ] || refuse "the item 'index' goes to .../camcraft/labs, not to a tool folder"
  # shellcheck disable=SC2086
  rsync -t $dry -- "$site/index.html" "$site/site.css" "$labs/"
else
  # shellcheck disable=SC2086
  rsync -rt $dry -- "$site/$item/" "$labs/$item/"
fi
