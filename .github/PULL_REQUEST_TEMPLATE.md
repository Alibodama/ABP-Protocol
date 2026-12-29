## Summary

Describe the change and the motivation.

## Protocol and security impact

- [ ] No wire-format or security behavior change.
- [ ] Protocol documentation and compatibility notes updated.
- [ ] Threat model / security model reviewed for this change.

## Validation

List the exact commands run and their results. Do not mark checks as passed unless they were executed.

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --locked --workspace --all-targets -- -D warnings`
- [ ] `cargo test --locked --workspace`
- [ ] `cargo build --locked --workspace --bins --release`
- [ ] Parser/wire-format changes include updated fuzz targets or explain why they do not need one.
- [ ] No generated build output, fuzz corpus, secrets, or private keys are included.
