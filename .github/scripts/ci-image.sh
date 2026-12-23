#!/bin/bash
# Runs a script inside the image of Veloren's CI, which has the toolchain, the
# system libraries and the dependencies already compiled.
#
# To repeat a check on your machine:
#   CONTAINER_ENGINE=podman .github/scripts/ci-image.sh .gitlab/scripts/unittest.sh
set -euo pipefail

cd "$(dirname "$0")/../.."

# Upstream changes this tag together with the toolchain.
tag="$(sed -n 's/^ *CACHE_IMAGE_TAG: *//p' .gitlab-ci.yml)"
image="registry.gitlab.com/veloren/ci-tools/cache/quality:${tag:?not found in .gitlab-ci.yml}"

# git refuses to work in a folder of another user, and the build asks it for
# the version.
"${CONTAINER_ENGINE:-docker}" run --rm \
  --volume "$PWD:/ferrumland" \
  --workdir /ferrumland \
  --env CARGO_TARGET_DIR=/dockercache/target \
  --env GIT_CONFIG_COUNT=1 \
  --env GIT_CONFIG_KEY_0=safe.directory \
  --env GIT_CONFIG_VALUE_0=/ferrumland \
  "$image" bash -c '
    set -e
    source ~/.cargo/env
    source .gitlab/scripts/env.sh
    df -h /
    free -h
    cargo --version
    status=0
    "$1" || status=$?
    df -h /
    exit "$status"
  ' bash "$1"
