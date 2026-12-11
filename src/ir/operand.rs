use crate::lexer::token::Literal;
use crate::semantic::symbol_table::SymbolId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TempId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LabelId(pub u32);

#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    Constant(Literal),
    Variable(SymbolId),
    Temporary(TempId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Variable(SymbolId),
    Temporary(TempId),
}
