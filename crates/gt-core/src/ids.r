
use serde::{Deserialize, Serialize};
use std::fmt;

/// Generates a strongly typed numeric identifier.
macro_rules! define_id {
    ($name:ident, $description:literal) => {
        #[doc = $description]
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            Serialize,
            Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(u32);

        impl $name {
            /// Creates a new identifier.
            pub const fn new(value: u32) -> Self {
                Self(value)
            }

            /// Returns the underlying numeric identifier.
            pub const fn value(self) -> u32 {
                self.0
            }
        }

        impl From<u32> for $name {
            fn from(value: u32) -> Self {
                Self::new(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "{}", self.0)
            }
        }
    };
}

define_id!(
    PlayerId,
    "Identifies a player within a game."
);

define_id!(
    ActionId,
    "Identifies an available action within a game."
);

define_id!(
    StrategyId,
    "Identifies a strategy within a game."
);

define_id!(
    GameId,
    "Identifies a game instance."
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_preserve_their_values() {
        let player = PlayerId::new(4);
        let action = ActionId::new(2);

        assert_eq!(player.value(), 4);
        assert_eq!(action.value(), 2);
    }

    #[test]
    fn identifiers_support_display() {
        let player = PlayerId::new(7);

        assert_eq!(player.to_string(), "7");
    }

    #[test]
    fn identifiers_can_be_used_in_hash_collections() {
        use std::collections::HashSet;

        let mut players = HashSet::new();

        players.insert(PlayerId::new(1));
        players.insert(PlayerId::new(2));
        players.insert(PlayerId::new(1));

        assert_eq!(players.len(), 2);
    }
}
