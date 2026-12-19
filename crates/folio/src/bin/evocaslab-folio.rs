//! `evocaslab-folio`: the collision-proof long form of the `folio` command, with the same behaviour.

use std::process::ExitCode;

#[path = "../main.rs"]
mod command;

fn main() -> ExitCode {
    command::main()
}
