#!/bin/sh
# A fake opencode for the run feature's opencode tests: writes its arguments
# beside the project, then acts out fake-opencode-mode.
if [ "$1" = "session" ]; then
    printf '%s\n' '{"info":{"cost":0.75,"tokens":{"input":15,"output":3,"reasoning":0,"cache":{"read":0,"write":0}}}}'
    exit 0
fi
project=$(pwd)
parent=$(dirname "$project")
name=$(basename "$project")
printf '%s\n' "$@" > "$parent/$name.args"
mode=$(cat fake-opencode-mode 2>/dev/null || true)
printf '%s\n' '{"type":"step_finish","sessionID":"s1","part":{"cost":0.5,"tokens":{"input":10,"output":2,"reasoning":0,"cache":{"read":0,"write":0}}}}'
result=openspec/changes/001-a/.run/results/1.md
write_result() {
    mkdir -p openspec/changes/001-a/.run/results
    printf '## Changed\n\nA file.\n\nTouched: src/a.txt\n' > "$result"
}
case "$mode" in
    done)
        printf 'a\n' > src/a.txt
        write_result
        ;;
    crash)
        printf '%s\n' '{"type":"error","sessionID":"s1","error":{"type":"unknown","message":"Agent not found: \"osq-coder\""}}'
        exit 1
        ;;
    quota)
        printf '%s\n' '{"type":"error","sessionID":"s1","error":{"type":"provider.quota","message":"Monthly quota exceeded"}}'
        exit 1
        ;;
esac
exit 0
