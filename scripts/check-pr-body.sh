#!/usr/bin/env bash
set -euo pipefail

file="${1:-}"
if [ -z "$file" ] || [ ! -f "$file" ]; then
  echo "usage: $0 <markdown-file>" >&2
  exit 1
fi

if awk '
  /^```mermaid/ { in_block = 1; next }
  in_block && /^```/ { in_block = 0; next }
  in_block && /;/ {
    printf "%s:%d: semicolon inside mermaid block: %s\n", FILENAME, FNR, $0
    bad = 1
  }
  END { exit bad ? 1 : 0 }
' "$file"; then
  echo "OK: no semicolons inside mermaid blocks in $file"
else
  echo "FAIL: remove semicolons from mermaid diagram text in $file" >&2
  exit 1
fi
