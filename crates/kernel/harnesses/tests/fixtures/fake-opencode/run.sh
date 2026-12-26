#!/bin/sh
# A fake opencode for run tests: writes its arguments, then acts out one mode.
dir=$(dirname "$0")
case "$1" in
    session)
        printf '%s\n' "$@" > export-args.txt
        case "${FAKE_OPENCODE_MODE:-}" in
            work)
                cat "$dir/../opencode/opencode-export.json"
                exit 0
                ;;
            *)
                exit 1
                ;;
        esac
        ;;
esac
printf '%s\n' "$@" > args.txt
case "${FAKE_OPENCODE_MODE:-}" in
    work|export-fails)
        cat "$dir/../opencode/opencode-run.jsonl"
        ;;
    quota)
        printf '%s\n' '{"type":"error","sessionID":"s1","error":{"type":"provider.quota","message":"Monthly quota exceeded"}}'
        exit 1
        ;;
    no-agent)
        printf '%s\n' '{"type":"error","sessionID":"s1","error":{"type":"unknown","message":"Agent not found: \"osq-coder\""}}'
        printf '%s\n' noise >&2
        exit 1
        ;;
    fail)
        printf '%s\n' boom >&2
        exit 2
        ;;
    hang)
        i=0
        while [ "$i" -lt 100 ]; do sleep 0.1; i=$((i+1)); done
        ;;
esac
exit 0
