#!/usr/bin/env bash
# Production entrypoint for Compliance Verification Test Harness (ADR-0039)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

exec python3 run_tests.py "$@"
