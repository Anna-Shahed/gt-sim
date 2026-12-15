use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::actions::Action;
use crate::games::normal_form::{
    ActionProfile,
    GameError,
    PayoffEntry,
};
use crate::ids::{ActionId, GameId};
use crate::math::Payoff;
use crate::players::Player;

/// Represents a finite normal-form strategic game.
///
/// Each player has a finite set of available actions. Every possible
/// combination of actions must have an associated payoff vector.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalFormGame {
    id: GameId,
    name: String,
    players: Vec<crate::players::Player>,
    actions_by_player: Vec<Vec<Action>>,
    payoff_entries: HashMap<ActionProfile, Vec<Payoff>>,
}

impl NormalFormGame {
    /// Creates and validates a normal-form game.
    ///
    /// # Errors
    ///
    /// Returns an error if names, identifiers, action sets, payoff
    /// vectors, or action profiles are invalid, or if the payoff
    /// table is incomplete.
    pub fn new(
        id: GameId,
        name: impl Into<String>,
        players: Vec<crate::players::Player>,
        actions_by_player: Vec<Vec<Action>>,
        entries: Vec<PayoffEntry>,
    ) -> Result<Self, GameError> {
        let name = name.into();

        if name.trim().is_empty() {
            return Err(GameError::EmptyName { kind: "game" });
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
                return Err(GameError::EmptyName { kind: "player" });
            }

            if !player_ids.insert(player.id()) {
                return Err(GameError::DuplicatePlayerId {
                    id: player.id().value(),
                });
            }
        }

        let mut action_ids = HashSet::new();
        let mut expected_profiles = 1_usize;

        for (player_index, actions) in actions_by_player.iter().enumerate() {
            if actions.is_empty() {
                return Err(GameError::PlayerHasNoActions {
                    player_index,
                });
            }

            expected_profiles = expected_profiles
                .checked_mul(actions.len())
                .ok_or(GameError::ProfileCountOverflow)?;

            for action in actions {
                if action.name().trim().is_empty() {
                    return Err(GameError::EmptyName { kind: "action" });
                }

                if !action_ids.insert(action.id()) {
                    return Err(GameError::DuplicateActionId {
                        id: action.id().value(),
                    });
                }
            }
        }

        let mut payoff_entries = HashMap::new();

        for entry in entries {
            let profile = entry.profile();

            if profile.len() != players.len() {
                return Err(GameError::InvalidProfileLength {
                    expected: players.len(),
                    actual: profile.len(),
                });
            }

            for (player_index, action_id) in
                profile.actions().iter().enumerate()
            {
                let action_is_available = actions_by_player[player_index]
                    .iter()
                    .any(|action| action.id() == *action_id);

                if !action_is_available {
                    return Err(GameError::InvalidProfileAction {
                        player_index,
                        action_id: action_id.value(),
                    });
                }
            }

            if entry.payoffs().len() != players.len() {
                return Err(GameError::PayoffCountMismatch {
                    expected: players.len(),
                    actual: entry.payoffs().len(),
                });
            }

            if payoff_entries
                .insert(profile.clone(), entry.payoffs().to_vec())
                .is_some()
            {
                return Err(GameError::DuplicateProfile);
            }
        }

        if payoff_entries.len() != expected_profiles {
            return Err(GameError::IncompletePayoffTable {
                expected: expected_profiles,
                actual: payoff_entries.len(),
            });
        }

        Ok(Self {
            id,
            name,
            players,
            actions_by_player,
            payoff_entries,
        })
    }

    /// Returns the game's identifier.
    #[must_use]
    pub const fn id(&self) -> GameId {
        self.id
    }

    /// Returns the game's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the number of players.
    #[must_use]
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Returns the number of payoff entries.
    #[must_use]
    pub fn payoff_entry_count(&self) -> usize {
        self.payoff_entries.len()
    }

    /// Returns the players' available actions.
    #[must_use]
    pub fn actions_for_player(
        &self,
        player_index: usize,
    ) -> Option<&[Action]> {
        self.actions_by_player
            .get(player_index)
            .map(Vec::as_slice)
    }

    /// Evaluates an action profile and returns its payoff vector.
    ///
    /// # Errors
    ///
    /// Returns an error if the profile has the wrong number of
    /// actions, contains an unavailable action, or has no payoff entry.
    pub fn evaluate(
        &self,
        profile: &ActionProfile,
    ) -> Result<&[Payoff], GameError> {
        if profile.len() != self.players.len() {
            return Err(GameError::InvalidProfileLength {
                expected: self.players.len(),
                actual: profile.len(),
            });
        }

        for (player_index, action_id) in
            profile.actions().iter().enumerate()
        {
            let action_is_available = self.actions_by_player[player_index]
                .iter()
                .any(|action| action.id() == *action_id);

            if !action_is_available {
                return Err(GameError::InvalidProfileAction {
                    player_index,
                    action_id: action_id.value(),
                });
            }
        }

        self.payoff_entries
            .get(profile)
            .map(Vec::as_slice)
            .ok_or(GameError::ProfileNotFound)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    use crate::ids::{ActionId, GameId, PlayerId};

    fn build_test_game(
        entries: Vec<PayoffEntry>,
    ) -> Result<NormalFormGame, GameError> {
        let players = vec![
            Player::new(PlayerId::new(1), "Player 01"),
            Player::new(PlayerId::new(2), "Player 02"),
        ];

        let actions_by_player = vec![
            vec![
                Action::new(ActionId::new(1), "Cooperate"),
                Action::new(ActionId::new(2), "Defect"),
            ],
            vec![
                Action::new(ActionId::new(3), "Cooperate"),
                Action::new(ActionId::new(4), "Defect"),
            ],
        ];

        NormalFormGame::new(
            GameId::new(1),
            "Test Game",
            players,
            actions_by_player,
            entries,
        )
    }

    fn valid_entries() -> Vec<PayoffEntry> {
        vec![
            PayoffEntry::new(
                ActionProfile::new(vec![
                    ActionId::new(1),
                    ActionId::new(3),
                ]),
                vec![
                    Payoff::new(3.0).unwrap(),
                    Payoff::new(3.0).unwrap(),
                ],
            ),
            PayoffEntry::new(
                ActionProfile::new(vec![
                    ActionId::new(1),
                    ActionId::new(4),
                ]),
                vec![
                    Payoff::new(0.0).unwrap(),
                    Payoff::new(5.0).unwrap(),
                ],
            ),
            PayoffEntry::new(
                ActionProfile::new(vec![
                    ActionId::new(2),
                    ActionId::new(3),
                ]),
                vec![
                    Payoff::new(5.0).unwrap(),
                    Payoff::new(0.0).unwrap(),
                ],
            ),
            PayoffEntry::new(
                ActionProfile::new(vec![
                    ActionId::new(2),
                    ActionId::new(4),
                ]),
                vec![
                    Payoff::new(1.0).unwrap(),
                    Payoff::new(1.0).unwrap(),
                ],
            ),
        ]
    }

    #[test]
    fn valid_game_can_be_created() {
        let game = build_test_game(valid_entries()).unwrap();

        assert_eq!(game.player_count(), 2);
        assert_eq!(game.payoff_entry_count(), 4);
        assert_eq!(game.name(), "Test Game");
    }

    #[test]
    fn game_evaluates_payoffs_correctly() {
        let game = build_test_game(valid_entries()).unwrap();

        let profile = ActionProfile::new(vec![
            ActionId::new(2),
            ActionId::new(4),
        ]);

        let payoffs = game.evaluate(&profile).unwrap();

        assert_eq!(payoffs[0].value(), 1.0);
        assert_eq!(payoffs[1].value(), 1.0);
    }

    #[test]
    fn incomplete_payoff_table_is_rejected() {
        let mut entries = valid_entries();

        entries.pop();

        let result = build_test_game(entries);

        assert!(matches!(
            result,
            Err(GameError::IncompletePayoffTable {
                expected: 4,
                actual: 3,
            })
        ));
    }

    #[test]
    fn duplicate_profiles_are_rejected() {
        let mut entries = valid_entries();

        entries.push(entries[0].clone());

        let result = build_test_game(entries);

        assert_eq!(
            result.unwrap_err(),
            GameError::DuplicateProfile
        );
    }
}
