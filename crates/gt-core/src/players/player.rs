use serde::{Deserialize, Serialize};

use crate::ids::PlayerId;

/// Represents a participant in a strategic game.
///
/// A player is a domain entity. It does not contain an agent's
/// internal state, beliefs, learning algorithm, or policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    id: PlayerId,
    name: String,
}

impl Player {
    /// Creates a new player.
    pub fn new(id: PlayerId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
        }
    }

    /// Returns the player's unique identifier.
    pub fn id(&self) -> PlayerId {
        self.id
    }

    /// Returns the player's name.
    pub fn name(&self) -> &str {
        &self.name
    }
}
