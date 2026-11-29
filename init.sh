#!/usr/bin/env bash
set -euo pipefail

if [[ -f .env ]]; then
    set -a
    source .env
    set +a
fi

EDITOR="${EDITOR:-vi}"
: "${SESSION_ID:?SESSION_ID not found}"

day="${1:-$(TZ=America/New_York date +%-d)}"
year="${2:-$(TZ=America/New_York date +%Y)}"
day="$((10#$day))"
printf -v day_id "d%02d" "$day"

input_file="y${year}/input/${day_id}.txt"
source_file="y${year}/src/bin/${day_id}.rs"

mkdir -p "y${year}/input" "y${year}/src/bin"

if [[ ! -s "$input_file" ]]; then
    curl -fsS --cookie "session=${SESSION_ID}" \
        "https://adventofcode.com/${year}/day/${day}/input" \
        -o "$input_file"
    if grep -q "log in" "$input_file"; then
        rm -f "$input_file"
        echo "failed to fetch input; check SESSION_ID" >&2
        exit 1
    fi
fi

if [[ ! -e "$source_file" ]]; then
    sed "s/__DAY__/${day_id}/g" template.rs > "$source_file"
fi

"$EDITOR" "$source_file" "$input_file"
