use serde::{Deserialize, Serialize};

use crate::ids::ActionId;

/// Represents an action available to a player.
///
/// An action is a possible choice within a game.
/// It is not itself a strategy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Action {
    id: ActionId,
    name: String,
    description: Option<String>,
}

impl Action {
    /// Creates a new action without a description.
    pub fn new(
        id: ActionId,
        name: impl Into<String>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            description: None,
        }
    }

    /// Creates a new action with a description.
    pub fn with_description(
        id: ActionId,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            description: Some(description.into()),
        }
    }

    /// Returns the action identifier.
    pub fn id(&self) -> ActionId {
        self.id
    }

    /// Returns the action name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the optional action description.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
}
