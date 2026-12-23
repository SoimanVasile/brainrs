use std::{fs::read, io::{BufRead, stdin}};

use crate::{bytecode::ByteCode, operators::Operators};

const NUMBER_OF_CELLS: usize = 30_000;

pub struct Interpreter{
    cells: [u8; NUMBER_OF_CELLS],
    dp: usize,
    ops: ByteCode,
    index: usize,
    buf: String,
}

impl Interpreter{
    pub fn new(ops: ByteCode) -> Self{
        Self { ops,
        dp: 0,
        cells: [0; NUMBER_OF_CELLS],
        index: 0,
        buf: String::new()}
    }
    
    fn get_cell(&self) -> u8{
        *self.cells.get(self.dp).expect("The dp went outisde the cells")
    }
    
    pub fn run_program(&mut self){
        while self.index < self.ops.len(){
            let op = self.ops.get(self.index).expect("The index went outside the ops!!!");
            match op{
                Operators::StartWhile { end_position } => self.execute_start_while(*end_position),
                Operators::EndWhile { start_position } => self.execute_end_while(*start_position),
                Operators::IncDP => self.execute_inc_dp(),
                Operators::DecDP => self.execute_dec_dp(),
                Operators::IncCell => self.execute_inc_cell(),
                Operators::DecCell => self.execute_dec_cell(),
                Operators::Print => self.execute_print(),
                Operators::Read => self.execute_read(),
                Operators::Nothing => panic!("In Interpreter shouldnt exist a Nothing!!!"),
            }
            self.index += 1;

        }
    }

    #[inline]
    fn execute_dec_dp(&mut self){
        self.dp -= 1;
    }
    
    #[inline]
    fn execute_dec_cell(&mut self){
        *self.cells.
            get_mut(self.dp)
            .expect("The data pointer went outisde the cells") = self.cells.
            get_mut(self.dp).
            expect("The data pointer went outside the cells").
            wrapping_sub(1);
    }
    
    #[inline]
    fn execute_inc_cell(&mut self){
        *self.cells.
            get_mut(self.dp)
            .expect("The data pointer went outisde the cells") = self.cells.
            get_mut(self.dp).
            expect("The data pointer went outside the cells").
            wrapping_add(1);
    }

    #[inline]
    fn execute_inc_dp(&mut self){
        self.dp += 1;
    }

    #[inline]
    fn execute_start_while(&mut self, end_position: u64){
        if self.get_cell().eq(&0){
            self.index = end_position as usize;
        }
    }

    #[inline]
    fn execute_end_while(&mut self, start_position: u64){
        if !self.get_cell().eq(&0){
            self.index = start_position as usize;
        }
    }

    #[inline]
    fn execute_print(&self){
        print!("{}",self.get_cell() as char);
    }

    #[inline]
    fn execute_read(&mut self){
        self.buf.clear();
        let stdin = stdin();
        let mut handle = stdin.lock();

        handle.read_line(&mut self.buf).expect("Read Error");

        let buf_bytes = self.buf.as_bytes();

        *self.cells.
            get_mut(self.dp).
            expect("The data pointer is outside the cells!!!") = buf_bytes.first().map_or(self.get_cell(), |value| *value);

    }
}
