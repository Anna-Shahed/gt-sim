use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::actions::Action;
use crate::games::normal_form::error::GameError;
use crate::games::normal_form::payoff_table::PayoffEntry;
use crate::games::normal_form::profile::ActionProfile;
use crate::ids::{GameId, PlayerId};
use crate::players::Player;
use crate::math::Payoff;

/// Represents a finite normal-form strategic game.
///
/// Each player has an action set, and every possible action profile
/// has an associated payoff for every player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormalFormGame {
    id: GameId,
    name: String,
    players: Vec<Player>,
    actions_by_player: Vec<Vec<Action>>,
    payoff_table: HashMap<ActionProfile, Vec<Payoff>>,
}

impl NormalFormGame {
    /// Creates and validates a normal-form game.
    pub fn new(
        id: GameId,
        name: impl Into<String>,
        players: Vec<Player>,
        actions_by_player: Vec<Vec<Action>>,
        payoff_entries: Vec<PayoffEntry>,
    ) -> Result<Self, GameError> {
        let name = name.into();

        if name.trim().is_empty() {
            return Err(GameError::EmptyName {
                kind: "game",
            });
        }

        if players.is_empty() {
            return Err(GameError::NoPlayers);
        }

        if actions_by_player.len() != players.len() {
            return Err(GameError::PlayerActionSetCountMismatch {
                expected: players.len(),
                actual: actions_by_player.len(),
            });
        }

        let mut player_ids = HashSet::new();

        for player in &players {
            if player.name().trim().is_empty() {
                return Err(GameError::EmptyName {
                    kind: "player",
                });
            }

            if !player_ids.insert(player.id()) {
                return Err(GameError::DuplicatePlayerId {
                    id: player.id().value(),
                });
            }
        }

        let mut action_ids = HashSet::new();

        for (player_index, actions) in
            actions_by_player.iter().enumerate()
        {
            if actions.is_empty() {
                return Err(GameError::PlayerHasNoActions {
                    player_index,
                });
            }

            for action in actions {
                if action.name().trim().is_empty() {
                    return Err(GameError::EmptyName {
                        kind: "action",
                    });
                }

                if !action_ids.insert(action.id()) {
                    return Err(GameError::DuplicateActionId {
                        id: action.id().value(),
                    });
                }
            }
        }

        // Calculate the number of possible action profiles.
        let expected_profiles = actions_by_player
            .iter()
            .try_fold(1usize, |total, actions| {
                total.checked_mul(actions.len())
            })
            .ok_or(GameError::ProfileCountOverflow)?;

        let mut payoff_table = HashMap::new();

        for entry in payoff_entries {
            let profile = entry.profile();
            let payoffs = entry.payoffs();

            if profile.len() != players.len() {
                return Err(GameError::InvalidProfileLength {
                    expected: players.len(),
                    actual: profile.len(),
                });
            }

            for (player_index, action_id) in
                profile.actions().iter().enumerate()
            {
                let action_exists = actions_by_player[player_index]
                    .iter()
                    .any(|action| action.id() == *action_id);

                if !action_exists {
                    return Err(GameError::InvalidProfileAction {
                        player_index,
                        action_id: action_id.value(),
                    });
                }
            }

            if payoffs.len() != players.len() {
                return Err(GameError::PayoffCountMismatch {
                    expected: players.len(),
                    actual: payoffs.len(),
                });
            }

            if payoff_table
                .insert(profile.clone(), payoffs.to_vec())
                .is_some()
            {
                return Err(GameError::DuplicateProfile);
            }
        }

        if payoff_table.len() != expected_profiles {
            return Err(GameError::IncompletePayoffTable {
                expected: expected_profiles,
                actual: payoff_table.len(),
            });
        }

        Ok(Self {
            id,
            name,
            players,
            actions_by_player,
            payoff_table,
        })
    }

    /// Returns the game identifier.
    pub fn id(&self) -> GameId {
        self.id
    }

    /// Returns the game name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns all players.
    pub fn players(&self) -> &[Player] {
        &self.players
    }

    /// Returns the action set for a player by index.
    pub fn actions_for_player(
        &self,
        player_index: usize,
    ) -> Option<&[Action]> {
        self.actions_by_player
            .get(player_index)
            .map(Vec::as_slice)
    }

    /// Returns the number of players.
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Returns the number of payoff entries.
    pub fn payoff_entry_count(&self) -> usize {
        self.payoff_table.len()
    }

    /// Evaluates an action profile and returns its payoff vector.
    pub fn evaluate(
        &self,
        profile: &ActionProfile,
    ) -> Result<&[Payoff], GameError> {
        self.payoff_table
            .get(profile)
            .map(Vec::as_slice)
            .ok_or(GameError::ProfileNotFound)
    }
}
