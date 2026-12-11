pub mod constant_folding;
pub mod constant_propagation;
pub mod dead_code_elimination;

pub use constant_folding::fold_constants;
pub use constant_propagation::propagate_constants;
pub use dead_code_elimination::eliminate_dead_code;

use crate::ir::program::IrProgram;

/// Statistics collected while optimizing an IR program.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct OptimizationStats {
    pub constant_folding: usize,
    pub constant_propagation: usize,
    pub dead_code_elimination: usize,
}

/// Runs optimization passes until no further changes are made.
pub fn optimize(program: &mut IrProgram) -> OptimizationStats {
    let mut stats = OptimizationStats::default();

    loop {
        let folded = fold_constants(program);
        let propagated = propagate_constants(program);
        let eliminated = eliminate_dead_code(program);

        stats.constant_folding += folded;
        stats.constant_propagation += propagated;
        stats.dead_code_elimination += eliminated;

        if folded == 0 && propagated == 0 && eliminated == 0 {
            break;
        }
    }

    stats
}

#[cfg(test)]
mod tests;
