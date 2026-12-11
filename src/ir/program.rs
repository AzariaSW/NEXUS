use std::collections::HashMap;

use crate::semantic::types::SemanticType;

use super::instruction::IrInstruction;
use super::operand::TempId;

#[derive(Debug, Clone, Default)]
pub struct IrProgram {
    pub instructions: Vec<IrInstruction>,

    pub temporary_types: HashMap<TempId, SemanticType>,
}
