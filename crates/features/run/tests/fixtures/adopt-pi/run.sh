#!/bin/sh
# A fake pi for adoption: records its starts, then works slowly or at once.
project=$(pwd)
parent=$(dirname "$project")
name=$(basename "$project")
printf 'started\n' >> "$parent/$name.runs"
mode=$(cat fake-pi-mode 2>/dev/null || true)
result=openspec/changes/001-a/.run/results/1.md
write_output() {
    printf 'a\n' > src/a.txt
    mkdir -p openspec/changes/001-a/.run/results
    printf '## Changed\n\nA file.\n\nTouched: src/a.txt\n' > "$result"
}
case "$mode" in
    slow)
        sleep 1
        printf '{"type":"message_end","message":{"role":"assistant","content":[{"type":"text","text":"working"}]}}\n'
        i=0
        while [ "$i" -lt 15 ]; do
            sleep 0.1
            i=$((i + 1))
        done
        write_output
        ;;
    quick)
        write_output
        ;;
esac
exit 0
