//! Le panneau en bas de l'écran : ce qu'il y a devant le moine, et la touche
//! pour s'en servir.
//!
//! La police par défaut de Bevy n'a pas les lettres accentuées : ces textes
//! s'en passent, en attendant une vraie police.

use bevy::prelude::*;

use super::stations::{NearbyStation, Station};
use crate::combat::EquippedWeapon;
use crate::penances::Penances;
use crate::prayers::EquippedPrayers;
use crate::run::RunScoped;

/// Le panneau.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct StationPanel;

/// Une ligne du panneau.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PanelLine {
    Title,
    Summary,
    Hint,
}

/// Les textes du panneau.
#[derive(Debug, PartialEq, Eq)]
struct Description {
    title: String,
    summary: String,
    hint: String,
}

/// Distance entre le panneau et le bas de la fenêtre, en pixels.
const PANEL_BOTTOM: f32 = 24.0;
const PANEL_WIDTH: f32 = 540.0;
const PANEL_PADDING: f32 = 12.0;
const PANEL_BORDER: f32 = 2.0;
const PANEL_CORNER_RADIUS: f32 = 6.0;
const LINE_GAP: f32 = 4.0;
const TITLE_FONT_SIZE: f32 = 26.0;
const TEXT_FONT_SIZE: f32 = 16.0;
const BACKGROUND: Color = Color::srgba(0.05, 0.03, 0.05, 0.85);
/// Le doré du cadre et du titre.
const GOLD: Color = Color::srgb(0.95, 0.85, 0.45);
const SUMMARY_COLOR: Color = Color::srgb(0.90, 0.88, 0.84);
const HINT_COLOR: Color = Color::srgb(0.70, 0.67, 0.62);

pub(super) fn spawn_panel(mut commands: Commands) {
    let line = |line: PanelLine, size: f32, color: Color| {
        (
            line,
            Text::default(),
            TextFont::from_font_size(size),
            TextColor(color),
            TextLayout::justify(Justify::Center),
        )
    };
    commands.spawn((
        StationPanel,
        // Une bande sur toute la largeur, pour centrer le panneau.
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(PANEL_BOTTOM),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                width: Val::Px(PANEL_WIDTH),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(LINE_GAP),
                padding: UiRect::all(Val::Px(PANEL_PADDING)),
                border: UiRect::all(Val::Px(PANEL_BORDER)),
                border_radius: BorderRadius::all(Val::Px(PANEL_CORNER_RADIUS)),
                ..default()
            },
            BackgroundColor(BACKGROUND),
            BorderColor::all(GOLD),
            children![
                line(PanelLine::Title, TITLE_FONT_SIZE, GOLD),
                line(PanelLine::Summary, TEXT_FONT_SIZE, SUMMARY_COLOR),
                line(PanelLine::Hint, TEXT_FONT_SIZE, HINT_COLOR),
            ],
        )],
    ));
}

/// Écrit dans le panneau ce qu'il y a devant le moine.
pub(super) fn describe_station(
    nearby: Res<NearbyStation>,
    weapon: Res<EquippedWeapon>,
    prayers: Res<EquippedPrayers>,
    penances: Res<Penances>,
    mut lines: Query<(&PanelLine, &mut Text)>,
) {
    let description = describe(nearby.0, *weapon, *prayers, &penances);
    for (line, mut text) in &mut lines {
        let wanted = match line {
            PanelLine::Title => &description.title,
            PanelLine::Summary => &description.summary,
            PanelLine::Hint => &description.hint,
        };
        if text.0 != *wanted {
            text.0.clone_from(wanted);
        }
    }
}

fn describe(
    station: Option<Station>,
    carried_weapon: EquippedWeapon,
    prayers: EquippedPrayers,
    penances: &Penances,
) -> Description {
    match station {
        None => Description {
            title: "Le monastere".into(),
            summary: "En haut, armes et prieres. En bas, les penitences.".into(),
            hint: "Passe par la porte scellee pour partir en run.".into(),
        },
        Some(Station::Weapon(weapon)) => Description {
            title: weapon.label().into(),
            summary: weapon.summary().into(),
            hint: if weapon == carried_weapon {
                "C'est ton arme.".into()
            } else {
                "Espace ou (A) pour prendre cette arme".into()
            },
        },
        Some(Station::Prayer(prayer)) => {
            let slot = prayers.iter().position(|equipped| equipped == prayer);
            Description {
                title: format!("{} - {} foi", prayer.label(), prayer.cost()),
                summary: prayer.summary().into(),
                hint: match slot {
                    Some(slot) => format!("Tu l'emportes deja, en case {}.", slot + 1),
                    None => "1 ou 2 (LB ou RB) pour la mettre dans cette case".into(),
                },
            }
        }
        Some(Station::Penance(penance)) => Description {
            title: format!(
                "{} - {} / {}",
                penance.label(),
                penances.candles(penance),
                penance.max_candles()
            ),
            summary: penance.summary().into(),
            hint: "1 (LB) : eteindre un cierge - 2 (RB) : en allumer un".into(),
        },
        Some(Station::Door) => Description {
            title: "Partir en run".into(),
            summary: "Un lieu hante attend d'etre purifie.".into(),
            hint: format!("Espace ou (A) pour partir - {}", carried_weapon.label()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::penances::Penance;
    use crate::prayers::Prayer;

    fn description_of(station: Station) -> Description {
        describe(
            Some(station),
            EquippedWeapon::Hosts,
            EquippedPrayers::default(),
            &Penances::default(),
        )
    }

    #[test]
    fn what_is_carried_is_not_offered_again() {
        let carried = description_of(Station::Weapon(EquippedWeapon::Hosts));
        let other = description_of(Station::Weapon(EquippedWeapon::Paten));
        assert_eq!(carried.hint, "C'est ton arme.");
        assert_ne!(other.hint, carried.hint);
        let second = description_of(Station::Prayer(Prayer::Healing));
        assert!(second.hint.contains("case 2"), "{}", second.hint);
    }

    /// Au-delà, le texte passe à la ligne.
    const LONGEST_LINE: usize = 52;

    #[test]
    fn every_text_is_short_and_without_accents() {
        let weapons = EquippedWeapon::ALL.map(Station::Weapon);
        let prayers = Prayer::ALL.map(Station::Prayer);
        let penances = Penance::ALL.map(Station::Penance);
        let stations = weapons.into_iter().chain(prayers).chain(penances);
        for station in stations.chain([Station::Door]) {
            let Description {
                title,
                summary,
                hint,
            } = description_of(station);
            for text in [title, summary, hint] {
                assert!(text.is_ascii() && text.len() <= LONGEST_LINE, "{text}");
            }
        }
    }
}
