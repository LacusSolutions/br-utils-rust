# BR Utils for Rust

Brazilian document utilities (CPF and CNPJ) for Rust, published to crates.io.

> **Status:** early pre-release scaffold (`0.0.1`). Every crate currently exports a placeholder `hello_world()` function while the architecture and public APIs are defined. Crates are versioned and released independently.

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

Each crate has its own version, declared in `packages/<crate>/Cargo.toml`; all crates currently start at `0.0.1`. Dependency direction follows the other BR Utils repositories:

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

The monorepo uses Cargo (Rust 1.84 as the minimum supported version, edition 2021). Shared package metadata and lints live in the root `Cargo.toml`; each crate is a workspace member under `packages/<crate>/` and declares its own version and internal dependency requirements (`version` plus `path`).

```bash
cargo test --workspace                   # run all tests
cargo test -p cpf-dv                     # run one crate
cargo fmt --all -- --check               # check formatting
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps --open   # build and open docs
```

Source lives in `packages/<crate>/src`, integration tests in `packages/<crate>/tests`. Workspace lints forbid unsafe code, require documentation, and enable Clippy `all` and `pedantic`; CI treats warnings as errors. Do not add per-crate copies of shared configuration.

## Publishing

Each crate is versioned and released independently through the `Release and Publish to crates.io` GitHub Actions workflow (`.github/workflows/publish.yml`), which requires this repository secret:

| Secret | Purpose |
| ------ | ------- |
| `CARGO_REGISTRY_TOKEN` | crates.io API token allowed to publish the crates |

To release a crate:

1. Bump `version` in `packages/<crate>/Cargo.toml` and commit it to `main`.
2. If the crate adopts a new version of an internal dependency, update that dependency requirement in the crate's `Cargo.toml` and make sure the upstream crate is already published to crates.io.
3. Dispatch the workflow from `main` and select the crate. The workflow runs the checks, verifies that the `<crate>@<version>` tag and crates.io version do not exist, publishes only that crate, and creates the GitHub Release and tag `<crate>@<version>`.

Internal dependencies are declared per crate with both `version` and `path`; Cargo strips `path` when publishing and resolves the required version from crates.io. Publish upstream crates before dependents. While crates are at `0.0.x`, Cargo treats each patch as incompatible, so adopting an upstream bump requires updating the dependent crate's requirement and publishing it.

## License

[MIT](LICENSE)
