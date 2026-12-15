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
