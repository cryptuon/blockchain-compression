# Security Policy

## Reporting a vulnerability

blockchain-compression is pre-launch. Security findings are tracked in **public issues** on purpose, so that fixes and discussion stay visible.

1. **Default:** open an issue with the `security` label: https://github.com/cryptuon/blockchain-compression/issues/new
2. **If a finding must stay private** (for example, it affects a deployment someone else runs), use **[Report a vulnerability](https://github.com/cryptuon/blockchain-compression/security/advisories/new)** instead, or email **contact@cryptuon.com** with "SECURITY: blockchain-compression" in the subject.

Expect an initial acknowledgement within a few working days.

When reporting, please include:

- A description of the vulnerability and its potential impact
- Steps to reproduce, or a proof-of-concept where possible (for example, a crafted input to `decompress`)
- The affected version (or commit)
- Any mitigations or workarounds you've identified

## What counts

For a compression library the main risks are in decompression of untrusted input: panics, unbounded memory allocation (decompression bombs), and silent data corruption. Note that `PracticalMaxCompression` and `PatternEngine` are already known not to be lossless (issue #5); that is a tracked bug, not a new report.

## Coordinated disclosure

We'll work with you to understand the issue, assess severity, and prepare a fix. We ask that you:

- If you reported privately, give a reasonable window for a fix to land before disclosing it publicly
- Avoid testing against shared infrastructure, third-party services, or other users' data
- Don't use the vulnerability beyond what's needed to demonstrate it

Once a fix is shipped, we're happy to credit the reporter in the advisory and release notes unless they prefer to remain anonymous.

## Scope

This policy covers the source code in this repository. It does not cover third-party dependencies (please report those upstream first, for example to the `zstd` crate).

## Supported versions

Security fixes are applied to `main` and the most recent release on crates.io.

## Bounty

We don't operate a bug bounty program. Valid findings are credited.
