#!/bin/sh
if [ "$1" = "-c" ] && [ "$2" = "core.quotepath=false" ]; then shift 2; fi
dir=$(dirname "$OSQ_FAKE_RECORD")
printf '%s\n' "$*" >> "$OSQ_FAKE_RECORD"
case "$1" in
--version)
    cat "$dir/version"
    ;;
merge-base)
    cat "$dir/base"
    exit "$(cat "$dir/base-exit" 2>/dev/null || echo 0)"
    ;;
merge-tree)
    if [ "$2" = "--write-tree" ]; then
        cat "$dir/write-tree-output"
        exit "$(cat "$dir/write-tree-exit" 2>/dev/null || echo 0)"
    fi
    cat "$dir/older-output"
    exit "$(cat "$dir/older-exit" 2>/dev/null || echo 0)"
    ;;
*)
    exit 1
    ;;
esac
