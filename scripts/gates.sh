#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

DENY_VERSION="0.22.3"

gagal() { echo "GATE GAGAL: $*" >&2; exit 1; }
langkah() { echo "== $*"; }

langkah "hook commit-msg"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
printf 'Tambah validasi ID\n' >"$tmp/baik"
printf 'Ubah\n\nCo-Authored-By: X <x@example.com>\n' >"$tmp/coauthor"
printf 'Ubah\n\nGenerated with alat\n' >"$tmp/generated"
sh scripts/hooks/commit-msg "$tmp/baik" || gagal "pesan biasa ditolak"
for f in coauthor generated; do
  if sh scripts/hooks/commit-msg "$tmp/$f" 2>/dev/null; then
    gagal "pesan '$f' diterima"
  fi
done

langkah "format"
cargo fmt --all --check

langkah "clippy"
cargo clippy --workspace --all-targets --locked -- -D warnings

langkah "uji"
cargo test --workspace --locked

langkah "lisensi dan celah"
command -v cargo-deny >/dev/null ||
  gagal "cargo-deny belum terpasang: cargo install cargo-deny --version $DENY_VERSION --locked"
terpasang="$(cargo deny --version | awk '{print $2}' | tr -d '\r')"
[ "$terpasang" = "$DENY_VERSION" ] ||
  gagal "cargo-deny $terpasang, seharusnya $DENY_VERSION"
cargo deny --locked check

echo "SEMUA GATE LULUS"
