#!/usr/bin/env bash
set -euo pipefail

export CARGO_NET_OFFLINE=true
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/anvl-m1-close-target}"

cargo test --locked --offline -p anvl-type -p anvl-service -p anvl-elaborate
PYTHONDONTWRITEBYTECODE=1 python3 experiments/source-elaboration-001/test_oracle.py
PYTHONDONTWRITEBYTECODE=1 python3 experiments/source-elaboration-001/test_oracle.py --summary
