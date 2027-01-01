#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

export CARGO_TARGET_DIR="./target"

commands=(
    "cargo fmt"
    "cargo clippy --fix --all-targets --all-features --allow-dirty --allow-staged"
)

manifests=(*/Cargo.toml)
total=${#manifests[@]}
number=0
status=0

for manifest in "${manifests[@]}"; do
    service=$(dirname "$manifest")
    number=$((number + 1))
    echo "SERVICE $number/$total: $service"

    for command in "${commands[@]}"; do
        echo "- \"$command\""
        if ! (cd "$service" && $command); then
            echo "error: \"$command\" failed in $service" >&2
            status=1
        fi
    done
    echo
done

exit "$status"
