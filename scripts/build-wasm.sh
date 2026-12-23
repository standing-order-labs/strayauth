#!/usr/bin/env bash
# Build the specimen contracts to WASM and check each one against the size budget.
# Usage: scripts/build-wasm.sh [OUT_DIR]   (default: target/specimens)
set -euo pipefail
cd "$(dirname "$0")/.."

out="${1:-target/specimens}"
budget=8192 # Bytes. The specimens are examples to read; one that outgrows this should be split.
specimens=(batcher checkout_loose checkout_tied plan_loose plan_tied rewards swap_loose swap_tied vault_loose vault_tied)

command -v stellar >/dev/null || {
  echo "stellar-cli is missing: https://developers.stellar.org/docs/tools/cli/install-cli" >&2
  exit 1
}
mkdir -p "$out"
stellar contract build --locked --optimize --out-dir "$out"

status=0
for name in "${specimens[@]}"; do
  file="$out/$name.wasm"
  if [ ! -f "$file" ]; then
    echo "missing: $file" >&2
    status=1
    continue
  fi
  size=$(wc -c <"$file" | tr -d ' ')
  hash=$(sha256sum "$file" | cut -d' ' -f1)
  echo "$name $size bytes $hash"
  if [ "$size" -gt "$budget" ]; then
    echo "$name is over the budget of $budget bytes" >&2
    status=1
  fi
done
exit "$status"
