//! Barre de vie du boss, en haut au centre de l'écran, avec son nom.
//!
//! Elle apparaît avec le boss et disparaît avec lui.

use bevy::prelude::*;

use super::{BOSS_NAME, Boss};
use crate::combat::Health;
use crate::run::RunScoped;

/// Le bloc « nom + barre » du boss.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct BossHealthBar;

/// La partie colorée de la barre : sa largeur suit la vie du boss.
#[derive(Component, Debug)]
pub struct BossHealthBarFill;

/// Distance entre le haut de la fenêtre et le nom du boss, en pixels.
const BAR_TOP: f32 = 12.0;
const BAR_WIDTH: f32 = 420.0;
const BAR_HEIGHT: f32 = 18.0;
/// Espace entre le nom et la barre.
const NAME_GAP: f32 = 4.0;
const NAME_FONT_SIZE: f32 = 22.0;
/// Fond sombre : la vie perdue.
const BAR_BACKGROUND_COLOR: Color = Color::srgb(0.15, 0.1, 0.05);
/// Or de la vie restante, comme les maléfices du boss.
const BAR_FILL_COLOR: Color = Color::srgb(0.9, 0.62, 0.15);

/// Affiche la barre quand un boss apparaît.
pub(super) fn spawn_boss_health_bar(
    mut commands: Commands,
    new_bosses: Query<(), Added<Boss>>,
    bars: Query<(), With<BossHealthBar>>,
) {
    if new_bosses.is_empty() || !bars.is_empty() {
        return;
    }
    commands.spawn((
        BossHealthBar,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(BAR_TOP),
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(NAME_GAP),
            ..default()
        },
        children![
            (
                Text::new(BOSS_NAME),
                TextFont::from_font_size(NAME_FONT_SIZE),
            ),
            (
                Node {
                    width: Val::Px(BAR_WIDTH),
                    height: Val::Px(BAR_HEIGHT),
                    ..default()
                },
                BackgroundColor(BAR_BACKGROUND_COLOR),
                children![(
                    BossHealthBarFill,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(BAR_FILL_COLOR),
                )],
            ),
        ],
    ));
}

/// Met la barre à jour quand la vie du boss change.
pub(super) fn update_boss_health_bar(
    bosses: Query<&Health, (With<Boss>, Changed<Health>)>,
    mut fills: Query<&mut Node, With<BossHealthBarFill>>,
) {
    let Some(health) = bosses.iter().next() else {
        return;
    };
    for mut fill in &mut fills {
        fill.width = Val::Percent(health.fraction() * 100.0);
    }
}

/// Retire la barre quand il n'y a plus de boss.
pub(super) fn remove_boss_health_bar(
    mut commands: Commands,
    bosses: Query<(), With<Boss>>,
    bars: Query<Entity, With<BossHealthBar>>,
) {
    if !bosses.is_empty() {
        return;
    }
    for bar in &bars {
        commands.entity(bar).despawn();
    }
}
