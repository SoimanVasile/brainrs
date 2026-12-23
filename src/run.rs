use std::path::Path;

use crate::{compiler::Compiler, interpreter::Interpreter};

pub struct Run{}

impl Run{
    pub fn run_program(path: impl AsRef<Path>){
        let ops = Compiler::compile(path).unwrap();
        let mut int = Interpreter::new(ops);
        int.run_program();
    }
}
