# Release process

ABP releases are versioned snapshots of the source tree. A tag is not evidence of production readiness: release notes and the repository's status declaration must continue to describe the software accurately.

## Before creating a tag

1. Merge reviewed changes into `main`.
2. Confirm the required CI checks pass on Linux, Windows, and macOS.
3. Confirm `cargo fmt`, Clippy, the full workspace test suite, the MSRV check, dependency audit, and Docker smoke test are green.
4. Confirm the latest bounded parser fuzz campaigns pass for both `abp-frame` and `socks5-udp`.
5. Update `CHANGELOG.md`, the workspace version in `Cargo.toml`, and any protocol-version documentation that actually changed.
6. Review `SECURITY.md`, the README limitations, and the 1.0 acceptance gates.
7. Create an annotated version tag from the reviewed commit.

Use semantic versions. Alpha tags should include a prerelease suffix, for example `v0.1.0-alpha.3`. Do not reuse or move a published tag.

## Automated release

Pushing a `v*` tag starts the release workflow. It creates a draft release, then independently formats, lints, tests, and builds the workspace on five native targets: Linux x86-64, Linux ARM64, Windows x86-64, macOS Apple Silicon, and macOS Intel. Each runner creates its own archive and SHA-256 sidecar.

For this public repository, GitHub artifact attestations record build provenance for each package and the consolidated checksum manifest. The workflow uploads each archive and sidecar directly to the draft GitHub Release, avoiding Actions artifact storage for release binaries.

The final job downloads the platform archives, creates `SHA256SUMS`, attests the manifest, uploads it, and publishes the release only after all platform jobs succeed. A failed matrix job leaves the release as a draft. The installer scripts select the correct native asset for Linux/macOS architecture and verify its SHA-256 sidecar before replacing local binaries. They do not install a service, generate secrets, or configure a VPN.

## Verify downloads

On Linux, after downloading all release files into the same directory:

```sh
sha256sum --check SHA256SUMS
```

To verify one package against its sidecar:

```sh
sha256sum --check abp-linux-x86_64.tar.gz.sha256
```

On macOS, use `shasum -a 256 --check` with the relevant checksum file. On Windows, use PowerShell's `Get-FileHash -Algorithm SHA256` and compare the hexadecimal digest with the published `.sha256` file.

## Release guarantees and non-guarantees

- Linux, Windows, and macOS builds are tested by the workflow before packaging.
- Checksums detect accidental corruption; they do not prove who built a file. Artifact attestations add verifiable build provenance for these public release assets.
- Reproducible bit-for-bit builds, signed native executables, and independent security certification are not claimed by this workflow.
- The current product remains an alpha TCP relay and SOCKS5 proxy, not a system-wide VPN. Do not publish a stable 1.0 release until every gate in [the roadmap](roadmap.md) has verifiable evidence.
