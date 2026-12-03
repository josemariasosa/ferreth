#!/bin/bash
set -euo pipefail

./target/debug/rvemu-uart-repro </dev/null >repro.log 2>repro.stderr &
repro_pid=$!

snapshot() {
    printf 'dropped=%s sample=%s time=%s\n' "$1" "$2" "$(date -u +%FT%TZ)"
    LC_ALL=C /bin/ps -M -p "$repro_pid" >"threads-$1-$2.txt"
    awk 'NR > 1 && NF { n++ } END { print "threads=" n+0 }' "threads-$1-$2.txt"
    LC_ALL=C /bin/ps -p "$repro_pid" -o pid,rss,vsz | tee "memory-$1-$2.txt"
}

for dropped in 0 25 50 75 100; do
    until grep -qx "dropped=$dropped" repro.log; do
        kill -0 "$repro_pid"
        sleep 0.1
    done
    snapshot "$dropped" first
done
sleep 5
snapshot 100 later
wait "$repro_pid"
printf 'exit=0\n'
