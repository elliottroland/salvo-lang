#!/usr/bin/env bash
# Runs the SALVO_NU_LIST hook over the test suite, std (with its tests),
# modules/ and examples/, and writes notes/NU-0-*.txt (named-unions build,
# package N0a; NAMED_UNIONS_BUILD.md). Raw lines go to tmp/nu-list/.
#
#   tools/nu-list.sh            # the suite (cargo test) and the projects
#   tools/nu-list.sh projects   # only the projects (std, modules, examples)
#
# The hook is read by the checker once per process; the suite run appends to
# one file, every project run to its own.
set -uo pipefail
cd "$(dirname "$0")/.."
out="$PWD/tmp/nu-list"
mkdir -p "$out" notes
salvo="$PWD/target/debug/salvo"
cargo build -q || exit 1

inputs=()
if [ "${1:-}" != "projects" ]; then
    : > "$out/raw_cargo.tsv"
    SALVO_NU_LIST="$out/raw_cargo.tsv" cargo test --no-fail-fast 2>&1 | tail -n 40 > "$out/cargo-test.log"
fi
inputs+=(--in "cargo=$out/raw_cargo.tsv")

analyze() { # area:program dir
    local label="$1" dir="$2" raw="$out/raw_${1//[:\/]/-}.tsv"
    : > "$raw"
    (cd "$dir" && SALVO_NU_LIST="$raw" "$salvo" analyze > "$out/analyze-${label//[:\/]/-}.log" 2>&1)
    inputs+=(--in "$label=$raw")
}
analyze std:lib lib
analyze modules:aws modules/aws
for d in modules/aws/demo/* modules/aws/examples/*; do
    [ -f "$d/salvo.toml" ] && analyze "modules:$(basename "$d")" "$d"
done
for d in examples/*/; do
    analyze "examples:$(basename "$d")" "$d"
done

python3 tools/nu_list_report.py --out notes "${inputs[@]}" > "$out/summary.txt"
cat "$out/summary.txt"
