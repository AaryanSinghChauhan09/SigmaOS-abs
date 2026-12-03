//! SigmaOS-abs CLI — scan a PKGBUILD tree and orchestrate repo builds.
//!
//! Usage:
//!   sigmaos-abs <repo-root> [--repo-dir <dir>] [--extra-makepkg-args "..."]
//!                 [--script] [--json]
//!
//! By default prints the dependency-ordered build plan. With `--script`
//! emits a runnable shell script (makepkg + repo-add per package, in
//! topological order). With `--repo-dir`, `--script` output also runs
//! `repo-add` for each built package.

use sigmaos_abs::{plan_repo, AbsError};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str =
    "usage: sigmaos-abs <repo-root> [--repo-dir <dir>] [--extra-args <args>] [--script] [--json]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sigmaos-abs: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut root: Option<String> = None;
    let mut repo_dir: Option<String> = None;
    let mut extra_args: Vec<String> = Vec::new();
    let mut script = false;
    let mut json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo-dir" => {
                i += 1;
                repo_dir = Some(args.get(i).ok_or(USAGE)?.clone());
            }
            "--extra-args" => {
                i += 1;
                extra_args = args
                    .get(i)
                    .ok_or(USAGE)?
                    .split_whitespace()
                    .map(String::from)
                    .collect();
            }
            "--script" => script = true,
            "--json" => json = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            a if a.starts_with('-') => return Err(USAGE.into()),
            a => {
                if root.is_some() {
                    return Err(USAGE.into());
                }
                root = Some(a.to_string());
            }
        }
        i += 1;
    }

    let root = root.ok_or(USAGE)?;
    let plan = plan_repo(Path::new(&root)).map_err(|e: AbsError| e.to_string())?;

    if json {
        #[derive(serde::Serialize)]
        struct Unit<'a> {
            pkgname: &'a str,
            dir: String,
            repo_deps: &'a [String],
        }
        let units: Vec<Unit<'_>> = plan
            .order
            .iter()
            .map(|u| Unit {
                pkgname: &u.pkgname,
                dir: u.dir.display().to_string(),
                repo_deps: &u.repo_deps,
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&units).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    if script {
        let extra: Vec<&str> = extra_args.iter().map(String::as_str).collect();
        let dir = repo_dir.as_deref().unwrap_or("/var/lib/sigmaos/repo");
        print!("{}", plan.render_build_script(Path::new(dir), &extra));
        return Ok(());
    }

    let _ = (repo_dir, extra_args);
    println!("{} package(s) in build order:", plan.order.len());
    for (i, u) in plan.order.iter().enumerate() {
        if u.repo_deps.is_empty() {
            println!("  {}. {} — {}", i + 1, u.pkgname, u.dir.display());
        } else {
            println!(
                "  {}. {} — {} (after: {})",
                i + 1,
                u.pkgname,
                u.dir.display(),
                u.repo_deps.join(", ")
            );
        }
    }
    println!("\nuse --script [--repo-dir <dir>] to emit a runnable build script");
    Ok(())
}
