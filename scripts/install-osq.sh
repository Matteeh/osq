#!/bin/sh
# Ways to run this script:
#   sh scripts/install-osq.sh           # osq is the Rust program, osq-ts the TypeScript one
#   sh scripts/install-osq.sh --back    # osq is the TypeScript one, osq-rs the Rust one
#   sh scripts/install-osq.sh --update  # rebuild the installed Rust program under its current name
# Only one watcher may run for a project, so stop it before the first two.
set -eu
cd "$(dirname "$0")/.."

usage() {
    echo "usage: sh scripts/install-osq.sh [--back | --update]" >&2
    exit 2
}

if [ "$#" -gt 1 ]; then
    usage
fi
case "${1:-}" in
    '') mode=default ;;
    --back) mode=back ;;
    --update) mode=update ;;
    *) usage ;;
esac

bin_dir="${OSQ_BIN_DIR:-$HOME/.local/bin}"

update_name=
if [ "$mode" = update ]; then
    if [ -e "$bin_dir/osq-rs" ] || [ -L "$bin_dir/osq-rs" ]; then
        update_name=osq-rs
    elif [ -e "$bin_dir/osq-ts" ] || [ -L "$bin_dir/osq-ts" ]; then
        update_name=osq
    else
        echo "osq is not installed in $bin_dir; nothing to update"
        exit 0
    fi
fi

if [ ! -f ui/dist/index.html ]; then
    echo "the dashboard is not built; run pnpm build first" >&2
    exit 1
fi

cargo build --release --locked -p osq-cli
rust_bin="${CARGO_TARGET_DIR:-target}/release/osq"
repo=$(pwd -P)

install_rust() {
    dest=$1
    tmp="$bin_dir/.${dest##*/}.tmp.$$"
    cp "$rust_bin" "$tmp"
    chmod +x "$tmp"
    mv -f "$tmp" "$dest"
}

install_ts() {
    dest=$1
    tmp="$bin_dir/.${dest##*/}.tmp.$$"
    {
        printf '#!/bin/sh\n'
        printf 'exec node "%s/dist/cli/bin.js" "$@"\n' "$repo"
    } >"$tmp"
    chmod +x "$tmp"
    mv -f "$tmp" "$dest"
}

mkdir -p "$bin_dir"
case "$mode" in
    default)
        install_rust "$bin_dir/osq"
        install_ts "$bin_dir/osq-ts"
        rm -f "$bin_dir/osq-rs"
        ;;
    back)
        install_rust "$bin_dir/osq-rs"
        install_ts "$bin_dir/osq"
        rm -f "$bin_dir/osq-ts"
        ;;
    update)
        install_rust "$bin_dir/$update_name"
        ;;
esac
