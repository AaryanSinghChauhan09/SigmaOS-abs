# SigmaOS-abs Component Wiki

Arch-style repo build orchestrator: scan PKGBUILD tree, extract pkgname/depends, topological build order with cycle detection

## Overview

SigmaOS-abs is a SigmaOS component. **Kind:** build-system · **Category:** packaging

**Provides:** `abs`, `pkgs`, `build`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Beta

**Test evidence:** unit tests in src/lib.rs

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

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

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
