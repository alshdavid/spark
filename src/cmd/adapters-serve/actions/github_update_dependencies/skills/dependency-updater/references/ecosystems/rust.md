# Rust

Rust details for the steps in `SKILL.md`. These are common defaults: the project's own commands and CI take precedence, and you should verify a command works in the repo before relying on it.

- **Manifests:** `Cargo.toml` (workspace root and every member).
- **Lockfiles:** `Cargo.lock`.
- **Toolchain pins:**
  - `rust-toolchain.toml` (`channel`) or `rust-toolchain`;
  - CI: `dtolnay/rust-toolchain@<version>`, `toolchain:` inputs;
  - Docker: `FROM rust:<ver>`, `ARG RUST_VERSION=`.
- **Minimum version:** `rust-version` in `[package]` or `[workspace.package]`.
- **Latest:** `rustup update stable && rustc +stable --version`. For a dated nightly, pick one that has every component the project needs: https://rust-lang.github.io/rustup-components-history/.
- **Outdated:**
  - `cargo update --dry-run --verbose`: dependencies held back by a requirement show as `Unchanged <crate> vX (available: vY)`.
  - `cargo info <crate> | grep '^version:'`: shown as `version: X (latest Y)`.
  - `cargo outdated` or `cargo upgrade --dry-run`, if they work in this repo.
- **Edit manifests:** `cargo upgrade --incompatible` (cargo-edit), `cargo add <crate>@<ver>`, or edit directly.
- **Snapshot:** `cargo tree --workspace --depth 1 --prefix none | sort -u > /tmp/deps-before-rust.txt`.
- **Refresh lockfile:** `cargo update`. It prints `Updating <crate> vX -> vY` for each change, so its output is the record.
- **Reverse deps:** `cargo tree --workspace -i <crate>@<version>`.
- **Audit:**
  - Install with `cargo install cargo-audit --locked` if `cargo audit --version` fails.
  - Filter: `cargo audit --color never 2>&1 | grep -E '^(Crate|Version|Warning|Title|ID|Solution|error|warning):'`.
  - A vulnerability prints `error: N vulnerabilities found!` and exits non-zero.
  - Do not add ignores to `.cargo/audit.toml`.
- **Locked install in CI:** `--locked`, `--frozen`.
- **Changelogs:** `$CARGO_HOME/registry/src/*/<crate>-<version>/` (default `~/.cargo`).
