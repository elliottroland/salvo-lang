#!/usr/bin/env bash
# Runs the SALVO_NU_VIEW hook (named-unions build, N23b) and reports the
# records per kind and area; the listing files go to notes/NU-N23-sites-*.txt.
#
#   tools/nu-view.sh projects        # std, modules/aws (+demos, examples), examples/*, a copy of demo/
#   tools/nu-view.sh suite           # the test data and inline programs (cargo test, -j 4)
#   tools/nu-view.sh all             # both
#   tools/nu-view.sh <area>...       # re-run one or more of: std modules examples demo check run emit corpus
#
# Raw lines go to tmp/nuv/. Exit status 1 when P, W, L, R, PU or B! is not
# zero in what was run (`--zero`), so a sweep area can be guarded.
set -uo pipefail
cd "$(dirname "$0")/.."
out="$PWD/tmp/nuv"
mkdir -p "$out" notes
salvo="$PWD/target/debug/salvo"
cargo build -j 4 -q || exit 1

want() { # is area $1 selected
    [ "$mode" = all ] && return 0
    case " $* " in *" $1 "*) return 0 ;; esac
    return 1
}
mode="${1:-all}"
areas=("$@")
[ "$mode" = projects ] && areas=(std modules examples demo)
[ "$mode" = suite ] && areas=(check run emit corpus)
[ "$mode" = all ] && areas=(std modules examples demo check run emit corpus)
sel() { local a; for a in "${areas[@]}"; do [ "$a" = "$1" ] && return 0; done; return 1; }

inputs=()
analyze() { # label dir
    local label="$1" dir="$2" raw="$out/raw_${1//[:\/]/-}.tsv"
    : > "$raw"
    (cd "$dir" && SALVO_NU_VIEW="$raw" "$salvo" analyze > "$out/analyze-${label//[:\/]/-}.log" 2>&1)
    inputs+=(--in "$label=$raw")
}
suite() { # label cargo-args...
    local label="$1" raw="$out/raw_$1.tsv"; shift
    : > "$raw"
    SALVO_NU_VIEW="$raw" SALVO_SKIP_E2E=1 cargo test -j 4 --no-fail-fast "$@" -- --test-threads 4 --skip a_default_run_writes_nothing > "$out/suite-$label.log" 2>&1
    inputs+=(--in "$label=$raw")
}

if sel std; then analyze std:lib lib; fi
if sel modules; then
    analyze modules:aws modules/aws
    for d in modules/aws/demo/* modules/aws/examples/*; do
        [ -f "$d/salvo.toml" ] && analyze "modules:$(basename "$d")" "$d"
    done
fi
if sel examples; then
    for d in examples/*/; do
        analyze "examples:$(basename "$d")" "$d"
    done
fi
if sel demo; then
    rm -r "$PWD/tmp/demo-copy" 2>/dev/null || find "$PWD/tmp/demo-copy" -delete 2>/dev/null
    mkdir -p tmp/demo-copy && cp -R demo/. tmp/demo-copy/
    analyze demo:demo tmp/demo-copy
fi
if [ "$mode" = all ] || [ "$mode" = suite ]; then
    # the whole suite: check data, run data, emit tests, corpus and inline programs, by context
    suite cargo --workspace
else
    if sel check; then suite check -p salvo-core --test check_data; fi
    if sel run; then suite run -p salvo-cli --test run_data; fi
    if sel emit; then suite emit -p salvo-backend-kotlin -p salvo-backend-rust; fi
    if sel corpus; then suite corpus -p salvo-core --test corpus_tests; fi
fi

notes=notes
[ "$mode" = all ] || [ "$mode" = projects ] || [ "$mode" = suite ] || notes="$out/last"
python3 tools/nu_view_report.py --out "$notes" "${inputs[@]}" --zero
