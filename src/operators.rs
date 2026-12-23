#[derive(PartialEq, Copy, Clone, Debug)]
pub enum Operators{
    // >
    IncDP,
    // <
    DecDP,
    // +
    IncCell,
    // -
    DecCell,
    // .
    Print,
    // ,
    Read,
    // [
    StartWhile{end_position: u64},
    // ]
    EndWhile{start_position: u64},
    Nothing,
}

impl From<char> for Operators{
    fn from(value: char) -> Self {
        match value{
            '>' => Self::IncDP,
            '<' => Self::DecDP,
            '+' => Self::IncCell,
            '-' => Self::DecCell,
            '.' => Self::Print,
            ',' => Self::Read,
            '[' => Self::StartWhile { end_position: u64::MAX },
            ']' => Self::EndWhile { start_position: u64::MAX },
            _ => Self::Nothing,
        }
    }
}
