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
use crate::ranks::{Career, MAX_LEVEL, MonkStats, Stat};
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

/// Où en est le moine dans sa préparation.
#[derive(Debug, Default, Clone, Copy)]
struct Preparation {
    weapon: EquippedWeapon,
    prayers: EquippedPrayers,
    penances: Penances,
    career: Career,
    stats: MonkStats,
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
    career: Res<Career>,
    stats: Res<MonkStats>,
    mut lines: Query<(&PanelLine, &mut Text)>,
) {
    let monk = Preparation {
        weapon: *weapon,
        prayers: *prayers,
        penances: *penances,
        career: *career,
        stats: *stats,
    };
    let description = describe(nearby.0, monk);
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

fn describe(station: Option<Station>, monk: Preparation) -> Description {
    match station {
        None => Description {
            title: "Le monastere".into(),
            summary: "En haut, armes et prieres. En bas, defis et stats.".into(),
            hint: "Passe par la porte scellee pour partir en run.".into(),
        },
        Some(Station::Weapon(weapon)) => Description {
            title: weapon.label().into(),
            summary: weapon.summary().into(),
            hint: if weapon == monk.weapon {
                "C'est ton arme.".into()
            } else {
                "Espace ou (A) pour prendre cette arme".into()
            },
        },
        Some(Station::Prayer(prayer)) => {
            let slot = monk.prayers.iter().position(|equipped| equipped == prayer);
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
                monk.penances.candles(penance),
                penance.max_candles()
            ),
            summary: penance.summary().into(),
            hint: "1 (LB) : eteindre un cierge - 2 (RB) : en allumer un".into(),
        },
        Some(Station::Stat(stat)) => describe_stat(stat, monk.stats, monk.career),
        Some(Station::Door) => Description {
            title: "Partir en run".into(),
            summary: "Un lieu hante attend d'etre purifie.".into(),
            hint: format!("Espace ou (A) pour partir - {}", monk.weapon.label()),
        },
    }
}

fn describe_stat(stat: Stat, stats: MonkStats, career: Career) -> Description {
    let level = stats.level(stat);
    let raise = if level >= MAX_LEVEL {
        "niveau maximal"
    } else if stats.points_left(career) == 0 {
        "aucun point a placer"
    } else {
        "2 ou RB : +1"
    };
    let lower = if level > 0 { "1 ou LB : -1, " } else { "" };
    Description {
        title: format!("{} - niveau {level} / {MAX_LEVEL}", stat.label()),
        summary: stat.summary().into(),
        hint: format!("{lower}{raise}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::penances::Penance;
    use crate::prayers::Prayer;

    fn description_of(station: Station) -> Description {
        describe(Some(station), Preparation::default())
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

    #[test]
    fn an_altar_only_offers_what_is_possible() {
        let mut career = Career::default();
        for _ in 0..3 {
            career.finish_run();
        }
        let mut stats = MonkStats::default();
        let hint = |stats, career| describe_stat(Stat::Might, stats, career).hint;
        assert_eq!(hint(stats, Career::default()), "aucun point a placer");
        assert_eq!(hint(stats, career), "2 ou RB : +1");
        stats.raise(Stat::Might, career);
        assert_eq!(hint(stats, career), "1 ou LB : -1, 2 ou RB : +1");
    }

    /// Au-delà, le texte passe à la ligne.
    const LONGEST_LINE: usize = 52;

    #[test]
    fn every_text_is_short_and_without_accents() {
        let weapons = EquippedWeapon::ALL.map(Station::Weapon);
        let prayers = Prayer::ALL.map(Station::Prayer);
        let penances = Penance::ALL.map(Station::Penance);
        let stats = Stat::ALL.map(Station::Stat);
        let stations = weapons
            .into_iter()
            .chain(prayers)
            .chain(penances)
            .chain(stats);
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
