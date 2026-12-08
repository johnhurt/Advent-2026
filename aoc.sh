#!/bin/bash
# aoc.sh — one-stop helper for Advent of Code 2026
#
#   aoc.sh           scaffold + download today's puzzle (input & description)
#   aoc.sh 1 | 2     submit today's part 1 or part 2 answer
#   aoc.sh push      update README benchmarks, then commit & push (only if benchmarks succeed)
set -euo pipefail

cd "$(dirname "$0")"

# Pull the AoC session cookie from the macOS keychain and hand it to aoc-cli
~/Projects/Scripts/secret-get aoc-session > ~/.adventofcode.session

MONTH=$(date +%m)
if [[ $MONTH == 12 ]]; then
    DAY=$(( 10#$(date +%d) ))   # force base-10 (leading zero would be read as octal)
    (( DAY > 25 )) && DAY=25
else
    echo "aoc.sh: it's not December — no current puzzle day" >&2
    exit 1
fi

CMD="${1:-}"

case "$CMD" in
    "")
        echo "🎄 Advent of Code 2026 — day $DAY"
        if [[ -f src/bin/$(printf '%02d' "$DAY").rs ]]; then
            echo "day $DAY already scaffolded, skipping scaffold"
        else
            cargo scaffold "$DAY"
        fi
        cargo download "$DAY"
        # strip trailing newline(s) from the downloaded input
        INPUT="data/inputs/$(printf '%02d' "$DAY").txt"
        if [[ -s $INPUT ]]; then
            printf '%s' "$(cat "$INPUT")" > "$INPUT"
        fi
        open "https://adventofcode.com/2026/day/$DAY"
        echo "🎄 Type \`aoc.sh 1\` when part one is solved."
        ;;
    1 | 2)
        echo "🚀 Submitting day $DAY part $CMD"
        cargo solve "$DAY" --release  --submit "$CMD"
        ;;
    push)
        # Regenerate README benchmark table; only push if every solution ran
        echo "⏱  Updating benchmarks..."
        cargo all --release --time
        # the stars workflow commits straight to the remote — rebase on top of it
        git pull --rebase --autostash
        git add -A
        if git diff --cached --quiet; then
            echo "Nothing to push."
        else
            git commit -m "Day $DAY"
            git push
            echo "✔ pushed"
        fi
        ;;
    *)
        echo "usage: aoc.sh [1|2|push]" >&2
        exit 1
        ;;
esac
