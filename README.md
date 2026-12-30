# BR Utils for Rust

Brazilian document utilities (CPF and CNPJ) for Rust, published to crates.io.

> **Status:** early pre-release scaffold (`0.0.1`). Every crate currently exports a placeholder `hello_world()` function while the architecture and public APIs are defined.

## Crates

| Crate | Description |
| ----- | ----------- |
| `br-utils-commons` | Reusable utilities shared by the BR Utils crates |
| `cpf-dv` | Utility to calculate check digits on CPF (Brazilian Individual Taxpayer ID) |
| `cpf-fmt` | Utility to format CPF (Brazilian Individual Taxpayer ID) |
| `cpf-gen` | Utility to generate valid CPF (Brazilian Individual Taxpayer ID) |
| `cpf-val` | Utility to validate CPF (Brazilian Individual Taxpayer ID) |
| `cpf-utils` | Utilities to deal with CPF (Brazilian Individual Taxpayer ID) |
| `cnpj-dv` | Utility to calculate check digits on CNPJ (Brazilian Business Tax ID) |
| `cnpj-fmt` | Utility to format CNPJ (Brazilian Business Tax ID) |
| `cnpj-gen` | Utility to generate valid CNPJ (Brazilian Business Tax ID) |
| `cnpj-val` | Utility to validate CNPJ (Brazilian Business Tax ID) |
| `cnpj-utils` | Utilities to deal with CNPJ (Brazilian Business Tax ID) |
| `br-utils` | Utilities to deal with Brazilian documents (CPF and CNPJ) |

All crates share the `0.0.1` pre-release version. Dependency direction follows the other BR Utils repositories:

```text
br-utils-commons → {cpf,cnpj}-dv, {cpf,cnpj}-fmt
{br-utils-commons, dv} → {cpf,cnpj}-{gen,val}
{cpf,cnpj}-{fmt,gen,val} → {cpf,cnpj}-utils
{cpf,cnpj}-utils → br-utils
```

## Usage

```toml
[dependencies]
cpf-dv = "0.0.1"
```

```rust
fn main() {
    println!("{}", cpf_dv::hello_world());
}
```

## Development

The monorepo uses Cargo (Rust 1.84 as the minimum supported version, edition 2021). Shared package metadata, internal dependency versions, and lints live in the root `Cargo.toml`; each crate is a workspace member under `packages/<crate>/`.

```bash
cargo test --workspace                   # run all tests
cargo test -p cpf-dv                     # run one crate
cargo fmt --all -- --check               # check formatting
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps --open   # build and open docs
```

Source lives in `packages/<crate>/src`, integration tests in `packages/<crate>/tests`. Workspace lints forbid unsafe code, require documentation, and enable Clippy `all` and `pedantic`; CI treats warnings as errors. Do not add per-crate copies of shared configuration.

## Publishing

Releases run manually through the `Release and Publish to crates.io` GitHub Actions workflow (`.github/workflows/release.yml`), which requires this repository secret:

| Secret | Purpose |
| ------ | ------- |
| `CARGO_REGISTRY_TOKEN` | crates.io API token allowed to publish the crates |

To release a new version, update `version` in `[workspace.package]` and the internal dependency versions in `[workspace.dependencies]` in the root `Cargo.toml`, commit the bump, and dispatch the workflow from `main`. The workflow publishes the crates in dependency order, then creates the GitHub Release.

## License

[MIT](LICENSE)
