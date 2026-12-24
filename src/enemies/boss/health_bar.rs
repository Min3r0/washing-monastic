//! Barre de vie du boss, en haut au centre de l'écran, avec son nom.
//!
//! Elle apparaît avec le boss et disparaît avec lui.

use bevy::prelude::*;

use super::Boss;
use crate::combat::Health;
use crate::run::RunScoped;
use crate::sprites::{Clip, ClipLoader, Pivot, UI_SHEETS};

/// Le bloc « nom + barre » du boss.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct BossHealthBar;

/// La jauge : son image suit la vie du boss.
#[derive(Component, Debug)]
pub struct BossHealthBarFill;

/// Les images de la jauge, de pleine à vide.
#[derive(Resource)]
pub(super) struct BossGauge(Clip);

impl FromWorld for BossGauge {
    fn from_world(world: &mut World) -> Self {
        Self(
            ClipLoader::new(world)
                .load(UI_SHEETS, Pivot::Center)
                .clip("barre-de-vie-boss"),
        )
    }
}

/// Distance entre le haut de la fenêtre et le nom du boss, en pixels.
const BAR_TOP: f32 = 8.0;
/// Espace entre le nom et la barre.
const NAME_GAP: f32 = 0.0;
const NAME_FONT_SIZE: f32 = 22.0;

/// Affiche la barre quand un boss apparaît.
pub(super) fn spawn_boss_health_bar(
    mut commands: Commands,
    gauge: Res<BossGauge>,
    new_bosses: Query<&Boss, Added<Boss>>,
    bars: Query<(), With<BossHealthBar>>,
) {
    let Some(boss) = new_bosses.iter().next().filter(|_| bars.is_empty()) else {
        return;
    };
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
                Text::new(boss.name),
                TextFont::from_font_size(NAME_FONT_SIZE),
            ),
            (BossHealthBarFill, gauge.0.ui_node()),
        ],
    ));
}

/// Met la barre à jour quand la vie du boss change.
pub(super) fn update_boss_health_bar(
    gauge: Res<BossGauge>,
    bosses: Query<&Health, (With<Boss>, Changed<Health>)>,
    mut fills: Query<&mut ImageNode, With<BossHealthBarFill>>,
) {
    let Some(health) = bosses.iter().next() else {
        return;
    };
    for mut fill in &mut fills {
        gauge.0.show_gauge(&mut fill, health.fraction());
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
