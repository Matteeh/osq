#!/bin/sh
# A fake plan worker: writes the arguments it was started with, one per line,
# to a file in its working directory, then exits at once.
printf '%s\n' "$@" > .plan-run-start-args
