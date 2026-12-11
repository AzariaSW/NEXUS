use crate::parser::ast::Span;

use super::scope::{Scope, ScopeId};
use super::types::SemanticType;

/// Uniquely identifies a variable declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymbolId(pub u32);

/// Information recorded about a declared variable.
#[derive(Debug, Clone)]
pub struct Symbol {
    pub id: SymbolId,
    pub name: String,
    pub ty: SemanticType,
    pub scope_id: ScopeId,
    pub declared_at: Span,
}

/// Errors that can occur when declaring variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclareError {
    DuplicateInScope { name: String, scope_id: ScopeId },
}

/// Manages symbols and lexical scopes.
#[derive(Debug)]
pub struct SymbolTable {
    scopes: Vec<Scope>,
    symbols: Vec<Symbol>,
    current_scope: ScopeId,
}

impl SymbolTable {
    /// Creates a symbol table with a global scope.
    pub fn new() -> Self {
        let global_scope = Scope::new(ScopeId(0), None);

        Self {
            scopes: vec![global_scope],
            symbols: Vec::new(),
            current_scope: ScopeId(0),
        }
    }

    /// Returns the current scope ID.
    pub fn current_scope_id(&self) -> ScopeId {
        self.current_scope
    }

    /// Enters a new nested scope.
    pub fn enter_scope(&mut self) -> ScopeId {
        let new_id = ScopeId(self.scopes.len() as u32);

        let mut new_scope = Scope::new(new_id, Some(self.current_scope));

        self.scopes[self.current_scope.0 as usize]
            .children
            .push(new_id);

        self.scopes.push(new_scope.clone());
        self.current_scope = new_id;

        new_id
    }

    /// Exits the current scope.
    /// Returns false if already at the global scope.
    pub fn exit_scope(&mut self) -> bool {
        let current = &self.scopes[self.current_scope.0 as usize];

        match current.parent {
            Some(parent_id) => {
                self.current_scope = parent_id;
                true
            }
            None => false,
        }
    }

    /// Declares a variable in the current scope.
    pub fn declare(
        &mut self,
        name: String,
        ty: SemanticType,
        declared_at: Span,
    ) -> Result<SymbolId, DeclareError> {
        let scope_index = self.current_scope.0 as usize;

        if self.scopes[scope_index].get_symbol(&name).is_some() {
            return Err(DeclareError::DuplicateInScope {
                name,
                scope_id: self.current_scope,
            });
        }

        let symbol_id = SymbolId(self.symbols.len() as u32);

        let symbol = Symbol {
            id: symbol_id,
            name: name.clone(),
            ty,
            scope_id: self.current_scope,
            declared_at,
        };

        self.symbols.push(symbol);

        self.scopes[scope_index].insert_symbol(name, symbol_id);

        Ok(symbol_id)
    }

    /// Resolves a variable by searching the current scope
    /// and then walking through its parent scopes.
    pub fn resolve(&self, name: &str) -> Option<&Symbol> {
        let mut scope_id = Some(self.current_scope);

        while let Some(id) = scope_id {
            let scope = &self.scopes[id.0 as usize];

            if let Some(symbol_id) = scope.get_symbol(name) {
                return self.get_symbol(symbol_id);
            }

            scope_id = scope.parent;
        }

        None
    }

    /// Retrieves a symbol by its ID.
    pub fn get_symbol(&self, id: SymbolId) -> Option<&Symbol> {
        self.symbols.get(id.0 as usize)
    }

    /// Provides access to all recorded symbols.
    pub fn symbols(&self) -> &[Symbol] {
        &self.symbols
    }

    /// Provides access to all recorded scopes.
    pub fn scopes(&self) -> &[Scope] {
        &self.scopes
    }
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::ast::{Position, Span};

    fn test_span() -> Span {
        Span {
            start: Position { line: 1, column: 1 },
            end: Position { line: 1, column: 5 },
        }
    }

    #[test]
    fn test_global_scope_creation() {
        let table = SymbolTable::new();

        assert_eq!(table.current_scope_id(), ScopeId(0));
        assert_eq!(table.scopes().len(), 1);
    }

    #[test]
    fn test_variable_declaration_and_resolution() {
        let mut table = SymbolTable::new();

        let id = table
            .declare("age".into(), SemanticType::Int, test_span())
            .unwrap();

        let symbol = table.resolve("age").unwrap();

        assert_eq!(symbol.id, id);
        assert_eq!(symbol.ty, SemanticType::Int);
    }

    #[test]
    fn test_duplicate_declaration_in_same_scope() {
        let mut table = SymbolTable::new();

        table
            .declare("age".into(), SemanticType::Int, test_span())
            .unwrap();

        let result = table.declare("age".into(), SemanticType::Float, test_span());

        assert!(matches!(result, Err(DeclareError::DuplicateInScope { .. })));
    }

    #[test]
    fn test_shadowing_in_nested_scope() {
        let mut table = SymbolTable::new();

        let outer_id = table
            .declare("age".into(), SemanticType::Int, test_span())
            .unwrap();

        table.enter_scope();

        let inner_id = table
            .declare("age".into(), SemanticType::Float, test_span())
            .unwrap();

        assert_ne!(outer_id, inner_id);
        assert_eq!(table.resolve("age").unwrap().id, inner_id);
        assert_eq!(table.resolve("age").unwrap().ty, SemanticType::Float);

        table.exit_scope();

        assert_eq!(table.resolve("age").unwrap().id, outer_id);
        assert_eq!(table.resolve("age").unwrap().ty, SemanticType::Int);
    }

    #[test]
    fn test_outer_variable_visible_in_inner_scope() {
        let mut table = SymbolTable::new();

        let id = table
            .declare("score".into(), SemanticType::Int, test_span())
            .unwrap();

        table.enter_scope();

        assert_eq!(table.resolve("score").unwrap().id, id);
    }

    #[test]
    fn test_undeclared_variable_resolution() {
        let table = SymbolTable::new();

        assert!(table.resolve("missing").is_none());
    }

    #[test]
    fn test_exited_scope_variable_is_not_visible() {
        let mut table = SymbolTable::new();

        table.enter_scope();

        table
            .declare("temporary".into(), SemanticType::Bool, test_span())
            .unwrap();

        assert!(table.resolve("temporary").is_some());

        table.exit_scope();

        assert!(table.resolve("temporary").is_none());
    }

    #[test]
    fn test_cannot_exit_global_scope() {
        let mut table = SymbolTable::new();

        assert!(!table.exit_scope());
        assert_eq!(table.current_scope_id(), ScopeId(0));
    }
}
