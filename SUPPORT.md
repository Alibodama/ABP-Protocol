# Support

ABP is an experimental open-source networking project. The maintainers welcome
well-researched bug reports, reproducible test cases, documentation fixes, and
focused design discussions.

## Before opening an issue

1. Read the [README](README.md) and the [installation guide](docs/installation.md).
2. Check existing [issues](https://github.com/Alibodama/ABP-Protocol/issues)
   for a duplicate.
3. Include the ABP version or commit, operating system, Rust toolchain, exact
   command (with secrets removed), expected behavior, actual behavior, and
   relevant sanitized logs.
4. For a suspected protocol or security defect, do not publish exploit details.
   Follow [SECURITY.md](SECURITY.md) instead.

## Scope

Public issues are for reproducible defects, documentation problems, and
actionable feature proposals. General deployment support is best-effort; there
is no guaranteed response time or commercial support commitment.

## Security and responsible disclosure

Never post access tokens, private keys, server addresses that you consider
sensitive, personal data, or unredacted packet captures. See the security
reporting instructions in [SECURITY.md](SECURITY.md).

## Project status

The current release is an alpha TCP relay and SOCKS5 proxy, not a system-wide
VPN. Read the limitations in the README before deploying it. Production use is
not recommended until the project has passed its documented 1.0 release gates
and an independent security review.
