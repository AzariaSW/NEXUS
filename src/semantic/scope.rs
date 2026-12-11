use std::collections::HashMap;

use super::symbol_table::SymbolId;

/// Uniquely identifies a lexical scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScopeId(pub u32);

/// Represents one lexical scope.
#[derive(Debug, Clone)]
pub struct Scope {
    pub id: ScopeId,
    pub parent: Option<ScopeId>,
    pub children: Vec<ScopeId>,
    symbols: HashMap<String, SymbolId>,
}

impl Scope {
    pub fn new(id: ScopeId, parent: Option<ScopeId>) -> Self {
        Self {
            id,
            parent,
            children: Vec::new(),
            symbols: HashMap::new(),
        }
    }

    /// Adds a symbol to this scope.
    /// Returns false if the name already exists here.
    pub fn insert_symbol(&mut self, name: String, symbol_id: SymbolId) -> bool {
        if self.symbols.contains_key(&name) {
            return false;
        }

        self.symbols.insert(name, symbol_id);
        true
    }

    /// Finds a symbol declared directly in this scope.
    pub fn get_symbol(&self, name: &str) -> Option<SymbolId> {
        self.symbols.get(name).copied()
    }

    /// Returns the symbols declared directly in this scope.
    pub fn symbols(&self) -> &HashMap<String, SymbolId> {
        &self.symbols
    }
}
