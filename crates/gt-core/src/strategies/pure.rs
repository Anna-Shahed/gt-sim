use serde::{Deserialize, Serialize};

use crate::ids::{ActionId, StrategyId};

/// A pure strategy that selects one action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PureStrategy {
    id: StrategyId,
    action: ActionId,
}

impl PureStrategy {
    /// Creates a pure strategy.
    pub fn new(id: StrategyId, action: ActionId) -> Self {
        Self {
            id,
            action,
        }
    }

    /// Returns the strategy identifier.
    pub fn id(&self) -> StrategyId {
        self.id
    }

    /// Returns the selected action identifier.
    pub fn action(&self) -> ActionId {
        self.action
    }
}
