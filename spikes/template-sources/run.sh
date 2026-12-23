#!/usr/bin/env bash
# Checks every template source as it is, renders it, and checks the result.
# Usage: WORK=<empty scratch directory> ./run.sh
# Prints one line per check: PASS or FAIL. Needs go, javac, java, node, npm, cargo.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
work="${WORK:?set WORK to a scratch directory}"
mkdir -p "$work"

result() { if [ "$2" -eq 0 ]; then echo "PASS  $1"; else echo "FAIL  $1"; fi; }

check_go() { (cd "$1" && go vet ./... && go test ./... && test -z "$(gofmt -l .)") >"$work/log-$2" 2>&1; }
check_java() {
  local classes="$work/classes-$2"
  (cd "$1" && javac -Xlint:all -Werror -d "$classes" $(find src -name '*.java') &&
    java -cp "$classes" "$(cd src/test/java && find . -name 'GreeterTest.java' | sed 's|^\./||; s|\.java$||; s|/|.|g')") >"$work/log-$2" 2>&1
}
check_ts() {
  (cd "$1" && npm install --ignore-scripts --no-audit --no-fund --loglevel=error &&
    npm exec --no -- tsc -b && node --test && node apps/*/src/main.ts) >"$work/log-$2" 2>&1
}

cargo build --quiet --manifest-path "$here/renderer/Cargo.toml" || exit 1
renderer="${CARGO_TARGET_DIR:-$here/renderer/target}/debug/template-sources-spike"

for eco in go java ts; do
  for style in real placeholder; do
    # Check a copy, so installs and build output never land in the source.
    copy="$work/source-$style-$eco"
    rm -rf "$copy" && cp -r "$here/$style/$eco" "$copy" && rm -rf "$copy/node_modules" "$copy/.types"
    "check_$eco" "$copy" "source-$style-$eco"; result "$style source, $eco, as written" $?

    out="$work/out-$style-$eco"
    rm -rf "$out"
    mode=$([ "$style" = real ] && echo rename || echo placeholders)
    "$renderer" "$mode" "$here/$style/$eco" "$out" "$here/answers.toml" >"$work/log-render-$style-$eco" 2>&1
    result "$style source, $eco, render" $?
    "check_$eco" "$out" "out-$style-$eco"; result "$style source, $eco, rendered project" $?
  done
done

# A rename table that misses one spelling must stop the render.
broken="$work/broken-go"
rm -rf "$broken" && cp -r "$here/real/go" "$broken"
printf '[[rename]]\nsample = "example.com/scaffold-sample"\nanswer = "{go_module}"\n' >"$broken/scaffold-module.toml"
"$renderer" rename "$broken" "$work/out-broken-go" "$here/answers.toml" >"$work/log-render-broken" 2>&1
status=$?
[ $status -ne 0 ] && grep -q "survived" "$work/log-render-broken"
result "an incomplete rename table is refused, naming the lines" $?
