//! The build budget of `scripts/budgets.sh`: a second build when the first misses the limit, then a comparison with
//! the base commit on the same machine. A copy of the script runs in a small git repository on a fake `cargo` and a
//! fake clock (bash functions read through `BASH_ENV`), so nothing is built.

#![cfg(unix)]
#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::Path;
use std::process::Command;

/// `cargo build` takes the next number of `$FAKE/seconds` off the fake clock (`x` there: the build fails), records
/// which source it built, and refuses a target folder that an earlier build left behind.
const FAKES: &str = r#"
date() { [ "$*" = "+%s" ] || return 7; cat "$FAKE/clock"; }
cargo() {
    case "$*" in
    "build --release --quiet")
        [ ! -e "$CARGO_TARGET_DIR" ] || return 8
        cat crates/folio-core/src/lib.rs >>"$FAKE/builds"
        local n secs
        n=$(($(wc -l <"$FAKE/builds")))
        secs=$(sed -n "${n}p" "$FAKE/seconds")
        [ -n "$secs" ] || return 9
        [ "$secs" != x ] || return 101
        echo $(($(cat "$FAKE/clock") + secs)) >"$FAKE/clock"
        mkdir -p "$CARGO_TARGET_DIR/release"
        cp "$(type -P true)" "$CARGO_TARGET_DIR/release/folio"
        ;;
    "check --quiet --workspace") ;;
    *) return 7 ;;
    esac
}
"#;

/// Where `HEAD` of the small repository stands.
#[derive(Clone, Copy)]
enum Head {
    /// A branch off `origin/main` that changes the code.
    Code,
    /// A branch off `origin/main` that changes only a file the build does not read.
    Docs,
    /// `origin/main` itself, whose last commit changed the code.
    Main,
    /// One commit and no `origin/main`, as in a shallow clone.
    NoHistory,
}

struct Run {
    passed: bool,
    /// The source of each build, in order: `base` or `branch`.
    builds: Vec<String>,
    output: String,
}

/// `program` in `dir`, free of the caller's git settings (a hook exports `GIT_DIR`).
fn isolated(program: &str, dir: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE");
    command
}

fn git(dir: &Path, args: &[&str]) {
    let status = isolated("git", dir)
        .args(["-c", "user.name=test", "-c", "user.email=test@localhost"])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "crates", "README.md"]);
    git(dir, &["commit", "--quiet", "-m", message]);
}

fn budgets(name: &str, head: Head, seconds: &[&str]) -> Run {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("budgets-{name}"));
    let _ = fs::remove_dir_all(&dir);
    for sub in [
        "scripts",
        "crates/folio-core/src",
        "fixtures/zorblat",
        "fixtures/charts",
        "fixtures/diagrams",
    ] {
        fs::create_dir_all(dir.join(sub)).unwrap();
    }
    for page in ["zorblat", "charts", "diagrams"] {
        fs::write(dir.join(format!("fixtures/{page}/overview.html")), "page").unwrap();
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/budgets.sh");
    fs::copy(script, dir.join("scripts/budgets.sh")).unwrap();
    fs::write(dir.join("fakes.sh"), FAKES).unwrap();
    fs::write(dir.join("clock"), "1000\n").unwrap();
    fs::write(dir.join("builds"), "").unwrap();
    fs::write(dir.join("seconds"), seconds.join("\n") + "\n").unwrap();

    let code = dir.join("crates/folio-core/src/lib.rs");
    git(&dir, &["init", "--quiet"]);
    fs::write(&code, "base\n").unwrap();
    fs::write(dir.join("README.md"), "base\n").unwrap();
    commit(&dir, "base");
    if !matches!(head, Head::NoHistory) {
        git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        if matches!(head, Head::Docs) {
            fs::write(dir.join("README.md"), "branch\n").unwrap();
        } else {
            fs::write(&code, "branch\n").unwrap();
        }
        commit(&dir, "branch");
        if matches!(head, Head::Main) {
            git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        }
    }

    let out = isolated("bash", &dir)
        .arg("scripts/budgets.sh")
        .arg("--enforce")
        .env("BASH_ENV", dir.join("fakes.sh"))
        .env("FAKE", &dir)
        .output()
        .unwrap();
    Run {
        passed: out.status.success(),
        builds: fs::read_to_string(dir.join("builds"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect(),
        output: format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    }
}

/// The measured time and verdict of the `build` line of the report.
fn build_line(output: &str) -> (&str, &str) {
    let line = output
        .lines()
        .find(|line| line.starts_with("build ") && line.contains("(budget 90)"))
        .unwrap();
    let words: Vec<&str> = line.split_whitespace().collect();
    (words[1], words[words.len() - 1])
}

#[test]
fn a_first_build_within_the_budget_builds_once() {
    let run = budgets("hit", Head::Code, &["90"]);
    assert!(run.passed, "{}", run.output);
    assert_eq!(run.builds, ["branch"], "{}", run.output);
    assert_eq!(build_line(&run.output), ("90", "ok"), "{}", run.output);
    assert!(!run.output.contains("second"), "{}", run.output);
}

#[test]
fn a_miss_then_a_hit_passes_with_the_better_time() {
    let run = budgets("miss-hit", Head::Code, &["95", "80"]);
    assert!(run.passed, "{}", run.output);
    assert_eq!(run.builds.len(), 2, "{}", run.output);
    assert!(run.output.contains("first 95 s, second 80 s"), "{}", run.output);
    assert_eq!(build_line(&run.output), ("80", "ok"), "{}", run.output);
}

#[test]
fn a_slow_runner_cannot_fail_a_branch_that_changes_no_build_input() {
    let run = budgets("docs", Head::Docs, &["200", "190"]);
    assert!(run.passed, "{}", run.output);
    assert_eq!(run.builds.len(), 2, "{}", run.output);
    assert!(run.output.contains("no build input differs"), "{}", run.output);
    assert_eq!(build_line(&run.output), ("190", "WARN"), "{}", run.output);
}

#[test]
fn a_slow_runner_passes_a_branch_as_fast_as_its_base() {
    // The better times are 115 s and 100 s: exactly 15 % apart.
    let run = budgets("slow-runner", Head::Code, &["118", "115", "100", "130"]);
    assert!(run.passed, "{}", run.output);
    assert_eq!(run.builds, ["branch", "branch", "base", "base"], "{}", run.output);
    assert!(run.output.contains("branch 115 s, base 100 s"), "{}", run.output);
    assert_eq!(build_line(&run.output), ("115", "WARN"), "{}", run.output);
}

#[test]
fn a_slower_branch_still_fails() {
    // The base's second build counts: against its first (110 s) the branch would have passed.
    let run = budgets("slower", Head::Code, &["116", "120", "110", "100"]);
    assert!(!run.passed, "{}", run.output);
    assert!(run.output.contains("branch 116 s, base 100 s"), "{}", run.output);
    assert_eq!(build_line(&run.output), ("116", "OVER"), "{}", run.output);
}

#[test]
fn main_is_compared_with_its_previous_commit() {
    let run = budgets("main", Head::Main, &["130", "131", "80", "81"]);
    assert!(!run.passed, "{}", run.output);
    assert_eq!(run.builds, ["branch", "branch", "base", "base"], "{}", run.output);
    assert_eq!(build_line(&run.output), ("130", "OVER"), "{}", run.output);
}

#[test]
fn the_limit_stands_when_the_base_does_not_build() {
    let run = budgets("broken-base", Head::Code, &["93", "97", "x"]);
    assert!(!run.passed, "{}", run.output);
    assert!(run.output.contains("does not build"), "{}", run.output);
    assert_eq!(build_line(&run.output), ("93", "OVER"), "{}", run.output);
}

#[test]
fn the_limit_stands_without_a_base_commit() {
    let run = budgets("no-history", Head::NoHistory, &["93", "97"]);
    assert!(!run.passed, "{}", run.output);
    assert_eq!(run.builds.len(), 2, "{}", run.output);
    assert!(run.output.contains("no base commit"), "{}", run.output);
    assert_eq!(build_line(&run.output), ("93", "OVER"), "{}", run.output);
}
