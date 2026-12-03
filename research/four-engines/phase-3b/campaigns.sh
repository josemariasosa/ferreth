#!/bin/bash
set -euo pipefail
lab=${1:?scratch root}
sources="$(cd "$(dirname "$0")" && pwd)"
measure() {
    local name=$1 backend=$2
    shift 2
    local binary=candidate
    if [[ "$backend" == registry ]]; then binary=control; fi
    local campaign=$1 count=$2 mode=$3
    python3 "$sources/measure.py" "$lab/bin/$binary" "$campaign" "$count" "$lab/registry" "$lab/$name" "$mode" "$backend"
}

case "${2:-all}" in
    oracle|all)
        measure oracle-a registry A 1 record
        measure oracle-b registry B 16 record
        ;;
esac
case "${2:-all}" in
    latency|all)
        # Interleave builds by campaign for the matched timing comparison.
        measure control-a64 registry A 64 compare
        measure candidate-a64 headless A 64 compare
        measure control-b64 registry B 64 compare
        measure candidate-b64 headless B 64 compare
        ;;
esac
case "${2:-all}" in
    endurance|all)
        measure campaign-a headless A 5000 compare
        measure campaign-b headless B 5000 compare
        ;;
esac
