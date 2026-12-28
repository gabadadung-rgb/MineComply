# MineComply

Dokumen acuan: `AGENTS.md`, `Arsitektur.md`, `Keputusan-M0.md`, `Roadmap.md`.

## Persiapan (Windows, Git Bash)
Perlu Git, rustup, dan *C++ Build Tools* (MSVC).
Langkah-langkah ini **BELUM DIVERIFIKASI** di Windows.

```bash
rustc --version                      # harus 1.97.1 (rust-toolchain.toml)
cargo install cargo-deny --version 0.22.3 --locked
bash scripts/install-hooks.sh
bash scripts/gates.sh
```
