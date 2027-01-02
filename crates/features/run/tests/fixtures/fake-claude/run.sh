#!/bin/sh
# A fake Claude Code for the run feature: writes its arguments beside the
# project, then acts out fake-claude-mode.
project=$(pwd)
printf '%s\n' "$@" > "$(dirname "$project")/$(basename "$project").args"
case "$(cat fake-claude-mode 2>/dev/null || true)" in
    done)
        printf 'a\n' > src/a.txt
        mkdir -p openspec/changes/001-a/.run/results
        printf '## Changed\n\nA file.\n\nTouched: src/a.txt\n' > openspec/changes/001-a/.run/results/1.md
        printf '%s\n' '{"type":"result","subtype":"success","is_error":false,"modelUsage":{"m":{"inputTokens":10,"outputTokens":2,"costUSD":0.5}}}'
        ;;
    limit)
        printf '%s\n' '{"type":"rate_limit_event","rate_limit_info":{"status":"rejected"}}'
        printf '%s\n' '{"type":"result","subtype":"success","is_error":true,"result":"You have hit your limit"}'
        exit 1
        ;;
esac
exit 0
