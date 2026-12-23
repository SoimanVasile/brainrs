use crate::run::Run;
use std::env;

pub mod operators;
pub mod compiler;
pub mod errors;
pub mod bytecode;
pub mod interpreter;
pub mod run;

fn main() {
    let path = env::args()
        .nth(1)
        .expect("Usage: brainrs <file.bf>");

    Run::run_program(path);
}
