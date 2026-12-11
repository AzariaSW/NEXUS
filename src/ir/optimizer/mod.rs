pub mod constant_folding;
pub mod constant_propagation;

pub use constant_folding::fold_constants;
pub use constant_propagation::propagate_constants;

use crate::ir::program::IrProgram;

/// Statistics collected while optimizing an IR program.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct OptimizationStats {
    pub constant_folding: usize,
    pub constant_propagation: usize,
}

/// Runs optimization passes until no further changes are made.
pub fn optimize(program: &mut IrProgram) -> OptimizationStats {
    let mut stats = OptimizationStats::default();

    loop {
        let folded = fold_constants(program);
        let propagated = propagate_constants(program);

        stats.constant_folding += folded;
        stats.constant_propagation += propagated;

        if folded == 0 && propagated == 0 {
            break;
        }
    }

    stats
}

#[cfg(test)]
mod tests;
