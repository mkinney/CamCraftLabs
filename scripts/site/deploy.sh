#!/bin/sh
# Copies ONE part of the built evaluation site (CamCraftLabs#88) into the camcraft/labs subtree of a
# server with rsync. CI never runs this: the repo owner's session runs it after review.
# The repository holds no host, user or path.
#
# Usage: scripts/site/deploy.sh [--rrsync] <target> <item> [site-dir]
#   <target>    [host:]<path>/camcraft/labs  or  [host:]<path>/camcraft/labs/<tool>
#               Any other target is refused. SITE_DEPLOY_TARGET gives it when the argument is "-".
#   --rrsync    The mode of the restricted deploy key (CamCraftLabs#89). The server limits the key to
#               rrsync, so the remote side sees the labs folder as its root. The target is then only
#               "[user@]host:" with no path, and the script writes "./" (index) or "<tool>/" (a tool).
#               It refuses a path, "..", an absolute path and a name that is not a tool folder name.
#   <item>      "index" (index.html, site.css, the top bar's labs-bar.css and labs-bar.js when the
#               build made them, and the cache rules .htaccess) or one tool folder of the
#               site, for example nclint-web. "redirect" (CamCraftLabs#338): only the labs folder's
#               .htaccess, as scripts/site/htaccess-redirect (301 to labs.craftydevs.org).
#               "cache-rules" (CamCraftLabs#338): only the labs folder's .htaccess, as the cache rules
#               scripts/site/htaccess (the way back from "redirect").
#               With a target of the form .../camcraft/labs/<tool>, the item must be that tool.
#   [site-dir]  the folder that build.sh wrote (default: target/site)
# Set SITE_DRY_RUN=1 to list what would change. SITE_DEPLOY_PART=assets or pages sends only the files
# other than pages, or only the pages (.html) (default all: assets, then pages; see below).
# SITE_DEPLOY_WAITS (default "30 90"): the seconds to wait before each new try of "redirect" and
# "cache-rules" when ssh fails (CamCraftLabs#1280); the tests set zeros.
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

mode=path
if [ "${1:-}" = --rrsync ]; then
  mode=rrsync
  shift
fi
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
# The pages name each CSS, JS and WebAssembly file with its content hash (CamCraftLabs#329). A page
# must never be on the server before the files it names: a browser would keep the old file under the
# new name. So the files other than pages go first ("assets"), then the pages ("pages"). The workflow
# sends the assets of every item before the first page; a hand deploy of one item does both in turn.
part=${SITE_DEPLOY_PART:-all}
case "$part" in
  all | assets | pages) ;;
  *) refuse "SITE_DEPLOY_PART is all, assets or pages, not: $part" ;;
esac
if [ "$mode" = rrsync ]; then
  # Only "host:" or "user@host:". No path: the server key fixes the folder. No "/" so no absolute path.
  case "$target" in
    *[!A-Za-z0-9._@:-]* | *:*:* | *@*@* | :* | @* | *@: | *[!:]) refuse "in --rrsync mode the target is only [user@]host: with no path: $target" ;;
  esac
  labs=$target
  tool=$item
  [ "$item" != index ] || tool=
elif [ "${t%/camcraft/labs}" != "$t" ]; then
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

dry=
[ "${SITE_DRY_RUN:-}" = 1 ] && dry=--dry-run

# CamCraftLabs#338: the site moved to labs.craftydevs.org. The item "redirect" replaces the labs
# folder's .htaccess with scripts/site/htaccess-redirect (a 301 for every old address). The item
# "cache-rules" is the way back: it puts the cache rules (scripts/site/htaccess, the .htaccess that
# build.sh writes) back, so the old addresses serve the files that are still there. Each sends only
# that one file and needs no built site.
single=
case "$item" in
  redirect) single=$here/htaccess-redirect ;;
  cache-rules) single=$here/htaccess ;;
esac
if [ -n "$single" ]; then
  waits=${SITE_DEPLOY_WAITS-30 90}
  case "$waits" in
    *[!0-9\ ]*) refuse "SITE_DEPLOY_WAITS is a list of seconds, not: $waits" ;;
  esac
  [ -z "$tool" ] || [ "$mode" = rrsync ] || refuse "the item '$item' goes to .../camcraft/labs, not to a tool folder"
  dest=$labs/
  [ "$mode" != rrsync ] || dest=$labs./
  stage=$(mktemp -d)
  trap 'rm -rf "$stage"' EXIT
  cp "$single" "$stage/.htaccess"
  # CamCraftLabs#1280: the server sometimes does not answer ssh for a while. ssh ends with 255 when
  # the connection fails; then the same file is sent again (safe: a second copy changes nothing).
  # rsync's own exit code does not tell: for the same fault it is 255 or 12, as it happens. So rsync
  # starts ssh through a small script that writes down the exit code of ssh. It has the pipes to rsync
  # open until it ends, so the code is in the file before rsync sees the end of ssh. The eval reads
  # quotes in RSYNC_RSH, as rsync does. Any other error ends the run at once.
  cat > "$stage/ssh.sh" <<'WRAPPER'
code=0
eval "$DEPLOY_SSH \"\$@\"" || code=$?
echo "$code" > "$DEPLOY_SSH_CODE"
exit "$code"
WRAPPER
  DEPLOY_SSH=${RSYNC_RSH:-ssh}
  DEPLOY_SSH_CODE=$stage/ssh-code
  RSYNC_RSH="sh $stage/ssh.sh"
  export DEPLOY_SSH DEPLOY_SSH_CODE RSYNC_RSH
  for wait in $waits last; do
    code=0
    echo none > "$DEPLOY_SSH_CODE"
    # shellcheck disable=SC2086
    rsync -t $dry -- "$stage/.htaccess" "$dest" || code=$?
    if [ "$code" -eq 0 ] || [ "$(cat "$DEPLOY_SSH_CODE")" != 255 ] || [ "$wait" = last ]; then
      exit "$code"
    fi
    echo "deploy.sh: ssh failed; the next try is in $wait s" >&2
    sleep "$wait"
  done
fi

if [ ! -f "$site/index.html" ]; then
  echo "deploy.sh: $site has no index.html. Run scripts/site/build.sh first." >&2
  exit 2
fi
if [ "$item" != index ] && [ ! -d "$site/$item" ]; then
  echo "deploy.sh: $site has no folder '$item'." >&2
  exit 2
fi
if [ "$item" = index ] && [ ! -f "$site/.htaccess" ]; then
  echo "deploy.sh: $site has no .htaccess (the cache rules). Run scripts/site/build.sh again." >&2
  exit 2
fi
python3 -I "$here/check_site.py" "$site"
python3 -I "$here/versions.py" --check "$site"

if [ "$item" = index ]; then
  [ -z "$tool" ] || refuse "the item 'index' goes to .../camcraft/labs, not to a tool folder"
  # In --rrsync mode "$labs" is "host:" and the remote root is the labs folder: "./" is the labs folder.
  dest=$labs/
  [ "$mode" != rrsync ] || dest=$labs./
  if [ "$part" != pages ]; then
    # The shared top bar (CamCraftLabs#427): its style and script, named by every page, go first.
    for bar in labs-bar.css labs-bar.js; do
      if [ -f "$site/$bar" ]; then
        # shellcheck disable=SC2086
        rsync -t $dry -- "$site/$bar" "$dest"
      fi
    done
    # shellcheck disable=SC2086
    rsync -t $dry -- "$site/site.css" "$site/.htaccess" "$dest"
  fi
  if [ "$part" != assets ]; then
    # shellcheck disable=SC2086
    rsync -t $dry -- "$site/index.html" "$dest"
  fi
else
  dest=$labs/$item/
  [ "$mode" != rrsync ] || dest=$labs$item/
  # Each pass sends a copy of the folder (times kept) with only its own files: the assets pass every
  # file but the pages, the pages pass only the pages. So no asset ever goes up next to its pages.
  stage=$(mktemp -d)
  trap 'rm -rf "$stage"' EXIT
  if [ "$part" != pages ]; then
    mkdir "$stage/assets"
    cp -Rp "$site/$item/." "$stage/assets/"
    find "$stage/assets" -type f -name '*.html' -exec rm -f {} +
    # shellcheck disable=SC2086
    rsync -rt $dry -- "$stage/assets/" "$dest"
  fi
  if [ "$part" != assets ]; then
    mkdir "$stage/pages"
    cp -Rp "$site/$item/." "$stage/pages/"
    find "$stage/pages" -type f ! -name '*.html' -exec rm -f {} +
    # shellcheck disable=SC2086
    rsync -rt $dry -- "$stage/pages/" "$dest"
  fi
fi
