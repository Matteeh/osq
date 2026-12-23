#!/bin/sh
# A fake plan worker: appends the arguments it was started with, one per line,
# to a file in its working directory, then exits at once.
printf '%s\n' "$@" >> .queue-autopilot-args
