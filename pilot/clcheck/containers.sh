#!/bin/sh
# cl-check harness containers: OpenCAMLib (LGPL) + trimesh in one container and
# CAMotics (GPL) in another, on a docker host reached by ssh, or on the local
# docker host (`-`). Both tools run only as external programs; nothing is
# vendored or linked, nothing is installed on any host, and `down` removes the
# containers and the volume.
#
# usage: pilot/clcheck/containers.sh up <ssh-host|-> <camcraft-commit>
#        pilot/clcheck/containers.sh down <ssh-host|->
#
# <ssh-host> `-` uses the local docker, as pilot/rs274-readback.sh does.
# <camcraft-commit> is a hex commit id; nothing else is accepted, because it
# goes into a shell command on the docker host.
#
# - labs-clcheck-ocl: python:3.11-slim (native arm64 or amd64). pip installs
#   opencamlib 2023.1.11 (the newest wheel; it has no cp312+ aarch64 wheel),
#   trimesh, numpy, scipy, rtree. Clones NeoTech/Camcraft at <commit> (sparse:
#   examples/catalog) into the shared volume at /w/cc.
# - labs-clcheck-cam: ubuntu:18.04 linux/amd64 (qemu on arm hosts) with the
#   upstream CAMotics 1.2.0 release .deb (no distro ships CAMotics) and the one
#   library the .deb does not declare (libqt5websockets5).
# - The scripts in pilot/clcheck/py are copied to /w/py.
#
# CLCHECK_SUFFIX (optional, [a-z0-9-] only) is appended to the two container
# names and the volume, so a second run on the same docker host gets its own
# set (labs-clcheck-ocl<suffix>, ...); its cases file must name the same
# containers in [harness]. `down` with the same suffix removes only that set.
set -eu

cmd=$1
host=$2
here=$(cd "$(dirname "$0")" && pwd)
sfx=${CLCHECK_SUFFIX:-}
case $sfx in
  # The letters are listed: a range like a-z also matches capitals in some
  # locales.
  *[!abcdefghijklmnopqrstuvwxyz0123456789-]*) echo "containers.sh: CLCHECK_SUFFIX may only have a-z, 0-9 and -" >&2; exit 2 ;;
esac
ocl=labs-clcheck-ocl$sfx
cam=labs-clcheck-cam$sfx
vol=labs-clcheck-w$sfx
deb=https://github.com/CauldronDevelopmentLLC/CAMotics/releases/download/1.2.0-release/camotics_1.2.0_amd64.deb
debsum=5dc5ba0c53a8eb8ce6b3bd2c3bd903465fde860742a7764f2511b188a507c2c0

if [ "$host" = "-" ]; then
  r() { sh -c "$1"; }
else
  r() { ssh -o BatchMode=yes "$host" "$@"; }
fi

if [ "$cmd" = down ]; then
  r "docker rm -f $ocl $cam >/dev/null 2>&1; docker volume rm $vol >/dev/null 2>&1" || true
  exit 0
fi

commit=$3
case $commit in
  ''|*[!0-9a-fA-F]*) echo "containers.sh: <camcraft-commit> must be a hex commit id" >&2; exit 2 ;;
esac

r "docker volume create $vol >/dev/null"
r "docker run -d --name $ocl -v $vol:/w python:3.11-slim sleep 86400 >/dev/null"
r "docker run -d --platform linux/amd64 --name $cam -v $vol:/w ubuntu:18.04 sleep 86400 >/dev/null"

r "docker exec $ocl sh -c '\
  apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq \
  --no-install-recommends git ca-certificates >/dev/null 2>&1 && \
  pip install -q --root-user-action=ignore opencamlib==2023.1.11 trimesh numpy scipy rtree && \
  git clone -q --filter=blob:none --sparse https://github.com/NeoTech/Camcraft.git /w/cc && \
  cd /w/cc && git checkout -q $commit && git sparse-checkout set examples/catalog && \
  mkdir -p /w/py /w/out'" >&2

r "docker exec $cam sh -c '\
  apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq \
  curl ca-certificates >/dev/null 2>&1 && mkdir -p /dl && cd /dl && \
  curl -sSLO $deb && echo \"$debsum  camotics_1.2.0_amd64.deb\" | sha256sum -c - && \
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq ./camotics_1.2.0_amd64.deb \
  libqt5websockets5 >/dev/null 2>&1 && camsim --version'" >&2

for f in "$here"/py/*.py; do
  r "docker exec -i $ocl sh -c 'cat > /w/py/$(basename "$f")'" < "$f"
done
r "docker exec $ocl python -c 'import opencamlib as o, trimesh as t; print(o.version(), t.__version__)'"
