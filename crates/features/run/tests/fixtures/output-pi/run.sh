#!/bin/sh
# A fake pi for the run output tests: lists the task's output files and whether
# its own stdout is a regular file beside the project, then writes the file and
# the result the done mode of fake-pi writes.
project=$(pwd)
parent=$(dirname "$project")
name=$(basename "$project")
ls openspec/changes/001-a/.run/output > "$parent/$name.output"
if [ -f /proc/$$/fd/1 ]; then
    printf 'file\n' >> "$parent/$name.output"
fi
printf 'a\n' > src/a.txt
result=openspec/changes/001-a/.run/results/1.md
mkdir -p openspec/changes/001-a/.run/results
printf '## Changed\n\nA file.\n\nTouched: src/a.txt\n' > "$result"
exit 0
