# GitHub maintainer and public-launch checklist

This checklist covers repository settings and operational tasks that cannot all be enforced by source-file changes. The repository is already public; keep the following owner-level settings under review.

## 1. Source and history hygiene

- [ ] Review every tracked file and historical commit for API tokens, passwords, private keys, certificates containing secrets, .env files, personal data, and private endpoints.
- [ ] Run a history-aware secret scanner such as Gitleaks against a fresh clone; scanning the current working tree alone is not enough.
- [ ] If a secret was ever committed, revoke or rotate it first. Removing it from the latest commit does not make the old value safe.
- [ ] Check GitHub Actions logs, uploaded artifacts, and previous release assets for accidental secrets.
- [ ] Confirm the repository contains no proprietary code or third-party material that cannot be redistributed under Apache-2.0.
- [ ] Keep production private keys, access tokens, and user credentials out of the repository and all issue/PR attachments.

## 2. Protect the main branch

In GitHub, open **Settings → Rules → Rulesets** (or the equivalent branch protection settings).

- [ ] Target the `main` branch.
- [ ] Require a pull request before merging.
- [ ] Require applicable status checks to pass.
- [ ] Select the actual check-run names after each workflow has completed successfully; do not guess their display names.
- [ ] Block force pushes and branch deletion.
- [ ] Require linear history if the chosen merge method is squash/rebase.
- [ ] Avoid an approval requirement that makes a single-maintainer repository impossible to merge; add independent review as the maintainer team grows.

## 3. Review security features

Open **Settings → Code security and analysis** and verify availability for the account/repository plan:

- [ ] Enable Dependabot alerts and security updates.
- [ ] Enable secret scanning and push protection when available.
- [ ] Enable private vulnerability reporting.
- [ ] Confirm CodeQL results appear in the Security tab after the CodeQL workflow runs.
- [ ] Enable the Dependency Graph in repository settings, then create the Actions repository variable `DEPENDENCY_GRAPH_ENABLED=true` to activate the Dependency Review workflow. It intentionally stays skipped until both are configured.
- [ ] Review Dependency Review results on pull requests.
- [ ] Review OpenSSF Scorecard findings and address actionable supply-chain issues.
- [ ] Verify artifact attestations can be queried for each public release package.

The repository includes CodeQL, Dependency Review, OpenSSF Scorecard, Dependabot, release provenance attestations, and parser fuzzing configuration. A skipped workflow or a clean automated report is not a security certification.

## 4. Keep public claims accurate

Suggested repository description:

> Experimental Rust networking protocol: TLS 1.3/TCP relay and allowlisted SOCKS5 proxy.

Suggested topics for the current implementation:

`rust`, `networking`, `protocol`, `tls`, `socks5`, `proxy`, `open-source`.

- [ ] Keep the README, release notes, and project website consistent about alpha limitations.
- [ ] Enable Discussions only when there is capacity to moderate questions and design discussions.
- [ ] Use Issues for actionable bugs and scoped engineering milestones.
- [ ] Review help-wanted issues and welcome external contributions.
- [ ] Do not present ABP as a system-wide VPN until TUN/TAP routing and platform clients are implemented and tested.

## 5. Release only after validation

- [ ] Wait for all required CI checks and bounded fuzz campaigns to complete successfully on the current PR head.
- [ ] Merge reviewed code through a pull request; do not bypass checks to get a green badge.
- [ ] Update workspace Cargo version and CHANGELOG together before tagging.
- [ ] Create an annotated alpha tag only after the version bump is committed.
- [ ] Verify all five release targets, SHA-256 checksums, and artifact attestations.
- [ ] Keep releases marked prerelease while the project remains experimental.
- [ ] Do not publish a stable 1.0 release until system-wide networking, credential lifecycle, supported platform clients, protocol conformance, and independent security assessment pass the roadmap gates.
