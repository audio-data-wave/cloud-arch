#!/usr/bin/env bash
#
# Build and push the container images for the current commit of `main`, in every distro variant.
# Requires a prior `docker login ghcr.io`.

set -euo pipefail

die() {
    echo "error: $*" >&2
    exit 1
}

cd "$(dirname "${BASH_SOURCE[0]}")/.."

branch=$(git branch --show-current)
[[ "$branch" == "main" ]] || die "must run on branch 'main', current: '${branch:-detached HEAD}'"

changes=$(git status --porcelain)
[[ -z "$changes" ]] || die "working tree is not clean:"$'\n'"$changes"

git fetch --quiet origin main
git merge-base --is-ancestor HEAD origin/main || die "HEAD is not pushed to origin/main"

[[ -f .env ]] || die "missing .env at the project root"
IMAGE_TAG=check DISTRO=debian docker compose -f docker-compose.build.yml config --quiet ||
    die "set IMAGE_REGISTRY_URL and IMAGE_SOURCE_URL in .env"

IMAGE_TAG=$(git rev-parse HEAD)
export IMAGE_TAG

distros=(debian alpine)

# Build every variant before pushing any, so a failed build publishes nothing.
for action in build push; do
    for distro in "${distros[@]}"; do
        echo "==> $action $distro ($IMAGE_TAG)"
        DISTRO="$distro" docker compose -f docker-compose.build.yml "$action"
    done
done
