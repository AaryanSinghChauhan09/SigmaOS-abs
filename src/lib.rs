//! SigmaOS-abs — Arch-style repository build orchestrator.
//!
//! Scans a tree of `PKGBUILD` files, extracts package metadata
//! (pkgname, pkgbase, depends, makedepends, checkdepends), resolves
//! intra-repo dependencies, and produces a deterministic topological
//! build order with cycle detection — the same role a build system
//! plays for a package repository.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// Errors from repository scanning and planning.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AbsError {
    #[error("io error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("PKGBUILD at {path} has no pkgname")]
    MissingPkgname { path: PathBuf },
    #[error("duplicate pkgname '{0}' defined in multiple PKGBUILDs")]
    DuplicatePkgname(String),
    #[error("dependency cycle detected: {0}")]
    DependencyCycle(String),
    #[error("PKGBUILD parse error at {path}: {reason}")]
    Parse { path: PathBuf, reason: String },
}

impl AbsError {
    fn io(path: &Path, source: std::io::Error) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            source,
        }
    }
}

/// Parsed metadata from a single PKGBUILD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pkgbuild {
    /// Directory containing the PKGBUILD (repo-relative or absolute).
    pub dir: PathBuf,
    pub pkgname: String,
    /// pkgbase — split packages share one PKGBUILD; defaults to pkgname.
    pub pkgbase: String,
    pub version: String,
    pub depends: Vec<String>,
    pub makedepends: Vec<String>,
    pub checkdepends: Vec<String>,
}

impl Pkgbuild {
    /// Dependencies that can be satisfied by other packages in the repo.
    pub fn repo_dep_names(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for d in self
            .depends
            .iter()
            .chain(self.makedepends.iter())
            .chain(self.checkdepends.iter())
        {
            // Strip version constraints: "foo>=1.2" -> "foo"
            let name = d
                .split(['>', '<', '=', '~', ' '])
                .next()
                .unwrap_or("")
                .trim();
            if !name.is_empty() {
                out.insert(name.to_string());
            }
        }
        out
    }
}

/// A unit of build work.
#[derive(Debug, Clone)]
pub struct BuildUnit {
    pub pkgname: String,
    pub dir: PathBuf,
    /// Intra-repo dependencies that must build first.
    pub repo_deps: Vec<String>,
}

/// Result of planning a repository build.
#[derive(Debug, Clone)]
pub struct BuildPlan {
    /// Topologically ordered units — deps always precede dependents.
    pub order: Vec<BuildUnit>,
    /// Packages whose deps are all external (no intra-repo deps).
    pub roots: Vec<String>,
}

/// Scan `root` recursively for PKGBUILD files and parse metadata.
pub fn scan_repo(root: &Path) -> Result<Vec<Pkgbuild>, AbsError> {
    let mut found = Vec::new();
    scan_dir(root, root, &mut found)?;
    found.sort_by(|a, b| a.pkgname.cmp(&b.pkgname));
    Ok(found)
}

fn scan_dir(root: &Path, dir: &Path, out: &mut Vec<Pkgbuild>) -> Result<(), AbsError> {
    let entries = fs::read_dir(dir).map_err(|e| AbsError::io(dir, e))?;
    for entry in entries {
        let entry = entry.map_err(|e| AbsError::io(dir, e))?;
        let path = entry.path();
        let ft = entry.file_type().map_err(|e| AbsError::io(&path, e))?;
        if ft.is_dir() {
            // Skip VCS/build-output dirs.
            let name = entry.file_name();
            if matches!(name.to_str(), Some(".git") | Some("src") | Some("pkg")) {
                continue;
            }
            scan_dir(root, &path, out)?;
        } else if ft.is_file() && entry.file_name() == "PKGBUILD" {
            let text = fs::read_to_string(&path).map_err(|e| AbsError::io(&path, e))?;
            let pkg = parse_pkgbuild(&path, &text)?;
            out.push(pkg);
        }
    }
    let _ = root;
    Ok(())
}

/// Extract pkgname/pkgbase/version/depends arrays from PKGBUILD text.
/// Handles `key=value`, `key=(a b c)`, and single-quoted values.
pub fn parse_pkgbuild(path: &Path, text: &str) -> Result<Pkgbuild, AbsError> {
    let dir = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let pkgname = extract_scalar(text, "pkgname").ok_or_else(|| AbsError::MissingPkgname {
        path: path.to_path_buf(),
    })?;
    let pkgbase = extract_scalar(text, "pkgbase").unwrap_or_else(|| pkgname.clone());
    let version = extract_scalar(text, "pkgver")
        .or_else(|| extract_scalar(text, "epoch").map(|_| String::new()))
        .unwrap_or_default();
    let depends = extract_array(text, "depends");
    let makedepends = extract_array(text, "makedepends");
    let checkdepends = extract_array(text, "checkdepends");

    Ok(Pkgbuild {
        dir,
        pkgname,
        pkgbase,
        version,
        depends,
        makedepends,
        checkdepends,
    })
}

fn extract_scalar(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix(key) {
            if let Some(v) = rest.trim_start().strip_prefix('=') {
                let v = v.trim().trim_matches(|c| c == '\'' || c == '"');
                if !v.is_empty() && !v.starts_with('(') {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

fn extract_array(text: &str, key: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut collecting = false;
    let mut buf = String::new();
    for line in text.lines() {
        let line = line.trim();
        if !collecting {
            if let Some(rest) = line.strip_prefix(key) {
                if let Some(v) = rest.trim_start().strip_prefix('=') {
                    let v = v.trim();
                    if let Some(inner) = v.strip_prefix('(') {
                        collecting = true;
                        buf.push_str(inner);
                        if v.contains(')') {
                            collecting = false;
                            flush_array(&mut out, &buf);
                            buf.clear();
                        }
                        continue;
                    }
                }
            }
        } else {
            buf.push(' ');
            buf.push_str(line);
            if line.contains(')') {
                collecting = false;
                flush_array(&mut out, &buf);
                buf.clear();
            }
        }
    }
    out
}

fn flush_array(out: &mut Vec<String>, buf: &str) {
    let inner = buf.split(')').next().unwrap_or(buf);
    for tok in inner.split_whitespace() {
        let t = tok.trim_matches(|c| c == '\'' || c == '"' || c == '(' || c == ')');
        if !t.is_empty() {
            out.push(t.to_string());
        }
    }
}

/// Build a deterministic topological order over a set of PKGBUILDs.
/// Intra-repo deps are edges; external deps are ignored.
pub fn build_order(pkgs: &[Pkgbuild]) -> Result<BuildPlan, AbsError> {
    let names: BTreeSet<String> = pkgs.iter().map(|p| p.pkgname.clone()).collect();
    let mut units: BTreeMap<String, BuildUnit> = BTreeMap::new();
    for p in pkgs {
        if units.contains_key(&p.pkgname) {
            return Err(AbsError::DuplicatePkgname(p.pkgname.clone()));
        }
        let repo_deps: Vec<String> = p
            .repo_dep_names()
            .into_iter()
            .filter(|d| names.contains(d) && *d != p.pkgname)
            .collect();
        units.insert(
            p.pkgname.clone(),
            BuildUnit {
                pkgname: p.pkgname.clone(),
                dir: p.dir.clone(),
                repo_deps,
            },
        );
    }

    // Kahn's algorithm with lexicographic tie-break for determinism.
    let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
    let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, u) in &units {
        indegree.insert(name.clone(), u.repo_deps.len());
        for d in &u.repo_deps {
            dependents.entry(d.clone()).or_default().push(name.clone());
        }
    }

    let mut ready: BTreeSet<String> = indegree
        .iter()
        .filter(|(_, &d)| d == 0)
        .map(|(n, _)| n.clone())
        .collect();
    let mut order = Vec::new();
    while let Some(name) = ready.iter().next().cloned() {
        ready.remove(&name);
        order.push(units.remove(&name).unwrap());
        if let Some(deps) = dependents.get(&name) {
            for dep in deps {
                if let Some(d) = indegree.get_mut(dep) {
                    *d -= 1;
                    if *d == 0 {
                        ready.insert(dep.clone());
                    }
                }
            }
        }
    }

    if !units.is_empty() {
        let cycle: Vec<String> = units.keys().cloned().collect();
        return Err(AbsError::DependencyCycle(cycle.join(" -> ")));
    }

    let roots = order
        .iter()
        .filter(|u| u.repo_deps.is_empty())
        .map(|u| u.pkgname.clone())
        .collect();

    Ok(BuildPlan { order, roots })
}

/// Convenience: scan a repo root and return its build plan.
pub fn plan_repo(root: &Path) -> Result<BuildPlan, AbsError> {
    let pkgs = scan_repo(root)?;
    build_order(&pkgs)
}

impl BuildPlan {
    /// Render the `makepkg` invocation for one build unit.
    ///
    /// Mirrors abs: each package builds in its own directory with
    /// `--syncdeps --noconfirm` so repo deps resolve from the configured
    /// pacman repos.
    pub fn makepkg_command(&self, unit: &BuildUnit, extra_args: &[&str]) -> String {
        let mut cmd = String::from("sigmaos-makepkg -si --noconfirm");
        for a in extra_args {
            cmd.push(' ');
            cmd.push_str(a);
        }
        format!("cd {} && {}", shell_quote(&unit.dir), cmd)
    }

    /// Ordered list of per-unit makepkg commands.
    pub fn makepkg_commands(&self, extra_args: &[&str]) -> Vec<String> {
        self.order
            .iter()
            .map(|u| self.makepkg_command(u, extra_args))
            .collect()
    }

    /// Render a runnable shell script that builds the whole repo in
    /// dependency order and then adds artifacts to `repo_dir` via
    /// `repo-add` (the Arch devtools workflow).
    pub fn render_build_script(&self, repo_dir: &Path, extra_args: &[&str]) -> String {
        let mut s = String::from("#!/bin/sh\nset -eu\n\n");
        for unit in &self.order {
            s.push_str(&self.makepkg_command(unit, extra_args));
            s.push('\n');
            // repo-add runs per package dir, matching abs behavior.
            s.push_str(&format!(
                "sigmaos-repo-add {} {}/*.pkg.tar.*\n\n",
                shell_quote(repo_dir),
                shell_quote(&unit.dir)
            ));
        }
        s
    }
}

/// Single-quote a path for POSIX sh.
fn shell_quote(p: &Path) -> String {
    format!("'{}'", p.display().to_string().replace('\'', "'\\''"))
}

impl fmt::Display for BuildUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.pkgname, self.dir.display())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_pkgbuild(dir: &Path, name: &str, body: &str) {
        fs::create_dir_all(dir).unwrap();
        let mut f = fs::File::create(dir.join("PKGBUILD")).unwrap();
        write!(f, "{body}").unwrap();
        let _ = name;
    }

    #[test]
    fn parse_scalar_and_arrays() {
        // Arrange
        let text = r#"
pkgname=foo
pkgbase=foo-base
pkgver=1.2.3
depends=(bar 'baz>=2.0' qux)
makedepends=(cmake)
checkdepends=()
"#;
        let dir = Path::new("/tmp/x");
        let path = dir.join("PKGBUILD");
        // Act
        let p = parse_pkgbuild(&path, text).unwrap();
        // Assert
        assert_eq!(p.pkgname, "foo");
        assert_eq!(p.pkgbase, "foo-base");
        assert_eq!(p.version, "1.2.3");
        assert_eq!(p.depends, vec!["bar", "baz>=2.0", "qux"]);
        assert_eq!(p.makedepends, vec!["cmake"]);
        assert!(p.checkdepends.is_empty());
    }

    #[test]
    fn repo_dep_names_strips_versions() {
        // Arrange
        let p = Pkgbuild {
            dir: PathBuf::new(),
            pkgname: "a".into(),
            pkgbase: "a".into(),
            version: String::new(),
            depends: vec!["b>=1.0".into(), "c<2".into(), "d".into()],
            makedepends: vec![],
            checkdepends: vec![],
        };
        // Act
        let deps = p.repo_dep_names();
        // Assert
        assert!(deps.contains("b") && deps.contains("c") && deps.contains("d"));
        assert!(!deps.contains("b>=1.0"));
    }

    #[test]
    fn topological_order_respects_deps() {
        // Arrange
        let pkgs = vec![
            Pkgbuild {
                dir: PathBuf::from("b"),
                pkgname: "b".into(),
                pkgbase: "b".into(),
                version: String::new(),
                depends: vec!["a".into()],
                makedepends: vec![],
                checkdepends: vec![],
            },
            Pkgbuild {
                dir: PathBuf::from("a"),
                pkgname: "a".into(),
                pkgbase: "a".into(),
                version: String::new(),
                depends: vec![],
                makedepends: vec![],
                checkdepends: vec![],
            },
        ];
        // Act
        let plan = build_order(&pkgs).unwrap();
        // Assert
        let names: Vec<_> = plan.order.iter().map(|u| u.pkgname.as_str()).collect();
        assert_eq!(names, vec!["a", "b"]);
        assert_eq!(plan.roots, vec!["a"]);
    }

    #[test]
    fn cycle_is_detected() {
        // Arrange
        let mk = |n: &str, dep: &str| Pkgbuild {
            dir: PathBuf::new(),
            pkgname: n.into(),
            pkgbase: n.into(),
            version: String::new(),
            depends: vec![dep.into()],
            makedepends: vec![],
            checkdepends: vec![],
        };
        let pkgs = vec![mk("x", "y"), mk("y", "x")];
        // Act
        let err = build_order(&pkgs).unwrap_err();
        // Assert
        assert!(matches!(err, AbsError::DependencyCycle(_)));
    }

    #[test]
    fn duplicate_pkgname_rejected() {
        // Arrange
        let mk = || Pkgbuild {
            dir: PathBuf::new(),
            pkgname: "dup".into(),
            pkgbase: "dup".into(),
            version: String::new(),
            depends: vec![],
            makedepends: vec![],
            checkdepends: vec![],
        };
        // Act & Assert
        assert!(matches!(
            build_order(&[mk(), mk()]),
            Err(AbsError::DuplicatePkgname(_))
        ));
    }

    #[test]
    fn scan_repo_finds_pkgbuilds() {
        // Arrange
        let tmp = std::env::temp_dir().join(format!("abs-test-{}", std::process::id()));
        write_pkgbuild(&tmp.join("core/a"), "a", "pkgname=a\npkgver=1.0\n");
        write_pkgbuild(
            &tmp.join("extra/b"),
            "b",
            "pkgname=b\npkgver=2.0\ndepends=(a)\n",
        );
        // Act
        let plan = plan_repo(&tmp).unwrap();
        // Assert
        let names: Vec<_> = plan.order.iter().map(|u| u.pkgname.as_str()).collect();
        assert_eq!(names, vec!["a", "b"]);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn missing_pkgname_is_error() {
        // Arrange
        let path = Path::new("/tmp/x/PKGBUILD");
        // Act & Assert
        assert!(matches!(
            parse_pkgbuild(path, "pkgver=1.0\n"),
            Err(AbsError::MissingPkgname { .. })
        ));
    }

    #[test]
    fn external_deps_ignored_in_order() {
        // Arrange
        let p = Pkgbuild {
            dir: PathBuf::new(),
            pkgname: "solo".into(),
            pkgbase: "solo".into(),
            version: String::new(),
            depends: vec!["not-in-repo".into(), "glibc".into()],
            makedepends: vec![],
            checkdepends: vec![],
        };
        // Act
        let plan = build_order(&[p]).unwrap();
        // Assert
        assert_eq!(plan.order.len(), 1);
        assert!(plan.order[0].repo_deps.is_empty());
        assert_eq!(plan.roots, vec!["solo"]);
    }

    #[test]
    fn makepkg_commands_follow_order() {
        // Arrange
        let a = Pkgbuild {
            dir: PathBuf::from("/repo/a"),
            pkgname: "a".into(),
            pkgbase: "a".into(),
            version: String::new(),
            depends: vec![],
            makedepends: vec![],
            checkdepends: vec![],
        };
        let b = Pkgbuild {
            dir: PathBuf::from("/repo/b"),
            pkgname: "b".into(),
            pkgbase: "b".into(),
            version: String::new(),
            depends: vec!["a".into()],
            makedepends: vec![],
            checkdepends: vec![],
        };
        let plan = build_order(&[b, a]).unwrap();
        // Act
        let cmds = plan.makepkg_commands(&[]);
        // Assert
        assert_eq!(cmds.len(), 2);
        assert!(cmds[0].contains("/repo/a"));
        assert!(cmds[1].contains("/repo/b"));
        assert!(cmds[0].contains("sigmaos-makepkg -si --noconfirm"));
    }

    #[test]
    fn render_build_script_has_repo_add_per_package() {
        // Arrange
        let a = Pkgbuild {
            dir: PathBuf::from("/repo/a b"),
            pkgname: "a".into(),
            pkgbase: "a".into(),
            version: String::new(),
            depends: vec![],
            makedepends: vec![],
            checkdepends: vec![],
        };
        let plan = build_order(&[a]).unwrap();
        // Act
        let script = plan.render_build_script(Path::new("/srv/repo"), &[]);
        // Assert
        assert!(script.starts_with("#!/bin/sh\nset -eu"));
        assert!(script.contains("sigmaos-repo-add '/srv/repo' '/repo/a b'/*.pkg.tar.*"));
        // Path with space is single-quoted.
        assert!(script.contains("'/repo/a b'"));
    }
}
