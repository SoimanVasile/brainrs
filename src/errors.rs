#[derive(Debug)]
pub enum CompilerErrors{
    MismatchedBrackets,
    IOError(std::io::Error),
}

impl From<std::io::Error> for CompilerErrors{
    fn from(value: std::io::Error) -> Self {
        CompilerErrors::IOError(value)
    }
}
