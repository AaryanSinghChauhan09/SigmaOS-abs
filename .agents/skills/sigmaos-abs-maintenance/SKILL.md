---
name: sigmaos-abs-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-abs.
---

# SigmaOS-abs — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-abs` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-abs` |
| **Kebab** | `abs` |
| **Description** | Arch-style repo build orchestrator: scan PKGBUILD tree, extract pkgname/depends, topological build order with cycle detection |
| **Version** | 0.1.0 |
| **Kind** | build-system |
| **Category** | packaging |
| **Language** | unknown |
| **License** | GPL-3.0-or-later |
| **Tier** | Not declared in COMPONENT.toml |
| **Provides** | "abs", "pkgs", "build" |
| **Depends on** | None declared |

## 2. Current Status

- **Working State:** Implemented — see STATUS.md
- **Maturity:** Beta
- **Test Evidence:** unit tests in src/lib.rs
- **Next Milestone:** See STATUS.md §1 and wiki REMAINING_WORK.md backlog
- **CI Workflows:** ci.yml
- **Git State:** `main` @ 1444275; uncommitted changes present

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Component-Specific Rules
- Keep `COMPONENT.toml` truthful (`description`, `provides`, `depends_on`) and run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.
- Load the domain skill matching this component's area (see §7) and treat the gates in `STATUS.md` §4.1/§4.1a as the definition of done.
- On the Debian edition, prefer apt/dpkg semantics, `--dry-run`-first destructive ops, UEFI+BIOS coverage, and preseed parity; on the Arch track, pacman/libalpm equivalents.


### 3.3 Build & Test Commands

```sh
./tools-sigmaos.sh check
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| Open-source OS equivalent | Core functionality | See STATUS.md | No competitor gap analysis recorded | Complete gap analysis for this component |

## 5. Verification Gate (before any commit)

```sh
./tools-sigmaos.sh check
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-abs`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-abs-maintenance/SKILL.md
Load: skills/sigmaos-abs-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.
