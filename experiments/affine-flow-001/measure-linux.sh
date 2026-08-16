#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
binary="$repo_root/target/release/anvl-type-inspect"
sample_count=21
source_hex='6d6f64756c6520746573743b20666e206578706c696369742874616b652076616c75653a207465787429202d3e207465787420217b7d207b2076617220736c6f74203d2074616b652076616c75653b206c6574206d6f766564203d2074616b6520736c6f743b20736c6f74203d20226e6577223b2074616b6520736c6f74207d20666e20636f70792874616b652076616c75653a20753829202d3e20753820217b7d207b206c6574206669727374203d2074616b652076616c75653b2076616c7565207d'

cargo build --manifest-path "$repo_root/Cargo.toml" --locked --offline --release --quiet \
  -p anvl-type --bin anvl-type-inspect

arguments=(
  --package-id-hex 706b673a74657374 --module-path test --source-hex "$source_hex"
  --target-pointer-width 64 --mode build --max-type-depth 64
  --max-operations 100000 --max-inference-variables 64 --max-evidence 256
  --max-diagnostics 128 --max-explanation-operations 2000 --max-response-bytes 16384
)
scratch="$(mktemp -d)"
trap 'rm -rf -- "$scratch"' EXIT

for ((sample = 1; sample <= sample_count; sample++)); do
  /usr/bin/time -f '%e %M' -o "$scratch/timing" \
    "$binary" "${arguments[@]}" >"$scratch/output"
  read -r seconds rss_kib <"$scratch/timing"
  awk -v value="$seconds" 'BEGIN { printf "%.4f\n", value * 1000 }' >>"$scratch/times"
  printf '%s\n' "$rss_kib" >>"$scratch/rss"
  tr -d '\r\n' <"$scratch/output" | sha256sum | cut -d' ' -f1 >>"$scratch/hashes"
done

sort -n "$scratch/times" >"$scratch/times.sorted"
sort -n "$scratch/rss" >"$scratch/rss.sorted"
time_min="$(head -n 1 "$scratch/times.sorted")"
time_median="$(sed -n '11p' "$scratch/times.sorted")"
time_max="$(tail -n 1 "$scratch/times.sorted")"
rss_min="$(head -n 1 "$scratch/rss.sorted")"
rss_median="$(sed -n '11p' "$scratch/rss.sorted")"
rss_max="$(tail -n 1 "$scratch/rss.sorted")"
output_hash="$(head -n 1 "$scratch/hashes")"
distinct_hashes="$(sort -u "$scratch/hashes" | wc -l)"

printf '{"platform":"Ubuntu/WSL x86_64","samples":%d,"wall_time_ms":{"minimum":%s,"median":%s,"maximum":%s},"peak_rss_kib":{"minimum":%s,"median":%s,"maximum":%s},"deterministic_output_hash":"sha256:%s","all_output_hashes_equal":%s}\n' \
  "$sample_count" "$time_min" "$time_median" "$time_max" \
  "$rss_min" "$rss_median" "$rss_max" "$output_hash" \
  "$([[ "$distinct_hashes" -eq 1 ]] && printf true || printf false)"
