use eframe::egui;

use gt_core::{
    Action,
    ActionId,
    ActionProfile,
    GameId,
    NormalFormGame,
    Payoff,
    PayoffEntry,
    Player,
    PlayerId,
};

// ------------------------------------------------------------
// GAME CONSTRUCTION
// ------------------------------------------------------------

/// Constructs the example Prisoner's Dilemma game.
///
/// The underlying game engine is not restricted to two players.
/// This is simply the first example displayed by the GUI.
fn build_prisoners_dilemma() -> NormalFormGame {
    let player_one = Player::new(
        PlayerId::new(1),
        "Player 01",
    );

    let player_two = Player::new(
        PlayerId::new(2),
        "Player 02",
    );

    let cooperate_one = Action::with_description(
        ActionId::new(1),
        "Cooperate",
        "Choose to cooperate with the other player.",
    );

    let defect_one = Action::with_description(
        ActionId::new(2),
        "Defect",
        "Choose not to cooperate with the other player.",
    );

    let cooperate_two = Action::with_description(
        ActionId::new(3),
        "Cooperate",
        "Choose to cooperate with the other player.",
    );

    let defect_two = Action::with_description(
        ActionId::new(4),
        "Defect",
        "Choose not to cooperate with the other player.",
    );

    let players = vec![
        player_one,
        player_two,
    ];

    let actions_by_player = vec![
        vec![
            cooperate_one.clone(),
            defect_one.clone(),
        ],
        vec![
            cooperate_two.clone(),
            defect_two.clone(),
        ],
    ];

    // Both players cooperate: (3, 3).
    let both_cooperate = PayoffEntry::new(
        ActionProfile::new(vec![
            cooperate_one.id(),
            cooperate_two.id(),
        ]),
        vec![
            Payoff::new(3.0).unwrap(),
            Payoff::new(3.0).unwrap(),
        ],
    );

    // Player 01 cooperates, Player 02 defects: (0, 5).
    let first_cooperates = PayoffEntry::new(
        ActionProfile::new(vec![
            cooperate_one.id(),
            defect_two.id(),
        ]),
        vec![
            Payoff::new(0.0).unwrap(),
            Payoff::new(5.0).unwrap(),
        ],
    );

    // Player 01 defects, Player 02 cooperates: (5, 0).
    let second_cooperates = PayoffEntry::new(
        ActionProfile::new(vec![
            defect_one.id(),
            cooperate_two.id(),
        ]),
        vec![
            Payoff::new(5.0).unwrap(),
            Payoff::new(0.0).unwrap(),
        ],
    );

    // Both players defect: (1, 1).
    let both_defect = PayoffEntry::new(
        ActionProfile::new(vec![
            defect_one.id(),
            defect_two.id(),
        ]),
        vec![
            Payoff::new(1.0).unwrap(),
            Payoff::new(1.0).unwrap(),
        ],
    );

    NormalFormGame::new(
        GameId::new(1),
        "Prisoner's Dilemma",
        players,
        actions_by_player,
        vec![
            both_cooperate,
            first_cooperates,
            second_cooperates,
            both_defect,
        ],
    )
    .expect("The Prisoner's Dilemma definition must be valid.")
}

// ------------------------------------------------------------
// APPLICATION STATE
// ------------------------------------------------------------

/// The main gt-sim desktop application.
struct GtSimApp {
    game: NormalFormGame,

    /// Index of the selected action for each player.
    selected_actions: [usize; 2],
}

impl Default for GtSimApp {
    fn default() -> Self {
        Self {
            game: build_prisoners_dilemma(),
            selected_actions: [0, 0],
        }
    }
}

// ------------------------------------------------------------
// APPLICATION ENTRY POINT
// ------------------------------------------------------------

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "gt-sim — Computational Game Theory Laboratory",
        options,
        Box::new(|_creation_context| {
            Ok(Box::new(GtSimApp::default()))
        }),
    )
}

// ------------------------------------------------------------
// APPLICATION UPDATE
// ------------------------------------------------------------

impl eframe::App for GtSimApp {
    fn update(
        &mut self,
        context: &egui::Context,
        _frame: &mut eframe::Frame,
    ) {
        context.set_visuals(egui::Visuals::dark());

        // Left navigation panel.
        egui::SidePanel::left("navigation")
            .exact_width(220.0)
            .show(context, |ui| {
                render_sidebar(ui);
            });

        // Main application workspace.
        egui::CentralPanel::default()
            .show(context, |ui| {
                render_main_panel(
                    ui,
                    &self.game,
                    &mut self.selected_actions,
                );
            });
    }
}

// ------------------------------------------------------------
// SIDEBAR
// ------------------------------------------------------------

fn render_sidebar(ui: &mut egui::Ui) {
    ui.add_space(12.0);

    ui.heading(
        egui::RichText::new("gt-sim")
            .size(28.0)
            .strong(),
    );

    ui.label(
        egui::RichText::new("COMPUTATIONAL GAME THEORY")
            .size(9.0)
            .color(egui::Color32::GRAY),
    );

    ui.add_space(28.0);

    ui.label(
        egui::RichText::new("WORKSPACE")
            .size(10.0)
            .strong()
            .color(egui::Color32::GRAY),
    );

    ui.add_space(8.0);

    ui.selectable_label(
        true,
        "  Laboratory",
    );

    ui.add_space(8.0);

    ui.label(
        egui::RichText::new("EXPLORATION")
            .size(10.0)
            .strong()
            .color(egui::Color32::GRAY),
    );

    ui.add_space(8.0);

    ui.label("  Game Library");
    ui.label("  Experiments");
    ui.label("  Results");

    ui.add_space(24.0);

    ui.separator();

    ui.add_space(12.0);

    ui.label(
        egui::RichText::new("ENGINE STATUS")
            .size(10.0)
            .strong()
            .color(egui::Color32::GRAY),
    );

    ui.add_space(8.0);

    ui.colored_label(
        egui::Color32::LIGHT_GREEN,
        "● Core initialized",
    );

    ui.label("Normal-form engine");
    ui.label("2 players");
    ui.label("4 payoff profiles");

    ui.add_space(20.0);

    ui.separator();

    ui.add_space(8.0);

    ui.label(
        egui::RichText::new("VERSION 0.1.0")
            .size(10.0)
            .color(egui::Color32::GRAY),
    );
}

// ------------------------------------------------------------
// MAIN WORKSPACE
// ------------------------------------------------------------

fn render_main_panel(
    ui: &mut egui::Ui,
    game: &NormalFormGame,
    selected_actions: &mut [usize; 2],
) {
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        ui.heading("Laboratory");

        ui.add_space(12.0);

        ui.label(
            egui::RichText::new("NORMAL-FORM GAME")
                .size(10.0)
                .color(egui::Color32::LIGHT_BLUE),
        );
    });

    ui.label(
        "Construct, inspect, and evaluate strategic interactions.",
    );

    ui.add_space(20.0);

    ui.separator();

    // Game information.
    ui.add_space(12.0);

    ui.heading(game.name());

    ui.label(
        "A two-player strategic interaction with two available actions per player.",
    );

    ui.add_space(20.0);

    // Action selection.
    ui.heading("01  |  Player decisions");

    ui.add_space(8.0);

    let player_one_actions = game
        .actions_for_player(0)
        .expect("Player 01 must have actions.");

    let player_two_actions = game
        .actions_for_player(1)
        .expect("Player 02 must have actions.");

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("PLAYER 01")
                    .strong()
                    .size(11.0),
            );

            egui::ComboBox::from_id_salt("player_one_action")
                .selected_text(
                    player_one_actions[selected_actions[0]].name(),
                )
                .width(180.0)
                .show_ui(ui, |ui| {
                    for (index, action) in
                        player_one_actions.iter().enumerate()
                    {
                        ui.selectable_value(
                            &mut selected_actions[0],
                            index,
                            action.name(),
                        );
                    }
                });
        });

        ui.add_space(40.0);

        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("PLAYER 02")
                    .strong()
                    .size(11.0),
            );

            egui::ComboBox::from_id_salt("player_two_action")
                .selected_text(
                    player_two_actions[selected_actions[1]].name(),
                )
                .width(180.0)
                .show_ui(ui, |ui| {
                    for (index, action) in
                        player_two_actions.iter().enumerate()
                    {
                        ui.selectable_value(
                            &mut selected_actions[1],
                            index,
                            action.name(),
                        );
                    }
                });
        });
    });

    ui.add_space(24.0);

    ui.separator();

    // Payoff matrix.
    ui.add_space(16.0);

    ui.heading("02  |  Payoff matrix");

    ui.label(
        "Each cell contains (Player 01 payoff, Player 02 payoff).",
    );

    ui.add_space(12.0);

    render_payoff_matrix(ui, game);

    ui.add_space(24.0);

    ui.separator();

    // Evaluate the selected profile.
    ui.add_space(16.0);

    ui.heading("03  |  Simulation outcome");

    let selected_profile = ActionProfile::new(vec![
        player_one_actions[selected_actions[0]].id(),
        player_two_actions[selected_actions[1]].id(),
    ]);

    let payoffs = game
        .evaluate(&selected_profile)
        .expect("The selected profile must exist in the payoff table.");

    ui.add_space(12.0);

    ui.horizontal(|ui| {
        ui.group(|ui| {
            ui.set_min_width(180.0);

            ui.label("PLAYER 01");

            ui.heading(
                format!("{:.2}", payoffs[0].value()),
            );

            ui.label(
                player_one_actions[selected_actions[0]].name(),
            );
        });

        ui.group(|ui| {
            ui.set_min_width(180.0);

            ui.label("PLAYER 02");

            ui.heading(
                format!("{:.2}", payoffs[1].value()),
            );

            ui.label(
                player_two_actions[selected_actions[1]].name(),
            );
        });
    });

    ui.add_space(16.0);

    ui.heading("Strategic interpretation");

    let player_one_action =
        player_one_actions[selected_actions[0]].name();

    let player_two_action =
        player_two_actions[selected_actions[1]].name();

    let interpretation = interpret_outcome(
        player_one_action,
        player_two_action,
    );

    ui.label(interpretation);

    ui.add_space(20.0);

    if ui.button("Reset decisions").clicked() {
        selected_actions[0] = 0;
        selected_actions[1] = 0;
    }
}

// ------------------------------------------------------------
// PAYOFF MATRIX RENDERING
// ------------------------------------------------------------

fn render_payoff_matrix(
    ui: &mut egui::Ui,
    game: &NormalFormGame,
) {
    let player_one_actions = game
        .actions_for_player(0)
        .expect("Player 01 must have actions.");

    let player_two_actions = game
        .actions_for_player(1)
        .expect("Player 02 must have actions.");

    egui::Grid::new("payoff_matrix")
        .striped(true)
        .spacing([28.0, 14.0])
        .show(ui, |ui| {
            ui.label("");

            for action in player_two_actions {
                ui.label(
                    egui::RichText::new(action.name())
                        .strong(),
                );
            }

            ui.end_row();

            for player_one_action in player_one_actions {
                ui.label(
                    egui::RichText::new(player_one_action.name())
                        .strong(),
                );

                for player_two_action in player_two_actions {
                    let profile = ActionProfile::new(vec![
                        player_one_action.id(),
                        player_two_action.id(),
                    ]);

                    let payoffs = game
                        .evaluate(&profile)
                        .expect("Every action profile must have a payoff.");

                    ui.label(
                        format!(
                            "({:.1}, {:.1})",
                            payoffs[0].value(),
                            payoffs[1].value(),
                        ),
                    );
                }

                ui.end_row();
            }
        });
}

// ------------------------------------------------------------
// STRATEGIC INTERPRETATION
// ------------------------------------------------------------

fn interpret_outcome(
    player_one_action: &str,
    player_two_action: &str,
) -> &'static str {
    match (player_one_action, player_two_action) {
        ("Cooperate", "Cooperate") => {
            "Both players cooperate. This produces the highest combined \
             payoff, but each player has an individual incentive to defect."
        }

        ("Defect", "Defect") => {
            "Both players defect. This is the unique pure-strategy \
             Nash equilibrium of this Prisoner's Dilemma."
        }

        ("Defect", "Cooperate") => {
            "Player 01 defects while Player 02 cooperates. Player 01 \
             receives the higher payoff in this outcome."
        }

        ("Cooperate", "Defect") => {
            "Player 02 defects while Player 01 cooperates. Player 02 \
             receives the higher payoff in this outcome."
        }

        _ => "The selected action profile has been evaluated.",
    }
}
