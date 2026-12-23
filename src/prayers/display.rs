//! Les deux prières à l'écran, à droite de la jauge de foi : leur icône, la
//! touche, le prix, et ce qu'il reste de leur effet. L'icône est grise tant
//! que la foi manque.

use bevy::prelude::*;

use super::{Blessing, EquippedPrayers, Prayer, PrayerSet, protection};
use crate::combat::Health;
use crate::controls::{InputDevice, PRAYER_SLOTS};
use crate::faith::Faith;
use crate::player::Player;
use crate::sprites::{Clip, ClipLoader, PRAYER_SHEETS, Pivot};

/// Affiche les prières emportées.
pub(super) struct DisplayPlugin;

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PrayerIcons>()
            .add_systems(Startup, spawn_slots)
            .add_systems(
                Update,
                (
                    write_keys.run_if(resource_changed::<InputDevice>),
                    write_labels.run_if(resource_changed::<EquippedPrayers>),
                    show_icons,
                    show_time_left,
                )
                    .after(PrayerSet),
            );
    }
}

/// Bord gauche des cases : juste après la jauge de foi, en pixels.
const SLOTS_LEFT: f32 = 136.0;
/// Marge en bas de la fenêtre, comme la jauge de foi.
const SLOTS_BOTTOM: f32 = 12.0;
/// Largeur d'une case : de quoi écrire le nom le plus long.
const SLOT_WIDTH: f32 = 100.0;
/// Espace entre deux lignes d'une case.
const LINE_GAP: f32 = 3.0;
const FONT_SIZE: f32 = 14.0;
/// Taille de la barre de temps restant.
const TIME_BAR_SIZE: Vec2 = Vec2::new(80.0, 5.0);
const TIME_BAR_BACKGROUND: Color = Color::srgba(0.05, 0.03, 0.05, 0.8);
/// Le doré des prières.
const GOLD: Color = Color::srgb(0.95, 0.85, 0.45);

/// L'icône de la case `slot`.
#[derive(Component, Debug)]
pub(super) struct SlotIcon {
    slot: usize,
    /// Ce que l'icône montre : quelle prière, et si on peut la payer.
    pub(super) shown: Option<(Prayer, bool)>,
}

/// La touche qui récite la prière de la case.
#[derive(Component, Debug)]
pub(super) struct SlotKey(usize);

/// Le nom et le prix de la prière de la case.
#[derive(Component, Debug)]
struct SlotLabel(usize);

/// Ce qu'il reste de l'effet de la prière de la case.
#[derive(Component, Debug)]
struct SlotTimeBar(usize);

/// L'icône de chaque prière, dans l'ordre de [`Prayer::ALL`].
#[derive(Resource)]
struct PrayerIcons([Clip; Prayer::ALL.len()]);

impl FromWorld for PrayerIcons {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(PRAYER_SHEETS, Pivot::Center);
        Self(Prayer::ALL.map(|prayer| clips.clip(prayer.icon_name())))
    }
}

impl PrayerIcons {
    fn of(&self, prayer: Prayer) -> Option<&Clip> {
        let index = Prayer::ALL.iter().position(|other| *other == prayer)?;
        self.0.get(index)
    }
}

/// Crée les cases une fois pour toutes : elles suivent le moine de chaque run.
fn spawn_slots(mut commands: Commands, icons: Res<PrayerIcons>) {
    let [any_icon, ..] = &icons.0;
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(SLOTS_LEFT),
            bottom: Val::Px(SLOTS_BOTTOM),
            ..default()
        })
        .with_children(|row| {
            for slot in 0..PRAYER_SLOTS {
                row.spawn(Node {
                    width: Val::Px(SLOT_WIDTH),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(LINE_GAP),
                    ..default()
                })
                .with_children(|column| {
                    column.spawn((
                        SlotKey(slot),
                        Text::default(),
                        TextFont::from_font_size(FONT_SIZE),
                    ));
                    column.spawn((SlotIcon { slot, shown: None }, any_icon.ui_node()));
                    column.spawn(time_bar(slot));
                    column.spawn((
                        SlotLabel(slot),
                        Text::default(),
                        TextFont::from_font_size(FONT_SIZE),
                        TextColor(GOLD),
                        TextLayout::justify(Justify::Center),
                    ));
                });
            }
        });
}

/// La barre de temps restant, cachée tant que la prière n'agit pas.
fn time_bar(slot: usize) -> impl Bundle {
    (
        Node {
            width: Val::Px(TIME_BAR_SIZE.x),
            height: Val::Px(TIME_BAR_SIZE.y),
            ..default()
        },
        BackgroundColor(TIME_BAR_BACKGROUND),
        children![(
            SlotTimeBar(slot),
            Node {
                width: Val::Percent(0.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(GOLD),
        )],
    )
}

fn write_keys(device: Res<InputDevice>, mut keys: Query<(&SlotKey, &mut Text)>) {
    for (key, mut text) in &mut keys {
        device.prayer_key(key.0).clone_into(&mut text.0);
    }
}

fn write_labels(equipped: Res<EquippedPrayers>, mut labels: Query<(&SlotLabel, &mut Text)>) {
    for (label, mut text) in &mut labels {
        if let Some(prayer) = equipped.get(label.0) {
            text.0 = format!("{}\n{} foi", prayer.label(), prayer.cost());
        }
    }
}

fn show_icons(
    icons: Res<PrayerIcons>,
    equipped: Res<EquippedPrayers>,
    monks: Query<&Faith, With<Player>>,
    mut slots: Query<(&mut SlotIcon, &mut ImageNode)>,
) {
    let faith = monks.iter().next().map_or(0, Faith::current);
    for (mut icon, mut image) in &mut slots {
        let wanted = equipped
            .get(icon.slot)
            .map(|prayer| (prayer, faith >= prayer.cost()));
        if wanted == icon.shown {
            continue;
        }
        icon.shown = wanted;
        if let Some((prayer, affordable)) = wanted
            && let Some(clip) = icons.of(prayer)
        {
            // Deux images par icône : en couleur, puis grise.
            *image = clip.ui_image();
            clip.show_gauge(&mut image, if affordable { 1.0 } else { 0.0 });
        }
    }
}

/// Règle les barres sur le temps ou les coups qu'il reste à chaque effet.
fn show_time_left(
    equipped: Res<EquippedPrayers>,
    monks: Query<(&Health, Option<&Blessing>), With<Player>>,
    mut bars: Query<(&SlotTimeBar, &mut Node)>,
) {
    let monk = monks.iter().next();
    for (bar, mut node) in &mut bars {
        let left = match (equipped.get(bar.0), monk) {
            (Some(Prayer::Blessing), Some((_, blessing))) => {
                blessing.map_or(0.0, Blessing::fraction)
            }
            (Some(Prayer::Protection), Some((health, _))) => {
                f32::from(health.shield()) / f32::from(protection::SHIELD_HITS)
            }
            _ => 0.0,
        };
        let width = Val::Percent(left * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
}
