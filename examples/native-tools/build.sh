#!/usr/bin/env bash
# Build the trusted runtime first, then compile its bytes into the packager.
set -euo pipefail
usage() {
    echo 'usage: bash examples/native-tools/build.sh NEW_DIRECTORY [--baseline] [--static-session] [--minimal] [--single-process]' >&2
    exit 2
}
[[ $# -ge 1 && $1 != --* ]] || usage
baseline=false
release_flags=(--release)
session_flags=()
for option in "${@:2}"; do
    case "$option" in
        --baseline) baseline=true ;;
        --static-session) session_flags=(-- -C target-feature=+crt-static) ;;
        --minimal|--single-process)
            [[ " ${release_flags[*]} " != *" $option "* ]] || usage
            release_flags+=("$option")
            ;;
        *) usage ;;
    esac
done
if [[ $(uname -sm) != "Linux x86_64" ]]; then
    echo 'The standalone tool build requires Linux x86-64.' >&2
    exit 1
fi
mkdir -- "$1"
out=$(realpath -- "$1")
cd "$(dirname "$0")/../.."
name=anvl-tools-linux-x86_64
tools=$out/$name
mkdir "$out/build" "$tools" "$tools/source"
unset ANVL_RELEASE_LAUNCHER ANVL_SESSION_TEMPLATE

# Use Cargo's actual outputs even with a custom target directory.
build_bin() {
    cargo rustc --locked --release -p anvl-elaborate --features cli --bin "$1" \
        --message-format=json-render-diagnostics "${@:2}" |
        python3 -c 'import json, sys
(binary,) = [r["executable"] for r in map(json.loads, sys.stdin)
             if r.get("executable") and r["target"]["name"] == sys.argv[1]]
print(binary)' "$1"
}

build_apps() {
    local cli=$1 dest=$2
    shift 2
    "$cli" build examples/word_count.anvl --native "$@" -o "$dest/anvl-wc"
    "$cli" build examples/stats/main.anvl --native "$@" -o "$dest/anvl-stats"
    "$cli" build examples/calculator.anvl --native "$@" -o "$dest/anvl-calc"
    for app in fib sieve levenshtein search; do
        "$cli" build "examples/native-tools/$app.anvl" --native "$@" -o "$dest/anvl-$app"
    done
}

if $baseline; then
    mkdir "$out/dev"
    dev=$(build_bin anvl)
    build_apps "$dev" "$out/dev"
fi
# Every launch hashes the complete executable. Optimize the template for
# size without changing the compiler or the ANVL worker's optimization mode.
launcher=$(CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_LTO=fat \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 build_bin anvl-launcher)
cp "$launcher" "$out/build/launcher"
# Only the sealed template can amortize the larger static image over the
# session. Keep the portable image and the worker identical in both builds.
session=$(ANVL_SESSION_TEMPLATE=1 CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_LTO=fat \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 build_bin anvl-launcher "${session_flags[@]}")
if (( ${#session_flags[@]} )); then
    headers=$(LC_ALL=C readelf -Whl "$session")
    if [[ $headers == *INTERP* || ! $headers =~ Type:[[:space:]]+DYN ]]; then
        echo 'Expected a static position-independent session launcher.' >&2
        exit 1
    fi
fi
cp "$session" "$tools/session-template"
export ANVL_RELEASE_LAUNCHER=$out/build/launcher
cli=$(build_bin anvl)
cp "$cli" "$out/build/anvl"
build_apps "$out/build/anvl" "$tools" "${release_flags[@]}"

cp LICENSE examples/native-tools/{README.md,batch.py,compare.py,compute.py,prewarm.py,profile_launch.py,search.py,session.py} "$tools/"
cp examples/{calculator,word_count}.anvl "$tools/source/"
cp examples/native-tools/{fib,sieve,levenshtein,search}.anvl "$tools/source/"
cp examples/stats/main.anvl "$tools/source/stats.anvl"
(
    cd "$tools"
    sha256sum anvl-* source/* LICENSE README.md session-template *.py > SHA256SUMS
    python3 -B compare.py --samples 1
    python3 -B compute.py --samples 1
    python3 -B search.py --samples 1
)
cd "$out"
tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner \
    -czf "$name.tar.gz" "$name"
sha256sum "$name.tar.gz" > "$name.tar.gz.sha256"
printf 'Archive %s/%s.tar.gz\n' "$out" "$name"
