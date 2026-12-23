# SigmaOS-abs

Arch-style repo build orchestrator: scan PKGBUILD tree, extract pkgname/depends, topological build order with cycle detection

## Overview

`SigmaOS-abs` — Arch-style repo build orchestrator: scan PKGBUILD tree, extract pkgname/depends, topological build order with cycle detection. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-abs` provides Arch-style repo build orchestration used by Debian-track packaging flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-abs`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] abs topological build-order and PKGBUILD extraction verified against Debian `dpkg-source`/debuild semantics on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `dpkg-source`/debuild stable releases and backport safe build-orchestration semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every abs command vs. Debian build-tool reference behavior, with exit-code fidelity notes.
- Regression watch: run abs tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible build-order output for deterministic package-build fixtures.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
