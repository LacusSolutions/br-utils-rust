# AGENTS.md

Orientation for AI agents working in the **BR Utils Rust** repository (Rust crates of BR Utils, published to crates.io).

## Status

Early pre-release scaffold (`0.0.1`). Every crate exports only a placeholder `hello_world()` function and `CRATE_NAME` constant. The public APIs, architecture, and tooling are still being defined; do not treat the placeholder as a stable API.

## Layout

- `Cargo.toml`: workspace members, shared package metadata, and workspace lints.
- `packages/<crate>/`: one crate per package. `br-utils-commons`, `cpf-*`, `cnpj-*`, `br-utils`. Each crate declares its own `version` and internal dependencies (`version` + `path`) in its `Cargo.toml`, so crates are versioned and released independently.
- Source: `packages/<crate>/src/lib.rs`; tests: `packages/<crate>/tests/`.
- Each crate mirrors the LICENSE at its root.

## Dependency direction

`br-utils-commons → {cpf,cnpj}-dv` and `br-utils-commons → {cpf,cnpj}-fmt`; `{br-utils-commons, dv} → {cpf,cnpj}-{gen,val}`; `{cpf,cnpj}-{fmt,gen,val} → {cpf,cnpj}-utils`; `{cpf,cnpj}-utils → br-utils`. Upstream crates must never depend on downstream ones. Check the sibling language repos in the workspace for domain semantics and parity expectations.

## Commands

Run from this repo root:

```bash
cargo test --workspace
cargo test -p <crate>
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
```

Do not add per-crate build, lint, or format configuration; prefer the root `Cargo.toml` workspace settings. Do not add dependencies without developer approval.

## Git and releases

- Conventional Commits with the crate directory as scope, for example `feat(cpf-dv): ...`; use `internal` for root-only changes when no crate scope fits.
- Work on `main` only when the developer asks for direct commits; otherwise use a feature branch and PR.
- Do not run `cargo publish`, create tags, or create GitHub Releases. Only the maintainer dispatches the release workflow, once per crate; tags and releases use the `<crate>@<version>` format.
- Each crate starts at version `0.0.1` in its own `packages/<crate>/Cargo.toml`. When bumping a crate or changing an internal dependency requirement, update only the affected crates; publish upstream crates before dependents.
- Never add `.cursor/`, `.claude/`, or other local tooling to the repository.
