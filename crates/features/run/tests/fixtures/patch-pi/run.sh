#!/bin/sh
# A fake pi for the dead-patch retry tests: before a dead patch exists it
# writes the row's first files and the result; once one exists it records the
# prompt and whether src/a.txt exists beside the project, then writes only the
# result file.
patch=openspec/changes/001-a/.run/dead/1.patch
result=openspec/changes/001-a/.run/results/1.md
write_result() {
    mkdir -p openspec/changes/001-a/.run/results
    printf '## Changed\n\nA file.\n\nTouched: src/a.txt\n' > "$result"
}
if [ -f "$patch" ]; then
    prompt=
    for arg in "$@"; do
        prompt=$arg
    done
    project=$(pwd)
    parent=$(dirname "$project")
    name=$(basename "$project")
    printf '%s' "$prompt" > "$parent/$name.prompt"
    if [ -f src/a.txt ]; then
        printf 'exists\n' > "$parent/$name.a"
    else
        printf 'missing\n' > "$parent/$name.a"
    fi
    write_result
    exit 0
fi
mode=$(cat fake-pi-mode 2>/dev/null || true)
case "$mode" in
    frozen)
        printf 'a\n' > src/a.txt
        printf 'changed\n' > src/tests/old.rs
        ;;
    *)
        printf 'a\n' > src/a.txt
        printf 'outside\n' > other.txt
        ;;
esac
write_result
exit 0
