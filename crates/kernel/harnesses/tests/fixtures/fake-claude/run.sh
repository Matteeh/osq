#!/bin/sh
# A fake Claude Code for harness tests: writes its arguments, then acts out one mode.
dir=$(dirname "$0")
printf '%s\n' "$@" > args.txt
case "${FAKE_CLAUDE_MODE:-}" in
    work)
        cat "$dir/../claude/claude-run.jsonl"
        ;;
    limit)
        printf '%s\n' '{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":1798916400}}'
        printf '%s\n' '{"type":"result","subtype":"success","is_error":true,"result":"You have hit your limit"}'
        exit 1
        ;;
    login)
        printf '%s\n' '{"type":"result","subtype":"success","is_error":true,"result":"Not logged in"}'
        printf '%s\n' noise >&2
        exit 1
        ;;
    fail)
        printf '%s\n' boom >&2
        exit 2
        ;;
    quiet)
        exit 3
        ;;
    hang)
        i=0
        while [ "$i" -lt 100 ]; do sleep 0.1; i=$((i+1)); done
        ;;
esac
exit 0
