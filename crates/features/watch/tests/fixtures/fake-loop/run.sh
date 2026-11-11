#!/bin/sh
# A fake loop for the watch supervisor's tests: acts out fake-loop-mode.
printf '%s %s\n' "$$" "$*" >> fake-loop-starts
mode=$(cat fake-loop-mode 2>/dev/null || true)
stay() {
    i=0
    while [ "$i" -lt 100 ]; do
        sleep 0.1
        i=$((i + 1))
    done
}
case "$mode" in
    build)
        starts=$(wc -l < fake-loop-starts)
        if [ "$starts" -lt 3 ]; then
            exit 75
        fi
        stay
        ;;
    crash)
        exit 1
        ;;
    stay)
        printf 'loop says hello\n'
        stay
        ;;
esac
