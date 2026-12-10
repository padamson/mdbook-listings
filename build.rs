//! Makes `--version` name the build: the bare version for the release,
//! and the commit, marked `-dirty` for uncommitted edits, for anything
//! else. `build_id` decides the string; this reads git for it.

#[path = "build/build_id.rs"]
mod build_id;
#[path = "build/git_location.rs"]
mod git_location;

use build_id::Source;
use std::path::Path;
use std::process::{Command, Stdio};

fn main() {
    let version = env!("CARGO_PKG_VERSION");

    // A packaged copy (crates.io, an unpacked tarball) carries cargo's
    // `.cargo_vcs_info.json`. Other than that, only this crate's own
    // checkout (`.git` is a file in a worktree): git run from anywhere else
    // would walk up to whatever repository is around it, a home directory
    // under git or a project that vendors it, and report that one's HEAD.
    // It walks up past a `.git` that is not a repository too, which
    // `--show-cdup` shows by naming the way up.
    if Path::new(".cargo_vcs_info.json").exists() {
        watch_build_script();
        emit_version(version, &Source::Packaged);
        return;
    }
    if !Path::new(".git").exists()
        || git(&["rev-parse", "--show-cdup"]).is_some_and(|up| !up.is_empty())
    {
        // The sources, so the first edit after a `git init` looks again.
        watch_sources();
        emit_version(version, &Source::Unknown);
        return;
    }

    // Ahead of everything that can fail: a build that could not read git
    // has to run again once it can, to name its commit.
    watch_refs(version);
    watch_sources();

    let (Some(head), Some(sha)) = (
        git(&["rev-parse", "HEAD"]),
        git(&["rev-parse", "--short", "HEAD"]),
    ) else {
        println!(
            "cargo:warning=git could not read HEAD in this checkout; --version says the commit is unknown"
        );
        emit_version(version, &Source::Unknown);
        return;
    };

    // `--no-optional-locks`: a build must not take the index lock from a
    // git command the user is running. Untracked files count, so staging a
    // new one, which changes no watched path, does not change the answer.
    let mut status = vec![
        "--no-optional-locks",
        "status",
        "--porcelain",
        "--untracked-files=normal",
        "--",
    ];
    status.extend(build_id::SOURCES);
    let dirty = match git(&status) {
        Some(changes) => !changes.is_empty(),
        // Not knowing is not clean: a clean mark could pass for the release.
        None => {
            println!(
                "cargo:warning=git could not compare the sources with HEAD; --version marks the build -dirty"
            );
            true
        }
    };

    // `for-each-ref`, not `git tag`: with `column.ui=always`, `git tag`
    // prints several tags to a line even into a pipe.
    //
    // A failed query is not "no tags": on the release commit it would print
    // a sha. Keep the sha, which cannot pass for a release, and say so.
    let tags = git(&[
        "for-each-ref",
        "--points-at",
        "HEAD",
        "--format=%(refname)",
        "refs/tags",
    ])
    .unwrap_or_else(|| {
        println!("cargo:warning=git could not list the tags at HEAD; --version names the commit");
        String::new()
    });
    let origin = local_origin_refs();
    let refs: Vec<&str> = tags
        .lines()
        .chain(build_id::refs_at(&origin, &head))
        .collect();
    emit_version(
        version,
        &Source::Commit {
            sha: &sha,
            dirty,
            refs: &refs,
        },
    );
}

fn emit_version(version: &str, source: &Source) {
    println!(
        "cargo:rustc-env=CRATE_VERSION_WITH_BUILD={}",
        build_id::build_id(version, source)
    );
}

/// With no `rerun-if-changed` at all, cargo re-runs the script whenever
/// any file in the package changes.
fn watch_build_script() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build");
}

fn watch_sources() {
    for source in build_id::SOURCES
        .iter()
        .filter(|path| Path::new(path).exists())
    {
        println!("cargo:rerun-if-changed={source}");
    }
}

/// The refs of `origin`, as `git ls-remote` lists them, in cargo's
/// checkout of a git dependency (marked by `.cargo-ok`). cargo clones it
/// from its own copy on this machine, which holds the tag it was asked for;
/// the checkout does not. Empty anywhere else, where `origin` may be a
/// network call away.
fn local_origin_refs() -> String {
    if !Path::new(".cargo-ok").exists() {
        return String::new();
    }
    git(&["remote", "get-url", "origin"])
        .and_then(|url| git(&["ls-remote", &url]))
        .unwrap_or_default()
}

/// Re-run when the answer can have changed: a checkout (HEAD), a commit on
/// the checked-out branch, the release tag arriving or going, and a repack
/// (`packed-refs`, or `reftable` in a repo that uses that format). Which
/// paths stand for those is `build_id::ref_watches`'s decision.
fn watch_refs(version: &str) {
    // Empty on a detached HEAD, where a commit rewrites HEAD itself.
    let branch = git(&["symbolic-ref", "-q", "HEAD"]).unwrap_or_default();
    let query = build_id::ref_query(version, &branch);
    let query: Vec<&str> = query.iter().map(String::as_str).collect();
    let resolved = git(&query).unwrap_or_default();
    let resolved: Vec<&str> = resolved.lines().collect();
    match build_id::ref_watches(&resolved, |path| Path::new(path).exists()) {
        Some(paths) => {
            for path in paths {
                println!("cargo:rerun-if-changed={path}");
            }
        }
        // git cannot run here at all (not on PATH, or it refuses the
        // checkout), so the build says the commit is unknown, which cannot
        // pass for the release. Watching PATH and the paths that can be
        // named without git tries again when git may have appeared and at
        // the next checkout or commit, without recompiling the crate on
        // every build.
        None => {
            for path in build_id::unread_watches(|path| Path::new(path).exists()) {
                println!("cargo:rerun-if-changed={path}");
            }
            println!("cargo:rerun-if-env-changed=PATH");
        }
    }
}

/// Trimmed stdout of a git command that succeeded, empty when it printed
/// nothing; `None` when it failed.
fn git(args: &[&str]) -> Option<String> {
    let mut git = Command::new("git");
    git_location::clear_git_location(&mut git);
    let out = git
        .args(args)
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(String::from_utf8(out.stdout).ok()?.trim().to_string())
}
