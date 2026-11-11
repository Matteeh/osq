#!/bin/sh
# A fake pi for the dependency tests: copies every file under
# "<project>.writes" over the project, then writes src/a.txt and the result
# file as the done mode does.
writes="$(pwd).writes"
if [ -d "$writes" ]; then
    (cd "$writes" && find . -type f -print) | while IFS= read -r file; do
        mkdir -p "$(dirname "$file")"
        cp "$writes/$file" "$file"
    done
fi
printf 'a\n' > src/a.txt
mkdir -p openspec/changes/001-a/.run/results
printf '## Changed\n\nA file.\n\nTouched: src/a.txt\n' > openspec/changes/001-a/.run/results/1.md
exit 0
