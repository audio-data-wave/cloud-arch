#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

export CARGO_TARGET_DIR="./target"

green="" red="" reset=""
if [[ -t 1 ]]; then
    green=$'\e[32m' red=$'\e[31m' reset=$'\e[0m'
    export CARGO_TERM_COLOR=always
fi

checks=(
    "cargo fmt --all -- --check"
    "cargo clippy -- -D warnings"
    "cargo test"
)

manifests=(*/Cargo.toml)
total=${#manifests[@]}
number=0
failures=""

for manifest in "${manifests[@]}"; do
    service=$(dirname "$manifest")
    number=$((number + 1))
    echo "SERVICE $number/$total: $service"

    for check in "${checks[@]}"; do
        printf -- '- "%s" ' "$check"
        if output=$(cd "$service" && $check 2>&1); then
            echo "${green}PASS${reset}"
        else
            echo "${red}FAIL${reset}"
            failures+=$'\n'"${red}==> $service: $check${reset}"$'\n'"$output"$'\n'
        fi
    done
    echo
done

if [[ -n "$failures" ]]; then
    echo "FAILURES"
    echo "$failures"
    exit 1
fi
