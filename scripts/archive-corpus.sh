#!/bin/sh
# Print the path of a copy of osq's own history for the corpus tests.
#
# The records osq keeps of its work leave git when a database keeps them
# (ADR 035). Git never forgets the commit below, so the tests read decisions/,
# openspec/ and osq.toml as they were there, and mean the same on every machine.
# The copy is made once, under the folder the one argument names.
set -eu

commit=447618819dd53ced9f1bfa3168b637af62bdf61a
short=$(printf '%.9s' "$commit")
mkdir -p "$1"
folder="$(cd "$1" && pwd)/archive-corpus-$short"
cd "$(dirname "$0")/.."

if [ ! -d "$folder" ]; then
    if ! git cat-file -e "$commit^{commit}" 2>/dev/null; then
        echo "the corpus tests need commit $short; run git fetch --unshallow" >&2
        exit 1
    fi
    new="$folder.$$"
    mkdir "$new"
    git archive "$commit" decisions openspec osq.toml | tar -xf - -C "$new"
    # Another test may have made the copy meanwhile. Then mv puts this one inside it.
    mv "$new" "$folder"
    rm -rf "$folder/$(basename "$new")"
fi
printf '%s\n' "$folder"
