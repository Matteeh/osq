#!/bin/sh
# A fake supervisor for the watch service's tests: records its pid, arguments
# and folder, greets through the log, then waits in a counted loop of at most
# three seconds so it always ends on its own.
printf '%s\t%s\t%s\n' "$$" "$*" "$(pwd)" >> fake-supervisor-started
printf 'supervisor says hello\n'
i=0
while [ "$i" -lt 30 ]; do
    sleep 0.1
    i=$((i + 1))
done
