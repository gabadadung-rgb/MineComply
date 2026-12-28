#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

if git config --get core.hooksPath >/dev/null; then
  echo "core.hooksPath sedang diatur; hook di .git/hooks tidak akan dipakai." >&2
  exit 1
fi

tujuan="$(git rev-parse --git-common-dir)/hooks/commit-msg"
if [ -e "$tujuan" ] && ! cmp -s scripts/hooks/commit-msg "$tujuan"; then
  echo "Sudah ada hook lain di $tujuan; tidak ditimpa." >&2
  exit 1
fi

mkdir -p "$(dirname "$tujuan")"
cp scripts/hooks/commit-msg "$tujuan"
chmod +x "$tujuan"
echo "Hook terpasang: $tujuan"
