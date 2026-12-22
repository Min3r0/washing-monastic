//! Écran de fin de run : le jeu se fige, le moine tombe, un message
//! s'affiche, et le joueur valide pour recommencer.

use bevy::prelude::*;
use bevy::time::Real;

use super::RunState;
use crate::controls::{ConfirmIntent, ControlsSet};

/// Fige le jeu à la mort du moine et relance une run quand le joueur valide.
pub(super) struct GameOverPlugin;

impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RunState::GameOver),
            (freeze_time, spawn_game_over_screen),
        )
        .add_systems(OnExit(RunState::GameOver), unfreeze_time)
        .add_systems(
            Update,
            (
                reveal_game_over_screen,
                restart_on_confirm.after(ControlsSet),
            )
                .run_if(in_state(RunState::GameOver)),
        );
    }
}

/// L'écran de fin de run (fond assombri et textes).
///
/// Il reste caché un instant, le temps de voir le moine tomber.
#[derive(Component, Debug)]
pub struct GameOverScreen {
    /// Temps restant avant qu'il se montre, en secondes.
    hidden_for: f32,
}

/// Temps laissé à la chute du moine avant l'écran de fin, en secondes.
const REVEAL_DELAY: f32 = 1.6;

/// Fond noir à moitié transparent : on devine encore la salle derrière.
const BACKDROP_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.7);
// La police par défaut de Bevy n'a pas les lettres accentuées : les textes
// de cet écran s'en passent, en attendant une vraie police.

/// Rouge sombre du titre.
const TITLE_COLOR: Color = Color::srgb(0.85, 0.25, 0.2);
const TITLE_FONT_SIZE: f32 = 56.0;
const HINT_FONT_SIZE: f32 = 24.0;
/// Espace entre le titre et la consigne, en pixels.
const TEXT_GAP: f32 = 24.0;

/// Met le temps du jeu en pause : tout ce qui bouge selon le temps s'arrête
/// (moine, ennemis, projectiles, salles).
fn freeze_time(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn unfreeze_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

/// Affiche l'écran de fin. Il disparaît tout seul en quittant l'état
/// `GameOver`, grâce à `DespawnOnExit`.
fn spawn_game_over_screen(mut commands: Commands) {
    info!("Le moine est tombé");
    commands.spawn((
        GameOverScreen {
            hidden_for: REVEAL_DELAY,
        },
        Visibility::Hidden,
        DespawnOnExit(RunState::GameOver),
        BackgroundColor(BACKDROP_COLOR),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(TEXT_GAP),
            ..default()
        },
        children![
            (
                Text::new("Le moine est mort"),
                TextFont::from_font_size(TITLE_FONT_SIZE),
                TextColor(TITLE_COLOR),
            ),
            (
                Text::new("Espace ou (A) pour recommencer"),
                TextFont::from_font_size(HINT_FONT_SIZE),
            ),
        ],
    ));
}

/// Montre l'écran une fois le moine à terre. Le temps du jeu est figé : on
/// compte en temps réel.
fn reveal_game_over_screen(
    time: Res<Time<Real>>,
    mut screens: Query<(&mut GameOverScreen, &mut Visibility)>,
) {
    for (mut screen, mut visibility) in &mut screens {
        screen.hidden_for -= time.delta_secs();
        if screen.hidden_for <= 0.0 {
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}

/// Le joueur peut recommencer tout de suite, sans attendre l'écran.
fn restart_on_confirm(confirm: Res<ConfirmIntent>, mut next_state: ResMut<NextState<RunState>>) {
    if confirm.0 {
        info!("Nouvelle run");
        next_state.set(RunState::Playing);
    }
}
