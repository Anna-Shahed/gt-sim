use serde::{Deserialize, Serialize};

use crate::error::MathError;
use crate::ids::StrategyId;
use crate::math::ProbabilityDistribution;

/// A mixed strategy assigning probabilities to available actions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MixedStrategy {
    id: StrategyId,
    probabilities: ProbabilityDistribution,
}

impl MixedStrategy {
    /// Creates a mixed strategy from a validated probability vector.
    pub fn new(
        id: StrategyId,
        probabilities: Vec<f64>,
    ) -> Result<Self, MathError> {
        let probabilities =
            ProbabilityDistribution::new(probabilities)?;

        Ok(Self {
            id,
            probabilities,
        })
    }

    /// Returns the strategy identifier.
    pub fn id(&self) -> StrategyId {
        self.id
    }

    /// Returns the probability distribution.
    pub fn probabilities(&self) -> &ProbabilityDistribution {
        &self.probabilities
    }
}
