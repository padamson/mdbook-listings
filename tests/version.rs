//! What `--version` prints: the decision `build.rs` makes from what git
//! reports, unit-tested without git, and the built binary checked against
//! git itself.

#[path = "../build/build_id.rs"]
mod build_id;
#[path = "../build/git_location.rs"]
mod git_location;

mod common;

use build_id::{SOURCES, Source, build_id, ref_query, ref_watches, refs_at, unread_watches};
use common::mdbook_listings;
use std::path::Path;
use std::process::Command;

/// What a clean tree at a commit with `refs` pointing at it prints.
fn at(refs: &[&str]) -> String {
    build_id(
        "0.1.0",
        &Source::Commit {
            sha: "abc1234",
            dirty: false,
            refs,
        },
    )
}

#[test]
fn a_packaged_copy_prints_the_bare_version() {
    assert_eq!(build_id("0.1.0", &Source::Packaged), "0.1.0");
}

#[test]
fn a_tree_with_no_readable_commit_says_the_commit_is_unknown() {
    assert_eq!(
        build_id("0.1.0", &Source::Unknown),
        "0.1.0 (commit unknown)"
    );
}

#[test]
fn a_commit_off_any_tag_prints_its_sha() {
    assert_eq!(at(&[]), "0.1.0 (abc1234)");
}

#[test]
fn the_release_tag_prints_the_bare_version() {
    assert_eq!(at(&["refs/tags/v0.1.0"]), "0.1.0");
}

// `git describe --exact-match` reports one tag and prefers an annotated
// one, so a lightweight release tag beside it was missed.
#[test]
fn the_release_tag_among_others_prints_the_bare_version() {
    assert_eq!(at(&["refs/tags/latest", "refs/tags/v0.1.0"]), "0.1.0");
}

// `cargo install --git <url> --tag v0.1.0` builds a checkout with no tags;
// cargo's own copy of the repository holds the tag, under this name.
#[test]
fn the_release_tag_in_cargos_copy_prints_the_bare_version() {
    assert_eq!(at(&["refs/remotes/origin/tags/v0.1.0"]), "0.1.0");
}

#[test]
fn a_tag_for_another_version_still_prints_the_sha() {
    assert_eq!(at(&["refs/tags/v0.0.9"]), "0.1.0 (abc1234)");
}

// The release tag matches whole, so a `starts_with` check fails here.
#[test]
fn a_pre_release_tag_still_prints_the_sha() {
    assert_eq!(at(&["refs/tags/v0.1.0-rc.1"]), "0.1.0 (abc1234)");
}

#[test]
fn a_branch_named_like_the_release_still_prints_the_sha() {
    assert_eq!(
        at(&[
            "refs/heads/v0.1.0",
            "refs/remotes/origin/v0.1.0",
            "refs/heads/tags/v0.1.0",
            "refs/remotes/origin/release/tags/v0.1.0",
        ]),
        "0.1.0 (abc1234)"
    );
}

#[test]
fn edits_to_the_release_commit_print_the_sha_marked_dirty() {
    assert_eq!(
        build_id(
            "0.1.0",
            &Source::Commit {
                sha: "abc1234",
                dirty: true,
                refs: &["refs/tags/v0.1.0"],
            }
        ),
        "0.1.0 (abc1234-dirty)"
    );
}

#[test]
fn the_refs_at_head_include_an_annotated_tag_through_its_peeled_line() {
    let head = "1111111111111111111111111111111111111111";
    let listing = format!(
        "{head}\tHEAD\n\
         2222222222222222222222222222222222222222\trefs/remotes/origin/tags/v0.1.0\n\
         {head}\trefs/remotes/origin/tags/v0.1.0^{{}}\n\
         {head}\trefs/tags/light\n\
         3333333333333333333333333333333333333333\trefs/tags/v0.0.9"
    );
    assert_eq!(
        refs_at(&listing, head),
        ["HEAD", "refs/remotes/origin/tags/v0.1.0", "refs/tags/light"]
    );
}

#[test]
fn the_ref_query_asks_for_the_release_tag_and_the_branch() {
    assert_eq!(
        ref_query("0.1.0", "refs/heads/main"),
        [
            "rev-parse",
            "--git-common-dir",
            "--git-path",
            "HEAD",
            "--git-path",
            "packed-refs",
            "--git-path",
            "reftable",
            "--git-path",
            "refs/heads",
            "--git-path",
            "refs/tags",
            "--git-path",
            "index",
            "--git-path",
            "info/exclude",
            "--git-path",
            "refs/tags/v0.1.0",
            "--git-path",
            "refs/heads/main",
        ]
    );
}

#[test]
fn a_detached_head_asks_for_no_branch() {
    let query = ref_query("0.1.0", "");
    assert_eq!(query.last().map(String::as_str), Some("refs/tags/v0.1.0"));
}

/// git's answer to [`ref_query`] for a repository at `.git`, with HEAD on
/// `main` unless `detached`.
fn resolved(detached: bool) -> Vec<&'static str> {
    let mut lines = vec![
        ".git",
        ".git/HEAD",
        ".git/packed-refs",
        ".git/reftable",
        ".git/refs/heads",
        ".git/refs/tags",
        ".git/index",
        ".git/info/exclude",
        ".git/refs/tags/v0.1.0",
    ];
    if !detached {
        lines.push(".git/refs/heads/main");
    }
    lines
}

fn watches(resolved: &[&str], existing: &[&str]) -> Vec<String> {
    ref_watches(resolved, |path| existing.contains(&path)).expect("a full answer")
}

#[test]
fn the_loose_release_tag_and_branch_are_watched_as_their_own_files() {
    let existing = [
        ".git/HEAD",
        ".git/packed-refs",
        ".git/refs/heads",
        ".git/refs/tags",
        ".git/refs/tags/v0.1.0",
        ".git/refs/heads/main",
    ];
    assert_eq!(
        watches(&resolved(false), &existing),
        [
            ".git/HEAD",
            ".git/packed-refs",
            ".git/refs/heads/main",
            ".git/refs/tags/v0.1.0",
        ]
    );
}

// Before the release tag is made, and once `git gc` packs the branch, the
// file that changes has no path yet: its directory is what gets written.
#[test]
fn an_absent_tag_or_packed_branch_is_watched_through_its_directory() {
    let existing = [
        ".git/HEAD",
        ".git/packed-refs",
        ".git/refs/heads",
        ".git/refs/tags",
    ];
    assert_eq!(
        watches(&resolved(false), &existing),
        [
            ".git/HEAD",
            ".git/packed-refs",
            ".git/refs/heads",
            ".git/refs/tags",
        ]
    );
}

#[test]
fn a_detached_head_watches_no_branch() {
    let existing = [".git/HEAD", ".git/refs/heads", ".git/refs/tags"];
    assert_eq!(
        watches(&resolved(true), &existing),
        [".git/HEAD", ".git/refs/tags"]
    );
}

// A reftable repository keeps its refs in `reftable/`, and a linked
// worktree's branches and tags are in the common directory's stack.
#[test]
fn a_reftable_repository_watches_both_stacks() {
    let mut answer = resolved(false);
    answer[0] = ".git-common";
    answer[3] = ".git/worktrees/wt/reftable";
    let existing = [
        ".git/HEAD",
        ".git/worktrees/wt/reftable",
        ".git-common/reftable",
    ];
    assert_eq!(
        watches(&answer, &existing),
        [
            ".git-common/reftable",
            ".git/HEAD",
            ".git/worktrees/wt/reftable",
        ]
    );
}

// Staging, unstaging, and an ignore rule change what `git status` says of
// the sources without touching one.
#[test]
fn the_index_and_the_local_ignore_rules_are_watched() {
    let existing = [".git/HEAD", ".git/index", ".git/info/exclude"];
    assert_eq!(
        watches(&resolved(true), &existing),
        [".git/HEAD", ".git/index", ".git/info/exclude"]
    );
}

#[test]
fn a_checkout_git_refused_watches_where_a_commit_is_written() {
    let existing = [
        ".git/HEAD",
        ".git/packed-refs",
        ".git/refs/heads",
        ".git/refs/tags",
    ];
    assert_eq!(
        unread_watches(|path| existing.contains(&path)),
        [
            ".git/HEAD",
            ".git/packed-refs",
            ".git/refs/heads",
            ".git/refs/tags",
        ]
    );
}

// A linked worktree's `.git` is a file naming its directory, which only
// git can resolve.
#[test]
fn a_worktree_git_refused_watches_its_dot_git_file() {
    assert_eq!(unread_watches(|path| path == ".git"), [".git"]);
}

// Outside a worktree, a reftable repository's own stack and the common
// directory's are one path.
#[test]
fn one_reftable_stack_is_watched_once() {
    let existing = [".git/HEAD", ".git/reftable"];
    assert_eq!(
        watches(&resolved(true), &existing),
        [".git/HEAD", ".git/reftable"]
    );
}

#[test]
fn a_short_answer_means_git_did_not_run() {
    assert_eq!(ref_watches(&[], |_| true), None);
    assert_eq!(ref_watches(&resolved(true)[..8], |_| true), None);
}

// An input left out of SOURCES can be edited at the release tag and still
// print the bare version. The CSS and JS the binary embeds sit outside
// `src`, so every `include_str!` path has to fall under an entry.
#[test]
fn every_file_the_binary_embeds_is_a_source() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pattern = regex::Regex::new(r#"include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)"#).unwrap();
    let any_include = regex::Regex::new(r"\binclude(?:_str|_bytes)?!\s*\(").unwrap();
    let mut embedded = Vec::new();
    for entry in walk(&manifest_dir.join("src")) {
        let text = std::fs::read_to_string(&entry).unwrap();
        // A form the pattern cannot read (`include!`, a raw string, a
        // `concat!` path) would otherwise go unchecked.
        assert_eq!(
            any_include.find_iter(&text).count(),
            pattern.captures_iter(&text).count(),
            "{} has an include this test cannot read",
            entry.display()
        );
        for capture in pattern.captures_iter(&text) {
            let path = entry.parent().unwrap().join(&capture[1]);
            embedded.push(
                path.canonicalize()
                    .unwrap_or_else(|e| panic!("{} embeds {}: {e}", entry.display(), &capture[1])),
            );
        }
    }
    let sources: Vec<_> = SOURCES
        .iter()
        .filter_map(|source| manifest_dir.join(source).canonicalize().ok())
        .collect();

    let outside: Vec<_> = embedded
        .iter()
        .filter(|path| !sources.iter().any(|source| path.starts_with(source)))
        .collect();

    assert!(
        !embedded.is_empty() && outside.is_empty(),
        "embedded {embedded:?}; not under any of SOURCES: {outside:?}"
    );
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
    files
}

/// `--version` has to tell a build from `main` from the last release, or
/// "rebuild from `main` to get the fix" is advice a consumer can't verify.
/// git is the oracle, asked here and not through `build.rs`.
#[test]
fn version_is_bare_exactly_when_the_tree_is_the_clean_release() {
    let text = version_output();
    let bare = concat!("mdbook-listings ", env!("CARGO_PKG_VERSION"));
    let id = text
        .strip_prefix(bare)
        .unwrap_or_else(|| panic!("`{text}` must start with `{bare}`"));

    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    if manifest_dir.join(".cargo_vcs_info.json").exists() {
        assert_eq!(id, "", "a packaged copy reports the bare version");
        return;
    }
    // This crate's own checkout, asked of git rather than read off `.git`
    // as `build.rs` does: git walks up past a `.git` that is not a
    // repository, to whatever project is around it.
    let own_checkout = git_stdout(&["rev-parse", "--show-toplevel"])
        .is_some_and(|top| Path::new(&top).canonicalize().ok() == manifest_dir.canonicalize().ok());
    let head = own_checkout
        .then(|| git_stdout(&["rev-parse", "HEAD"]))
        .flatten();
    let Some(head) = head else {
        assert_eq!(id, " (commit unknown)", "no commit to name here");
        return;
    };
    let mut status = vec![
        "--no-optional-locks",
        "status",
        "--porcelain",
        "--untracked-files=normal",
        "--",
    ];
    status.extend(SOURCES);
    let dirty = git_stdout(&status).is_none_or(|changes| !changes.is_empty());
    // `--no-column`: with `column.ui=always`, git puts several tags on a
    // line even into a pipe.
    let on_release_tag =
        git_stdout(&["tag", "--no-column", "--points-at", "HEAD"]).is_some_and(|tags| {
            tags.lines()
                .any(|tag| tag == concat!("v", env!("CARGO_PKG_VERSION")))
        });
    if on_release_tag && !dirty {
        assert_eq!(id, "", "the clean release reports the bare version");
        return;
    }

    let sha = id
        .strip_prefix(" (")
        .and_then(|id| id.strip_suffix(')'))
        .and_then(|id| {
            if dirty {
                id.strip_suffix("-dirty")
            } else {
                Some(id)
            }
        })
        .unwrap_or_else(|| {
            panic!("a build that is not the clean release names its commit, -dirty={dirty}; got `{text}`")
        });
    // By prefix against the full sha: the length git abbreviates to grows
    // with the object count, so the short sha asked for now can be longer
    // than the one baked in at build time. Four is the shortest
    // `core.abbrev` allows, and the full sha is not what `--version` prints.
    assert!(
        (4..head.len()).contains(&sha.len()) && head.starts_with(sha),
        "`{sha}` must abbreviate HEAD, {head}"
    );
}

/// The trimmed `--version` line of the built binary.
fn version_output() -> String {
    let stdout = mdbook_listings()
        .arg("--version")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(stdout)
        .expect("utf-8 version output")
        .trim()
        .to_string()
}

/// Trimmed stdout of git run in this crate's directory, `None` when it
/// fails. Only the variables that name a repository are cleared, as
/// `build.rs` clears them, so the two read git with the same
/// configuration.
fn git_stdout(args: &[&str]) -> Option<String> {
    let mut git = Command::new("git");
    git_location::clear_git_location(&mut git);
    let out = git
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    Some(String::from_utf8(out.stdout).ok()?.trim().to_string())
}

/// A crate with this repository's build script, in a temporary directory,
/// whose binary prints the id the script computed. cargo builds it, so a
/// test sees what `build.rs` does with a real git, where the tests above
/// see only what `build_id` decides.
struct Scratch {
    _tmp: tempfile::TempDir,
    root: std::path::PathBuf,
    dir: std::path::PathBuf,
}

impl Scratch {
    /// A crate at `subdir` of a new temporary directory, not yet in git.
    fn new(subdir: &str) -> Self {
        let tmp = tempfile::tempdir().expect("a temporary directory");
        let root = tmp.path().to_path_buf();
        let dir = root.join(subdir);
        let ours = Path::new(env!("CARGO_MANIFEST_DIR"));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("build")).unwrap();
        for file in ["build.rs", "build/build_id.rs", "build/git_location.rs"] {
            std::fs::copy(ours.join(file), dir.join(file)).unwrap();
        }
        // Its own workspace, so cargo does not look for one above it.
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"scratch\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/main.rs"), MAIN_RS).unwrap();
        std::fs::write(dir.join(".gitignore"), "/target\n").unwrap();
        std::fs::write(root.join("gitconfig"), "").unwrap();
        let scratch = Self {
            _tmp: tmp,
            root,
            dir,
        };
        // Before any commit: an untracked `Cargo.lock` is a dirty source.
        scratch.cargo(&["generate-lockfile", "--offline"], &[]);
        scratch
    }

    /// The same crate as a git repository with everything committed.
    fn committed() -> Self {
        let scratch = Self::new("crate");
        scratch.git(&["init", "--quiet"]);
        scratch.commit_all();
        scratch
    }

    fn commit_all(&self) {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--message", "a commit"]);
    }

    /// The developer's and the machine's git configuration are left out:
    /// a `safe.directory` or `column.ui` there would change what git says.
    fn isolate(&self, command: &mut Command) {
        command
            .env("GIT_CONFIG_GLOBAL", self.root.join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "A Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "A Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .env_remove("CARGO_TARGET_DIR");
    }

    fn git(&self, args: &[&str]) -> String {
        self.git_in(&self.dir, args)
    }

    fn git_in(&self, dir: &Path, args: &[&str]) -> String {
        let mut git = Command::new("git");
        git_location::clear_git_location(&mut git);
        self.isolate(&mut git);
        stdout_of(git.current_dir(dir).args(args), "git", args)
    }

    /// cargo keeps the git variables it was started with, as it does when
    /// a git hook runs it.
    fn cargo(&self, args: &[&str], env: &[(&str, &str)]) -> String {
        let mut cargo = Command::new(env!("CARGO"));
        self.isolate(&mut cargo);
        cargo.envs(env.iter().copied());
        stdout_of(cargo.current_dir(&self.dir).args(args), "cargo", args)
    }

    /// What the crate's binary prints, after a build with `env` added.
    fn id_with(&self, env: &[(&str, &str)]) -> String {
        self.cargo(&["run", "--quiet", "--offline"], env)
    }

    fn id(&self) -> String {
        self.id_with(&[])
    }

    fn short_head(&self) -> String {
        self.git(&["rev-parse", "--short", "HEAD"])
    }
}

const MAIN_RS: &str = "fn main() {\n    println!(\"{}\", env!(\"CRATE_VERSION_WITH_BUILD\"));\n}\n";

fn stdout_of(command: &mut Command, program: &str, args: &[&str]) -> String {
    let out = command
        .output()
        .unwrap_or_else(|e| panic!("run {program} {args:?}: {e}"));
    assert!(
        out.status.success(),
        "{program} {args:?} failed; stderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn a_commit_prints_its_sha_and_its_release_tag_the_bare_version() {
    let scratch = Scratch::committed();
    assert_eq!(scratch.id(), format!("0.1.0 ({})", scratch.short_head()));

    scratch.git(&["tag", "v0.1.0"]);

    assert_eq!(scratch.id(), "0.1.0");
}

// A git hook exports `GIT_DIR`, and cargo run from the hook hands it on.
#[test]
fn a_git_dir_from_another_repository_is_not_read() {
    let scratch = Scratch::committed();
    let other = scratch.root.join("other");
    std::fs::create_dir(&other).unwrap();
    scratch.git_in(&other, &["init", "--quiet"]);
    scratch.git_in(
        &other,
        &["commit", "--quiet", "--allow-empty", "-m", "theirs"],
    );
    let their_git_dir = other.join(".git");

    let id = scratch.id_with(&[("GIT_DIR", their_git_dir.to_str().unwrap())]);

    assert_eq!(id, format!("0.1.0 ({})", scratch.short_head()));
}

// git skips a `.git` that is not a repository and walks up, to a project
// that vendors the crate or a home directory under git.
#[test]
fn a_dot_git_that_is_no_repository_does_not_name_the_commit_around_it() {
    let scratch = Scratch::new("outer/inner");
    let outer = scratch.root.join("outer");
    scratch.git_in(&outer, &["init", "--quiet"]);
    scratch.git_in(&outer, &["add", "--all"]);
    scratch.git_in(
        &outer,
        &["commit", "--quiet", "-m", "the project around it"],
    );
    std::fs::create_dir(scratch.dir.join(".git")).unwrap();

    assert_eq!(scratch.id(), "0.1.0 (commit unknown)");
}

#[test]
fn a_tree_built_before_git_init_names_its_commit_at_the_next_edit() {
    let scratch = Scratch::new("crate");
    assert_eq!(scratch.id(), "0.1.0 (commit unknown)");
    scratch.git(&["init", "--quiet"]);
    scratch.commit_all();

    std::fs::write(
        scratch.dir.join("src/main.rs"),
        format!("{MAIN_RS}// edited\n"),
    )
    .unwrap();

    assert_eq!(
        scratch.id(),
        format!("0.1.0 ({}-dirty)", scratch.short_head())
    );
}

// `GIT_TEST_ASSUME_DIFFERENT_OWNER` makes git refuse the checkout the way
// it does one owned by another user, until a `safe.directory` allows it.
#[test]
fn a_build_git_refused_names_the_commit_after_the_next_one() {
    let scratch = Scratch::committed();
    assert_eq!(
        scratch.id_with(&[("GIT_TEST_ASSUME_DIFFERENT_OWNER", "1")]),
        "0.1.0 (commit unknown)"
    );

    scratch.git(&[
        "commit",
        "--quiet",
        "--allow-empty",
        "-m",
        "the next commit",
    ]);

    assert_eq!(scratch.id(), format!("0.1.0 ({})", scratch.short_head()));
}

// Unstaging moves only the index: no source and no ref changes.
#[test]
fn the_dirty_mark_goes_when_a_staged_edit_is_unstaged() {
    let scratch = Scratch::committed();
    let main_rs = scratch.dir.join("src/main.rs");
    std::fs::write(&main_rs, format!("{MAIN_RS}// edited\n")).unwrap();
    scratch.git(&["add", "src/main.rs"]);
    std::fs::write(&main_rs, MAIN_RS).unwrap();
    let sha = scratch.short_head();
    assert_eq!(scratch.id(), format!("0.1.0 ({sha}-dirty)"));

    scratch.git(&["restore", "--staged", "src/main.rs"]);

    assert_eq!(scratch.id(), format!("0.1.0 ({sha})"));
}
