# RustAPI (learning repo)

Scratch space for learning Rust.

## Layout

```
Cargo.toml            workspace root; every crate in crates/* is a member
crates/playground/    empty hello-world binary to start from
rust-toolchain.toml   pins the stable channel + rustfmt/clippy
bacon.toml            background check/clippy/test on save
deny.toml             cargo-deny policy (advisories, licenses, bans, sources)
.github/workflows/    CI: fmt --check, clippy -D warnings, test, cargo deny
.vscode/              rust-analyzer runs clippy; format on save
.env.example          copy to .env for local secrets (git-ignored)
```

## Daily commands

| Do this | Command |
|---|---|
| Watch and re-check on save | `bacon` (keys: `c` check, `l` clippy, `t` test, `n` nextest, `r` run) |
| Run the playground | `cargo run -p playground` |
| New exercise crate | `cargo new crates/ch03-variables` (or `--lib`) |
| Run one crate's tests | `cargo test -p <crate>` |
| Everything CI runs | `cargo fmt --all --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo deny check` |
| Add a dependency | `cargo add <crate> -p <crate-name>` |

New crates should opt into the shared lints by adding this to their `Cargo.toml`:

```toml
[lints]
workspace = true
```
