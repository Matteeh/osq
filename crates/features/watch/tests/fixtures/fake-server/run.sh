#!/bin/sh
# A fake server program for the watch tests: records each start and acts out
# fake-server-mode.
printf '%s\t%s\t%s\n' "$$" "$*" "$(pwd)" >> fake-server-started
mode=$(cat fake-server-mode 2>/dev/null || true)
if [ "$mode" = "build" ] && [ "$*" = "serve --server" ]; then
    starts=$(wc -l < fake-server-started)
    if [ "$starts" -lt 2 ]; then
        exit 75
    fi
    printf 'server ready\n' > fake-server-ready
    i=0
    while [ "$i" -lt 5 ]; do
        sleep 0.1
        i=$((i + 1))
    done
    printf 'server ended\n' > fake-server-ended
    exit 0
fi
printf 'server says hello\n'
i=0
while [ "$i" -lt 30 ]; do
    sleep 0.1
    i=$((i + 1))
done
