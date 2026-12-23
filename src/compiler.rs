use std::{collections::VecDeque, fs::OpenOptions, io::{BufRead, BufReader}, path::Path};

use crate::{bytecode::ByteCode, errors::CompilerErrors, operators::Operators};

pub struct Compiler{
    bytecode: ByteCode,
    stack: VecDeque<u64>,
    index: u64,
}




impl Compiler{
    #[inline]
    fn new() -> Self{
        Self { bytecode: ByteCode::new(), stack: VecDeque::new(), index: 0 }
    }
    
    #[must_use]
    pub fn compile(path: impl AsRef<Path>) -> Result<ByteCode, CompilerErrors>{
        let mut compile = Self::new();
        let fd = OpenOptions::new()
            .read(true)
            .open(path)?;

        let mut read = BufReader::new(fd);
        let mut buf = String::with_capacity(1<<10);
        while let Ok(bytes) = read.read_line(&mut buf){
            if bytes.eq(&0){
                break;
            }
            compile.parse_line(&buf)?;
            buf.clear()
        }
        
        Ok(compile.bytecode)
    }

    fn parse_line(&mut self, line: &str) -> Result<(), CompilerErrors>{
        for ch in line.chars(){
            let op = Operators::from(ch);
            if op != Operators::Nothing{

                let op = match op{
                    Operators::EndWhile { .. } => { self.insert_end_while()? } 
                    Operators::StartWhile { .. } => { self.insert_start_while() }
                    _ => op
                };
                self.bytecode.insert_op(op);
                self.index += 1;
            }


        }
        
        if !self.stack.is_empty() { Err(CompilerErrors::MismatchedBrackets) } else { Ok(()) }
    }

    fn insert_end_while(&mut self) -> Result<Operators, CompilerErrors>{
        let start_while_index = self.stack.pop_back().ok_or(CompilerErrors::MismatchedBrackets)?;
        {
            let start_while = self.bytecode.get_mut(start_while_index as usize).ok_or(CompilerErrors::MismatchedBrackets)?;
            *start_while = Operators::StartWhile { end_position: self.index };
        }
        Ok(Operators::EndWhile { start_position: start_while_index })
    }

    fn insert_start_while(&mut self) -> Operators{
        self.stack.push_back(self.index);
        Operators::StartWhile { end_position: u64::MAX }
    }
}


#[cfg(test)]
mod tests{
    use crate::{compiler::Compiler, operators::Operators};
    
    fn helper_compiler() -> Compiler{
        Compiler::new()
    }
    #[test]
    fn simple_line_error(){
        let line = "+++[";
        let mut comp = helper_compiler();
        assert!(comp.parse_line(line).is_err());
        let line = "[[]]]";
        let mut comp = helper_compiler();
        assert!(comp.parse_line(line).is_err());
    }

    #[test]
    fn test_simple_line(){
        let line = "+[++>]";
        let mut comp = helper_compiler();
        let res = comp.parse_line(line).unwrap();
        
        for op in comp.bytecode.iter(){
            match op{
                Operators::StartWhile { end_position } => assert_eq!(5, *end_position),
                Operators::EndWhile { start_position } => assert_eq!(1, *start_position),
                Operators::Nothing => assert!(false),
                _ => assert!(true),
            }
        }
        assert_eq!(6, comp.index);
    }
}
