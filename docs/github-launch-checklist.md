# GitHub public-launch and maintainer checklist

This checklist covers repository settings that cannot be changed by ordinary source-file commits. Complete it before announcing ABP publicly or treating the repository as a stable product.

## 1. Audit the complete repository before making it public

A public visibility change exposes the source tree, commit history, issues, pull requests, and release assets.

- [ ] Review every tracked file and every historical commit for API tokens, passwords, private keys, certificates containing secrets, .env files, personal data, and private endpoints.
- [ ] Run a history-aware secret scanner such as Gitleaks against a fresh clone; scanning the current working tree alone is not enough.
- [ ] If a secret was ever committed, revoke or rotate it first. Removing it from the latest commit does not make the old value safe.
- [ ] Check GitHub Actions logs, uploaded artifacts, and previous release assets for accidental secrets.
- [ ] Confirm the repository contains no proprietary code or third-party material that cannot be redistributed under Apache-2.0.
- [ ] Keep production private keys, access tokens, and user credentials out of the repository and all issue/PR attachments.

The source-code search performed during this maintenance pass did not find common GitHub PAT, AWS access-key, or Slack bot-token prefixes on the indexed default branch. This is not a complete history audit and does not replace the checks above.

## 2. Make the repository public (owner action)

In GitHub:

1. Open **Settings → General**.
2. Scroll to **Danger Zone**.
3. Select **Change repository visibility → Public**.
4. Read GitHub's warning carefully and confirm only after the full-history audit is complete.

Public repositories can use standard GitHub-hosted Actions runners without consuming the private-repository included compute allowance. The standard Linux x64/ARM64, Windows x64/ARM64, and macOS Intel/Apple Silicon runner labels used by this project are listed in the release workflow. See the [GitHub-hosted runner reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).

## 3. Enable branch rules for main

Open **Settings → Rules → Rulesets → New branch ruleset** (or the equivalent branch protection screen).

Recommended rules for main:

- [ ] Target the main branch.
- [ ] Require a pull request before merging.
- [ ] Require all applicable status checks to pass.
- [ ] Select the exact check names shown in the first successful public PR run. Current workflows produce Rust checks on Ubuntu/Windows/macOS, MSRV, Dependency Audit, Docker image build, the two Fuzz jobs, CodeQL, and Dependency Review.
- [ ] Block force pushes and branch deletion.
- [ ] Require linear history if the chosen merge method is squash/rebase.
- [ ] Do not require an approval count that makes a single-maintainer repository impossible to merge; add independent review as the maintainer team grows.

Do not select a status check by guessing its display name. Select the actual check-run names after a successful Actions run.

## 4. Turn on repository security features

Open **Settings → Code security and analysis**:

- [ ] Enable Dependabot alerts.
- [ ] Enable Dependabot security updates.
- [ ] Enable secret scanning and push protection when available for the repository.
- [ ] Enable private vulnerability reporting.
- [ ] Confirm CodeQL results appear in the Security tab after the CodeQL workflow runs.
- [ ] Review Dependency Review comments on pull requests.
- [ ] Review OpenSSF Scorecard results and address actionable supply-chain findings.

The repository includes CodeQL, Dependency Review, OpenSSF Scorecard, Dependabot, and parser fuzzing configuration. CodeQL and Dependency Review are intentionally gated to public repositories; a skipped workflow is not a passing scan.

## 5. Improve discoverability without misleading claims

In **Settings → General**, set a concise repository description such as:

> Experimental Rust networking protocol: TLS 1.3/TCP relay and allowlisted SOCKS5 proxy.

Suggested repository topics for the current implementation:

rust, networking, protocol, tls, socks5, proxy, open-source.

Avoid presenting ABP as a system-wide VPN until the TUN/TAP data plane and platform clients are implemented and tested.

- [ ] Keep the README, release notes, and project website consistent about the current alpha limitations.
- [ ] Enable Discussions when there is capacity to moderate questions and design discussions.
- [ ] Use Issues for actionable bugs and scoped engineering milestones.
- [ ] Review the help wanted issues and welcome external contributions.
- [ ] Ask users to star the project only after they have evaluated it; do not use star exchanges, bots, or purchased stars.

## 6. Release only after validation

- [ ] Wait for all required CI checks and bounded fuzz campaigns to complete successfully on the current PR head.
- [ ] Merge reviewed code through a pull request; do not bypass checks to get a green badge.
- [ ] Update the workspace Cargo version and CHANGELOG together before tagging a release.
- [ ] Create an annotated alpha tag (for example, v0.1.0-alpha.2) only after the version bump is committed.
- [ ] Verify all five release targets, checksums, and public artifact attestations.
- [ ] Keep the release marked prerelease while the project remains experimental.
- [ ] Do not publish a stable 1.0 release until the system data plane, credential lifecycle, platform clients, protocol conformance suite, and independent security assessment have passed the roadmap gates.

## Current blocker

The repository is currently private. The GitHub connection used for code and PR work cannot change repository visibility, account billing, or branch protection/ruleset settings. These are owner-level GitHub settings and must be completed by a repository owner in the GitHub web interface.
