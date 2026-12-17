#!/usr/bin/env bash
# Deterministic fixtures and literal loopback only. No venue mode or CLI forwarding.
set -euo pipefail

if (( $# != 0 )); then
    echo "usage: bash scripts/engine/testing/check_components.sh" >&2
    exit 2
fi
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../.."

check_profile() {
    cargo test --frozen -p marketforge-auth "$@" --no-default-features \
        --features http --example bybit_public
    cargo test --frozen -p marketforge-auth "$@" --all-features --lib --tests
    cargo test --frozen -p marketforge-conformance "$@" --test g08_admission
    cargo test --frozen -p marketforge-live "$@" --no-default-features \
        --features collector-projection --test collector_projection
    cargo test --frozen -p marketforge-collector --features loopback "$@"
}

python3 -B .agents/tasks/13-hyperliquid-testnet-integration/check_fixture.py
check_profile
check_profile --release
