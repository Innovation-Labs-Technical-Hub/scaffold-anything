#!/usr/bin/env bash
# Renders the email port from the schema, checks that the committed rendered
# files are current, then type-checks each language and runs the contract
# test against its hand-written outbox adapter.
# Usage: WORK=<scratch directory> ./run.sh
# Needs cargo, go, javac, java, node, npm, python3 and uv.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
work="${WORK:?set WORK to a scratch directory}"
mkdir -p "$work"
export PYTHONDONTWRITEBYTECODE=1

result() { if [ "$2" -eq 0 ]; then echo "PASS  $1"; else echo "FAIL  $1 (log: $work/log-$3)"; fi; }
step() { local name="$1" log="$2"; shift 2; ("$@") >"$work/log-$log" 2>&1; result "$name" $? "$log"; }

cargo build --quiet --manifest-path "$here/renderer/Cargo.toml" || exit 1
renderer="${CARGO_TARGET_DIR:-$here/renderer/target}/debug/ports-email-spike"
rm -rf "$work/rendered"
"$renderer" "$here/schema/email-sender.toml" "$work/rendered" >/dev/null
# Rendered code goes through each ecosystem's formatter where one ships with
# the toolchain; the formatted result is what the repository holds.
gofmt -w "$work/rendered/go"
rustfmt --edition 2024 "$work/rendered/rust/src/"*.rs
step "rendered files in the repository are current" render \
  bash -c "cd '$work/rendered' && for f in \$(find . -type f); do cmp -s \"\$f\" '$here/languages/'\"\$f\" || { echo \"stale: \$f\"; exit 1; }; done"

ts="$work/typescript"
rm -rf "$ts" && cp -r "$here/languages/typescript" "$ts"
step "typescript: install"    ts-install bash -c "cd '$ts' && npm install --ignore-scripts --no-audit --no-fund --loglevel=error"
step "typescript: type-check" ts-check   bash -c "cd '$ts' && npm exec --no -- tsc"
step "typescript: contract"   ts-test    bash -c "cd '$ts' && node --test"

step "go: format and vet"     go-check   bash -c "cd '$here/languages/go' && test -z \"\$(gofmt -l .)\" && go vet ./..."
step "go: contract"           go-test    bash -c "cd '$here/languages/go' && go test ./..."

step "rust: format and clippy" rust-check bash -c "cd '$here/languages/rust' && cargo fmt --check && cargo clippy --quiet --all-targets -- -D warnings"
step "rust: contract"          rust-test  bash -c "cd '$here/languages/rust' && cargo test --quiet"

classes="$work/java-classes"
rm -rf "$classes"
step "java: compile, all lint warnings as errors" java-check \
  bash -c "cd '$here/languages/java' && javac -Xlint:all -Werror -d '$classes' \$(find src -name '*.java')"
step "java: contract"          java-test  java -cp "$classes" org.example.email.outbox.OutboxEmailSenderContractTest

step "python: mypy --strict"   py-check   bash -c "cd '$here/languages/python' && uvx --quiet mypy@2.5.0 --cache-dir '$work/mypy-cache' email_port outbox tests"
step "python: contract"        py-test    bash -c "cd '$here/languages/python' && python3 -m unittest -q"

# The contract must catch an adapter that skips validation.
broken="$work/go-broken"
rm -rf "$broken" && cp -r "$here/languages/go" "$broken"
sed -i 's/if err := emailport.ValidateEmailMessage(message); err != nil {/if err := error(nil); err != nil {/' "$broken/outbox/outbox.go"
(cd "$broken" && go test ./outbox/) >"$work/log-go-broken" 2>&1
status=$?
[ $status -ne 0 ] && [ "$(grep -c -- '--- FAIL: TestOutboxPassesTheEmailSenderContract/refuses_' "$work/log-go-broken")" -eq 5 ]
result "go: an adapter that skips validation fails the five refusal cases" $? go-broken
