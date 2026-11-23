#!/bin/sh
# A fake pi for the plan feature's worker tests: acts out .plan-run-mode.
last=
for argument in "$@"; do
    last=$argument
done
if [ -f .plan-run-mode ]; then
    . ./.plan-run-mode
fi
exit 0
