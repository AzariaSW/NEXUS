pub mod constant_folding;

pub use constant_folding::fold_constants;

use crate::ir::program::IrProgram;
/// Statistics collected while optimizing an IR program.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct OptimizationStats {
    pub constant_folding: usize,
}

/// Runs all currently implemented optimization passes.
pub fn optimize(program: &mut IrProgram) -> OptimizationStats {
    let mut stats = OptimizationStats::default();

    stats.constant_folding = fold_constants(program);

    stats
}

#[cfg(test)]
mod tests;
