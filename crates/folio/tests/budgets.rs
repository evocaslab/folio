//! `scripts/budgets.sh` builds a second time only when the first clean build misses its time budget, and the better
//! time counts. A copy of the script runs on a fake `cargo` and a fake clock (bash functions read through
//! `BASH_ENV`), so nothing is built.

#![cfg(unix)]
#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::Path;
use std::process::Command;

/// `cargo build` takes the next number of `$FAKE/seconds` off the fake clock and refuses a target folder that an
/// earlier build left behind.
const FAKES: &str = r#"
date() { [ "$*" = "+%s" ] || return 7; cat "$FAKE/clock"; }
cargo() {
    case "$*" in
    "build --release --quiet")
        [ ! -e "$CARGO_TARGET_DIR" ] || return 8
        echo build >>"$FAKE/builds"
        local n secs
        n=$(($(wc -l <"$FAKE/builds")))
        secs=$(sed -n "${n}p" "$FAKE/seconds")
        [ -n "$secs" ] || return 9
        echo $(($(cat "$FAKE/clock") + secs)) >"$FAKE/clock"
        mkdir -p "$CARGO_TARGET_DIR/release"
        cp "$(type -P true)" "$CARGO_TARGET_DIR/release/folio"
        ;;
    "check --quiet --workspace") ;;
    *) return 7 ;;
    esac
}
"#;

struct Run {
    passed: bool,
    builds: usize,
    output: String,
}

fn budgets(name: &str, seconds: &[u32]) -> Run {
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
    let lines: Vec<String> = seconds.iter().map(ToString::to_string).collect();
    fs::write(dir.join("seconds"), lines.join("\n") + "\n").unwrap();

    let out = Command::new("bash")
        .arg(dir.join("scripts/budgets.sh"))
        .arg("--enforce")
        .env("BASH_ENV", dir.join("fakes.sh"))
        .env("FAKE", &dir)
        .output()
        .unwrap();
    Run {
        passed: out.status.success(),
        builds: fs::read_to_string(dir.join("builds")).unwrap().lines().count(),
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
    let run = budgets("hit", &[90]);
    assert!(run.passed, "{}", run.output);
    assert_eq!(run.builds, 1, "{}", run.output);
    assert_eq!(build_line(&run.output), ("90", "ok"), "{}", run.output);
    assert!(!run.output.contains("second"), "{}", run.output);
}

#[test]
fn a_miss_then_a_hit_passes_with_the_better_time() {
    let run = budgets("miss-hit", &[95, 80]);
    assert!(run.passed, "{}", run.output);
    assert_eq!(run.builds, 2, "{}", run.output);
    assert!(run.output.contains("first 95 s, second 80 s"), "{}", run.output);
    assert_eq!(build_line(&run.output), ("80", "ok"), "{}", run.output);
}

#[test]
fn two_misses_fail_with_the_better_time() {
    let run = budgets("miss-miss", &[93, 97]);
    assert!(!run.passed, "{}", run.output);
    assert_eq!(run.builds, 2, "{}", run.output);
    assert!(run.output.contains("first 93 s, second 97 s"), "{}", run.output);
    assert_eq!(build_line(&run.output), ("93", "OVER"), "{}", run.output);
}
