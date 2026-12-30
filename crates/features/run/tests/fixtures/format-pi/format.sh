#!/bin/sh
# A fake formatter for the format tests: checks that the task's format process
# record exists while it runs, then appends "<language> formatted" to each file
# it is given.
record="$OSQ_CHANGE/.run/running/1.format.process.json"
i=0
while [ "$i" -lt 200 ] && [ ! -f "$record" ]; do
    sleep 0.05
    i=$((i + 1))
done
if [ ! -f "$record" ]; then
    exit 9
fi
language="$1"
shift
for file in "$@"; do
    printf '%s formatted\n' "$language" >> "$file"
done
