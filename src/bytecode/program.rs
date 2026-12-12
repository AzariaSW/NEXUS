use std::collections::HashMap;

use crate::semantic::symbol_table::SymbolId;
use crate::semantic::types::SemanticType;

use super::instruction::BytecodeInstruction;
use crate::ir::operand::TempId;

/// Identifies a numbered storage slot in the virtual machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SlotId(pub u32);

/// Describes what kind of value a slot stores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SlotKind {
    /// A source-language variable.
    Variable(SymbolId),

    /// A temporary value produced by TAC.
    Temporary(TempId),
}

/// Metadata describing one virtual-machine storage slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub id: SlotId,
    pub kind: SlotKind,
    pub ty: SemanticType,
}

/// The complete bytecode representation of a NEXUS program.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BytecodeProgram {
    /// Instructions executed by the virtual machine.
    pub instructions: Vec<BytecodeInstruction>,

    /// Storage-slot metadata.
    pub slots: Vec<Slot>,

    /// Maps semantic variable identities to their VM slots.
    pub variable_slots: HashMap<SymbolId, SlotId>,

    /// Maps TAC temporary identities to their VM slots.
    pub temporary_slots: HashMap<TempId, SlotId>,
}

impl BytecodeProgram {
    /// Finds the VM slot assigned to a source-language variable.
    pub fn slot_for_symbol(&self, symbol_id: SymbolId) -> Option<SlotId> {
        self.variable_slots.get(&symbol_id).copied()
    }

    /// Finds the VM slot assigned to a TAC temporary.
    pub fn slot_for_temp(&self, temp_id: TempId) -> Option<SlotId> {
        self.temporary_slots.get(&temp_id).copied()
    }

    /// Retrieves slot metadata by its identifier.
    ///
    /// The ID check protects against inconsistent public slot data.
    pub fn get_slot(&self, slot_id: SlotId) -> Option<&Slot> {
        self.slots
            .get(slot_id.0 as usize)
            .filter(|slot| slot.id == slot_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variable_slot_lookup() {
        let symbol = SymbolId(4);
        let slot_id = SlotId(0);

        let mut program = BytecodeProgram::default();

        program.slots.push(Slot {
            id: slot_id,
            kind: SlotKind::Variable(symbol),
            ty: SemanticType::Int,
        });

        program.variable_slots.insert(symbol, slot_id);

        assert_eq!(program.slot_for_symbol(symbol), Some(slot_id));
        assert_eq!(program.get_slot(slot_id).unwrap().ty, SemanticType::Int);
    }

    #[test]
    fn test_temporary_slot_lookup() {
        let temp = TempId(2);
        let slot_id = SlotId(1);

        let mut program = BytecodeProgram::default();

        // Slot 0 is occupied by a variable.
        program.slots.push(Slot {
            id: SlotId(0),
            kind: SlotKind::Variable(SymbolId(0)),
            ty: SemanticType::Int,
        });

        // Slot 1 is occupied by the temporary.
        program.slots.push(Slot {
            id: slot_id,
            kind: SlotKind::Temporary(temp),
            ty: SemanticType::Float,
        });

        program.temporary_slots.insert(temp, slot_id);

        assert_eq!(program.slot_for_temp(temp), Some(slot_id));
        assert_eq!(program.get_slot(slot_id).unwrap().ty, SemanticType::Float);
    }

    #[test]
    fn test_variable_and_temporary_slots_are_distinct() {
        let symbol = SymbolId(0);
        let temp = TempId(0);

        let variable_slot = SlotId(0);
        let temporary_slot = SlotId(1);

        let mut program = BytecodeProgram::default();

        program.slots = vec![
            Slot {
                id: variable_slot,
                kind: SlotKind::Variable(symbol),
                ty: SemanticType::Int,
            },
            Slot {
                id: temporary_slot,
                kind: SlotKind::Temporary(temp),
                ty: SemanticType::Int,
            },
        ];

        program.variable_slots.insert(symbol, variable_slot);
        program.temporary_slots.insert(temp, temporary_slot);

        assert_ne!(program.slot_for_symbol(symbol), program.slot_for_temp(temp));
    }

    #[test]
    fn test_missing_slot_returns_none() {
        let program = BytecodeProgram::default();

        assert_eq!(program.get_slot(SlotId(10)), None);
        assert_eq!(program.slot_for_symbol(SymbolId(10)), None);
        assert_eq!(program.slot_for_temp(TempId(10)), None);
    }

    #[test]
    fn test_inconsistent_slot_id_is_rejected() {
        let mut program = BytecodeProgram::default();

        program.slots.push(Slot {
            id: SlotId(5),
            kind: SlotKind::Variable(SymbolId(0)),
            ty: SemanticType::Bool,
        });

        // Vector position is 0, but the stored slot ID is 5.
        assert_eq!(program.get_slot(SlotId(0)), None);
    }
}
