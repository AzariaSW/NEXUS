use std::fmt::{self, Display, Formatter};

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

impl Display for SemanticEvent {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            SemanticEvent::ScopeEntered {
                scope_id,
                parent_scope_id,
                node_id,
            } => {
                write!(
                    f,
                    "Scope entered: {:?}, parent: {:?}, node: {:?}",
                    scope_id, parent_scope_id, node_id
                )
            }

            SemanticEvent::ScopeExited { scope_id, node_id } => {
                write!(f, "Scope exited: {:?}, node: {:?}", scope_id, node_id)
            }

            SemanticEvent::VariableDeclared {
                symbol_id,
                name,
                ty,
                scope_id,
                node_id,
            } => {
                write!(
                    f,
                    "Variable declared: '{}' ({:?}), symbol: {:?}, scope: {:?}, node: {:?}",
                    name, ty, symbol_id, scope_id, node_id
                )
            }

            SemanticEvent::VariableResolved {
                symbol_id,
                name,
                node_id,
            } => {
                write!(
                    f,
                    "Variable resolved: '{}' -> symbol {:?}, node: {:?}",
                    name, symbol_id, node_id
                )
            }

            SemanticEvent::ExpressionTyped { node_id, ty } => {
                write!(f, "Expression typed: node {:?} -> {:?}", node_id, ty)
            }

            SemanticEvent::ErrorReported { node_id } => {
                write!(f, "Semantic error reported: node {:?}", node_id)
            }
        }
    }
}
