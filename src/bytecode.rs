use crate::operators::Operators;
use std::slice::Iter;

#[derive(Debug)]
pub struct ByteCode{
    ops: Vec<Operators>
}

impl ByteCode{
    pub fn new() -> Self{
        Self{ ops: Vec::new() }
    }

    #[inline]
    pub fn insert_op(&mut self, op: Operators){
        self.ops.push(op);
    }

    #[inline]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut Operators>{
        self.ops.get_mut(index)
    }

    pub fn iter(&self) -> Iter<'_, Operators>{
        self.ops.iter()
    }

    pub fn len(&self) -> usize{
        self.ops.len()
    }

    pub fn get(&self, index: usize) -> Option<&Operators>{
        self.ops.get(index)
    }
}
