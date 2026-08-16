#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

experiment_root="$(cd "$(dirname "$0")" && pwd)"
pwsh_bin="${ANVL_PWSH:-}"
if [[ -z "$pwsh_bin" ]]; then
  if command -v pwsh >/dev/null 2>&1; then
    pwsh_bin="$(command -v pwsh)"
  elif [[ -x /home/wilson/.cache/anvl-pwsh-7.6.4/pwsh ]]; then
    pwsh_bin=/home/wilson/.cache/anvl-pwsh-7.6.4/pwsh
  else
    printf 'PowerShell 7 is required for the portable access-model measurement.\n' >&2
    exit 1
  fi
fi

sample_count=21
scratch="$(mktemp -d)"
trap 'rm -rf -- "$scratch"' EXIT

for ((sample = 1; sample <= sample_count; sample++)); do
  /usr/bin/time -f '%e %M' -o "$scratch/timing" \
    "$pwsh_bin" -NoProfile -File "$experiment_root/model.ps1" >"$scratch/output"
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
