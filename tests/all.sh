#!/usr/bin/env bash
# Runs the command line test and every window script, three at a time. Usage: tests/all.sh <scratch folder> [target/debug]
out=${1:?a scratch folder is needed}; bin=${2:-target/debug}; mkdir -p "$out"; bad=0; i=0
one() { if [ "$1" = cli ]; then node tests/cli.mjs "$bin/patrol.exe" "$out/cli"; else node tests/app.mjs "$bin/PullPatrol.exe" "$out/$1" "tests/app-$1.mjs" "$2"; fi > "$out/$1.log" 2>&1; echo "exit $?" >> "$out/$1.log"; }
all="fit-pulls learn states fit-states first github again issues follow rules fit-agents inbox more trouble decide tour start own update menus queue checks team fit-settings pro account cli"
for n in $all; do i=$((i+1)); while [ "$(jobs -rp | wc -l)" -ge 3 ]; do sleep 0.3; done; one $n $((9440+i)) & done
wait
for n in $all; do tail -1 "$out/$n.log" | grep -q '^exit 0$' && echo "ok   $n" || { echo "FAIL $n"; bad=1; grep -vE '^ok' "$out/$n.log" | tail -12; }; done
exit $bad
