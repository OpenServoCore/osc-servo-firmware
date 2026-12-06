#!/usr/bin/env bash
#
# Build the flash images of one commit from one canonical path.
#
#   scripts/build-image.sh [--bench] [--telcost] [--window] [--experiment] [--margin] <commit> [<board>/<revision>...]
#
# The images come from a clean export of the commit at one fixed path,
# built against the commit's Cargo.lock. Cargo hashes the absolute path of
# every path dependency outside the workspace root (a local [patch]) into
# crate metadata; the hash lands in symbol names, and rustc orders
# functions by them, so one path keeps one layout. Every release, bench
# and pricing build goes through this script.
#
# Without a board revision it builds every board config under boards/
# (`cargo xtask boards`). Per board revision it builds the app and the boot
# image; each flag adds one measurement image of the app:
# --bench (`<board>-<rev>-app-bench`), --telcost (bench-telcost), --window
# (bench-window), --experiment (the notebooks' image, kernel sec 2.7) and
# --margin (the bench image with the loop-margin stimulus that
# `osc-lab margin` drives).
# Images land in $OSC_BUILD_ROOT/out/<commit>/ as <image>.elf, .bin and
# .sha1; each prints as `<board>/<rev> <image> <sha1>`.
set -euo pipefail

usage() {
    echo "usage: $0 [--bench] [--telcost] [--window] [--experiment] [--margin] <commit> [<board>/<revision>...]" >&2
    exit 2
}

variants=()
while :; do
    case ${1:-} in
        --bench|--telcost|--window|--experiment|--margin) variants+=("$1"); shift ;;
        *) break ;;
    esac
done
[ $# -ge 1 ] || usage
rev_arg=$1; shift

repo=$(cd "$(dirname "$0")/.." && pwd)
root=${OSC_BUILD_ROOT:-$HOME/.cache/osc-build}
rev=$(git -C "$repo" rev-parse --short=8 "$rev_arg^{commit}")
src=$root/src
out=$root/out/$rev

mkdir -p "$root"
lock=$root/lock
mkdir "$lock" 2>/dev/null || { echo "$lock exists: another build is running (or remove it)" >&2; exit 1; }
trap 'rm -rf "$lock"' EXIT

rm -rf "$src"
mkdir -p "$src"
# Extraction time, not commit time: cargo fingerprints by mtime, and the
# target dir is shared across revs.
git -C "$repo" archive "$rev" | tar -xm -C "$src"
mkdir -p "$out"
cd "$src"
export CARGO_TARGET_DIR=$root/target

xtask() { cargo run --locked --quiet --package xtask -- "$@"; }

boards=("$@")
if [ ${#boards[@]} -eq 0 ]; then
    while read -r board revision; do
        boards+=("$board/$revision")
    done < <(xtask boards)
fi

objcopy=$(find "$(rustc --print sysroot)" -name llvm-objcopy -type f | head -1)
[ -n "$objcopy" ] || { echo "no llvm-objcopy: rustup component add llvm-tools" >&2; exit 1; }

lines=()
# build <board> <revision> [<variant flag>]
build() {
    local board=$1 revision=$2 image elf
    shift 2
    while read -r image elf; do
        cp "$elf" "$out/$image.elf"
        "$objcopy" -O binary "$out/$image.elf" "$out/$image.bin"
        echo "$board/$revision $image $(shasum "$out/$image.bin" | cut -d' ' -f1)" > "$out/$image.sha1"
        lines+=("$(cat "$out/$image.sha1")")
    done < <(xtask build "$board" "$revision" --locked "$@")
}

for br in "${boards[@]}"; do
    case $br in */*) ;; *) usage ;; esac
    build "${br%/*}" "${br#*/}"
    for v in ${variants[@]+"${variants[@]}"}; do
        build "${br%/*}" "${br#*/}" "$v"
    done
done

echo "$rev -> $out"
printf '%s\n' "${lines[@]}"
