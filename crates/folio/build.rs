//! Build stamp: `git describe` of the checkout goes into `FOLIO_BUILD`, shown by `folio --version`.
//! It never reaches the generated page, so page bytes do not depend on the checkout.

use std::process::Command;

fn main() {
    let stamp = Command::new("git")
        .args(["describe", "--always", "--dirty", "--tags"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map_or_else(|| "unknown".to_owned(), |s| s.trim().to_owned());
    println!("cargo:rustc-env=FOLIO_BUILD={stamp}");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
}
