use std::{fs::OpenOptions, io::{BufRead, BufReader}, path::Path};

use crate::{errors::CompilerErrors, operators::Operators};

struct Compiler{
    ops: Vec<Operators>
}

impl Compiler{
    #[inline]
    fn new() -> Self{
        Self { ops: Vec::new()}
    }
    
    #[must_use]
    pub fn compile(path: impl AsRef<Path>) -> Result<Self, CompilerErrors>{
        let mut compile = Self::new();
        let fd = OpenOptions::new()
            .read(true)
            .open(path)?;

        let mut read = BufReader::new(fd);
        let mut buf = String::with_capacity(1<<10);
        while let Ok(num_of_bytes) = read.read_line(&mut buf){
            compile.parse_line(&buf);
            buf.clear()
        }
        
        Ok(compile)
    }

    #[inline]
    fn parse_line(&mut self, line: &str){
        for ch in line.chars(){
            let op = Operators::from(ch);
            self.ops.push(op);
        }
    }
}
