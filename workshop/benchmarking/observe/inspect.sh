#!/usr/bin/env bash
# Run from the repository root with GNU binutils, jq and Cargo on Linux x86-64.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

target() {
    jq -er --arg name "$1" 'select(.target.name == $name and .executable != null) | .executable'
}
live=$(cargo rustc --release --locked -p marketforge-live --features live-trades \
    --test trade_diagnostics --message-format=json-render-diagnostics -- \
    --emit=llvm-ir,link -Ccodegen-units=1 | target trade_diagnostics)
"$live" --exact disabled_preserves_frame_limit_and_receipt | tee "$tmp/test"
grep -q '1 passed' "$tmp/test"
grep -q 'live_trades.*run_with' "$live.ll"
grep -q '^; .*std::time::SystemTime::now' "$live.ll"
grep -q '^; .*tokio::time::instant::Instant::now' "$live.ll"
grep -E '^; (call|invoke) (std::time::|tokio::time::instant::Instant::now)' "$live.ll" | sort | uniq -c
if grep -E '^; (call|invoke) (std::time::Instant|marketforge_observability|.*FrameMetrics|.*Reporter)' "$live.ll"; then
    echo 'Found a diagnostic call in the disabled peer' >&2
    exit 1
fi

bench=$(cargo bench --locked -p marketforge-benchmarking --bench observability \
    --no-run --message-format=json-render-diagnostics | target observability)
for name in plain disabled; do
    objdump -d --no-show-raw-insn --no-addresses --disassemble="marketforge_e06_$name" "$bench" |
        sed -E 's/marketforge_e06_(plain|disabled)/probe/g;s/-?0x[0-9a-f]+\(%rip\)/rip/g' > "$tmp/$name"
    grep -q '<probe>:' "$tmp/$name"
    grep -q 'observe.*decode' "$tmp/$name"
    grep -q 'observe.*consume' "$tmp/$name"
done
diff -u "$tmp/plain" "$tmp/disabled"
echo 'Matching direct and disabled frame instructions'
sha256sum "$live.ll" "$bench"
