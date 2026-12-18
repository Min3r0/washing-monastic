//! Barre de vie du moine, en haut à gauche, sous la graine de l'étage.

use bevy::prelude::*;

use super::Player;
use crate::combat::Health;

/// La partie rouge de la barre : sa largeur suit la vie restante.
#[derive(Component, Debug)]
pub struct HealthBarFill;

/// Le texte « Vie : 5 / 6 » à côté de la barre.
#[derive(Component, Debug)]
pub struct HealthLabel;

/// Distance entre le haut de la fenêtre et la barre (sous la graine), en pixels.
const BAR_TOP: f32 = 44.0;
/// Marge à gauche, alignée sur le texte de la graine.
const BAR_LEFT: f32 = 12.0;
const BAR_WIDTH: f32 = 200.0;
const BAR_HEIGHT: f32 = 16.0;
/// Espace entre la barre et le texte.
const BAR_GAP: f32 = 10.0;
const LABEL_FONT_SIZE: f32 = 18.0;
/// Fond sombre de la barre : la vie perdue.
const BAR_BACKGROUND_COLOR: Color = Color::srgb(0.2, 0.08, 0.08);
/// Rouge de la vie restante.
const BAR_FILL_COLOR: Color = Color::srgb(0.8, 0.15, 0.15);

/// Crée la barre une fois pour toutes : elle suit le moine de chaque run.
pub(super) fn spawn_health_bar(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(BAR_TOP),
            left: Val::Px(BAR_LEFT),
            align_items: AlignItems::Center,
            column_gap: Val::Px(BAR_GAP),
            ..default()
        },
        children![
            (
                Node {
                    width: Val::Px(BAR_WIDTH),
                    height: Val::Px(BAR_HEIGHT),
                    ..default()
                },
                BackgroundColor(BAR_BACKGROUND_COLOR),
                children![(
                    HealthBarFill,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(BAR_FILL_COLOR),
                )],
            ),
            (
                HealthLabel,
                Text::new(""),
                TextFont::from_font_size(LABEL_FONT_SIZE),
            ),
        ],
    ));
}

/// Met la barre à jour quand la vie du moine change (ou qu'un nouveau moine
/// apparaît, ce qui compte aussi comme un changement pour Bevy).
pub(super) fn update_health_bar(
    players: Query<&Health, (With<Player>, Changed<Health>)>,
    mut fills: Query<&mut Node, With<HealthBarFill>>,
    mut labels: Query<&mut Text, With<HealthLabel>>,
) {
    let Some(health) = players.iter().next() else {
        return;
    };
    for mut fill in &mut fills {
        fill.width = Val::Percent(health.fraction() * 100.0);
    }
    for mut label in &mut labels {
        label.0 = health_text(*health);
    }
}

/// Texte affiché à côté de la barre.
fn health_text(health: Health) -> String {
    format!("Vie : {} / {}", health.current(), health.max())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_shows_current_and_max_health() {
        let mut health = Health::new(6.0);
        health.take_damage(2.0);
        assert_eq!(health_text(health), "Vie : 4 / 6");
    }

    #[test]
    fn bar_follows_the_monk_health() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_health_bar)
            .add_systems(Update, update_health_bar);
        let mut health = Health::new(4.0);
        health.take_damage(1.0);
        app.world_mut().spawn((Player, health));

        app.update();

        let world = app.world_mut();
        let widths: Vec<Val> = world
            .query_filtered::<&Node, With<HealthBarFill>>()
            .iter(world)
            .map(|node| node.width)
            .collect();
        assert_eq!(widths, vec![Val::Percent(75.0)]);
        let labels: Vec<String> = world
            .query_filtered::<&Text, With<HealthLabel>>()
            .iter(world)
            .map(|text| text.0.clone())
            .collect();
        assert_eq!(labels, vec!["Vie : 3 / 4".to_string()]);
    }
}
