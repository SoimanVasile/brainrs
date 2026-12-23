use crate::run::Run;

pub mod operators;
pub mod compiler;
pub mod errors;
pub mod bytecode;
pub mod interpreter;
pub mod run;

fn main() {
    let path = "test.bf";

    Run::run_program(path);
}
