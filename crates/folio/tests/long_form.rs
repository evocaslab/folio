//! The long command form behaves as the short one, and `--version` names the package.

#![allow(clippy::expect_used, reason = "test code: a panic is the failure report")]

use std::process::Command;

fn stdout(bin: &str, arg: &str) -> String {
    let out = Command::new(bin).arg(arg).output().expect("run");
    assert!(out.status.success(), "{bin} {arg}");
    String::from_utf8(out.stdout).expect("utf-8")
}

#[test]
fn long_form_answers_as_the_short_one() {
    for arg in ["--version", "--help", "agent-help"] {
        let short = stdout(env!("CARGO_BIN_EXE_folio"), arg);
        assert_eq!(stdout(env!("CARGO_BIN_EXE_evocaslab-folio"), arg), short, "{arg}");
    }
    assert!(stdout(env!("CARGO_BIN_EXE_folio"), "--version").ends_with(", package evocaslab-folio)\n"));
}
