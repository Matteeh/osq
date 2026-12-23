#!/bin/sh
# A fake pi for the format tests: copies every file under "<project>.writes"
# over the project, deletes each path listed in "<project>.deletes", then
# writes the task result file.
project="$(pwd)"
writes="$project.writes"
if [ -d "$writes" ]; then
    (cd "$writes" && find . -type f -print) | while IFS= read -r file; do
        mkdir -p "$(dirname "$file")"
        cp "$writes/$file" "$file"
    done
fi
deletes="$project.deletes"
if [ -f "$deletes" ]; then
    while IFS= read -r file; do
        if [ -n "$file" ]; then
            rm -f "$file"
        fi
    done < "$deletes"
fi
mkdir -p openspec/changes/001-a/.run/results
printf '## Changed\n\nA file.\n\nTouched: none\n' > openspec/changes/001-a/.run/results/1.md
exit 0
