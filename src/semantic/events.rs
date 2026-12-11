use crate::parser::ast::NodeId;

use super::scope::ScopeId;
use super::symbol_table::SymbolId;
use super::types::SemanticType;

/// Records an action performed during semantic analysis.
#[derive(Debug, Clone)]
pub enum SemanticEvent {
    ScopeEntered {
        scope_id: ScopeId,
        parent_scope_id: Option<ScopeId>,
        node_id: NodeId,
    },

    ScopeExited {
        scope_id: ScopeId,
        node_id: NodeId,
    },

    VariableDeclared {
        symbol_id: SymbolId,
        name: String,
        ty: SemanticType,
        scope_id: ScopeId,
        node_id: NodeId,
    },

    VariableResolved {
        symbol_id: SymbolId,
        name: String,
        node_id: NodeId,
    },

    ExpressionTyped {
        node_id: NodeId,
        ty: SemanticType,
    },

    ErrorReported {
        node_id: NodeId,
    },
}
