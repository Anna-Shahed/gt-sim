use serde::{Deserialize, Serialize};

use crate::ids::ActionId;

/// Represents one action choice for every player in a game.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ActionProfile {
    actions: Vec<ActionId>,
}

impl ActionProfile {
    /// Creates an action profile.
    pub fn new(actions: Vec<ActionId>) -> Self {
        Self { actions }
    }

    /// Returns the action identifiers in player order.
    pub fn actions(&self) -> &[ActionId] {
        &self.actions
    }

    /// Returns the number of actions in the profile.
    pub fn len(&self) -> usize {
        self.actions.len()
    }

    /// Returns whether the profile is empty.
    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }
}
