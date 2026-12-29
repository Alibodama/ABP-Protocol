# Contributing to ABP

Thank you for considering a contribution. ABP is experimental; correctness and transparent security limits are more important than feature count.

## Before contributing

1. Read `docs/protocol-spec.md`, `docs/security-model.md`, and `docs/threat-model.md`.
2. For protocol or cryptography changes, open an issue first to discuss the design. Do not submit a new cryptographic primitive or an undocumented wire-format change.
3. Keep claims in documentation aligned with tested implementation evidence.

## Development checks

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace --bins --release
```

Include regression tests for parser boundaries, malformed input, authentication failures, and replay/reordering behavior where relevant. For parser and wire-format changes, add or update a fuzz target in `fuzz/fuzz_targets/` and run at least a short local campaign with `cargo fuzz` when available. Do not commit generated `fuzz/corpus`, `fuzz/artifacts`, or `fuzz/target` contents. Do not commit secrets, private keys, credentials, personal configuration files, or generated build output.

## Security automation

This public repository runs CodeQL, Dependency Review, OpenSSF Scorecard, cross-platform CI, dependency auditing, and bounded parser fuzzing. A skipped workflow is not a passing security scan. Fuzz campaigns and static analysis do not replace independent protocol review.

## Pull requests

- Explain the problem and the design decision.
- Identify protocol compatibility implications.
- List tests actually run; do not say a test passed unless it did.
- Update the protocol version or documentation when the wire contract changes.
- Keep changes scoped and reviewable.

By submitting a contribution, you agree that it is provided under the repository's Apache-2.0 license unless a separate written agreement says otherwise.
