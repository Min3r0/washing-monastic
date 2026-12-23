//! Prières : des bonus que le moine se paie avec la foi gagnée au combat.
//!
//! Il en emporte deux ([`EquippedPrayers`]). Une prière qui ne servirait à
//! rien (se soigner en pleine forme, exorciser une salle vide…) n'est pas
//! récitée, et ne coûte donc rien.
//!
//! - `book` : la liste des prières, leur prix, et celles qu'il emporte ;
//! - `blessing`, `protection`, `exorcism` : ce que font les prières ;
//! - `display` : les deux cases à l'écran, à droite de la jauge de foi.

use bevy::ecs::query::QueryData;
use bevy::prelude::*;

use crate::combat::{CombatSet, Health};
use crate::controls::{ControlsSet, InputDevice, PrayerIntent};
use crate::faith::{Faith, FaithSet};
use crate::player::{PLAYER_BODY_HEIGHT, Player};
use crate::ranks::MonkStats;
use crate::run::RunState;
use crate::sprites::{
    Clip, ClipLoader, GROUND_EFFECT_Z, PRAYER_SHEETS, Pivot, SpriteAnimation, one_shot_effect,
};

mod blessing;
mod book;
mod display;
mod exorcism;
mod protection;

pub use blessing::Blessing;
pub use book::{EquippedPrayers, Prayer};
use exorcism::ExorcismTargets;

/// Fait réciter les prières et vivre leurs effets.
pub struct PrayersPlugin;

impl Plugin for PrayersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EquippedPrayers>()
            .init_resource::<MonkStats>()
            .init_resource::<InputDevice>()
            .init_resource::<PrayerClips>()
            .add_plugins((
                blessing::BlessingPlugin,
                protection::ProtectionPlugin,
                display::DisplayPlugin,
            ))
            .add_systems(
                Update,
                recite_prayers
                    // Au monastère, les mêmes touches choisissent les prières.
                    .run_if(not(in_state(RunState::Monastery)))
                    .in_set(PrayerSet)
                    .after(ControlsSet)
                    // La foi gagnée à cette image compte, et les ennemis que
                    // l'exorcisme abat passent par toutes les étapes du combat.
                    .after(FaithSet::Gain)
                    .after(CombatSet::Cleanup),
            );
    }
}

/// Le moment où les prières sont récitées, à la fin de l'image.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
struct PrayerSet;

/// Points de vie rendus par la guérison, avant la stat « Ferveur ».
const HEALING: f32 = 2.0;
/// Un effet attaché au moine passe juste devant lui, mais reste derrière ce
/// qui est plus près de nous.
const IN_FRONT_OF_MONK: f32 = 0.000_05;

/// Les effets des prières, chargés une seule fois.
#[derive(Resource)]
struct PrayerClips {
    blessing: Clip,
    shield_arrival: Clip,
    shield: Clip,
    shield_break: Clip,
    healing: Clip,
    exorcism: Clip,
}

impl FromWorld for PrayerClips {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        // Autour du moine : posés à ses pieds. L'onde : centrée sur lui.
        let around_monk = loader.load(PRAYER_SHEETS, Pivot::AboveGround(PLAYER_BODY_HEIGHT));
        let centered = loader.load(PRAYER_SHEETS, Pivot::Center);
        Self {
            blessing: around_monk.clip("benediction"),
            shield_arrival: around_monk.clip("protection-debut"),
            shield: around_monk.clip("protection"),
            shield_break: around_monk.clip("protection-fin"),
            healing: around_monk.clip("guerison"),
            exorcism: centered.clip("exorcisme"),
        }
    }
}

/// Le moine qui prie.
#[derive(QueryData)]
#[query_data(mutable)]
struct Monk {
    entity: Entity,
    transform: &'static Transform,
    faith: &'static mut Faith,
    health: &'static mut Health,
    is_blessed: Has<Blessing>,
}

/// Récite les prières demandées, si elles servent à quelque chose et que le
/// moine a assez de foi.
fn recite_prayers(
    mut commands: Commands,
    intent: Res<PrayerIntent>,
    time: Res<Time<Virtual>>,
    equipped: Res<EquippedPrayers>,
    clips: Res<PrayerClips>,
    stats: Res<MonkStats>,
    mut monks: Query<Monk, With<Player>>,
    mut enemies: ExorcismTargets,
) {
    // Pas sous l'écran de fin, où le jeu est figé.
    if time.is_paused() {
        return;
    }
    for mut monk in &mut monks {
        for (prayer, recited) in equipped.iter().zip(intent.recite) {
            if recited
                && !monk.health.is_dead()
                && monk.would_benefit_from(prayer, *stats, &enemies)
                && monk.faith.try_spend(prayer.cost())
            {
                monk.receive(prayer, *stats, &mut commands, &clips, &mut enemies);
            }
        }
    }
}

/// Nombre de coups arrêtés par la protection.
fn shield_hits(stats: MonkStats) -> u8 {
    protection::SHIELD_HITS + stats.extra_shield_hits()
}

impl MonkItem<'_, '_> {
    fn position(&self) -> Vec2 {
        self.transform.translation.truncate()
    }

    /// Vrai si `prayer` changerait quelque chose maintenant.
    fn would_benefit_from(
        &self,
        prayer: Prayer,
        stats: MonkStats,
        enemies: &ExorcismTargets,
    ) -> bool {
        match prayer {
            Prayer::Blessing => !self.is_blessed,
            Prayer::Protection => self.health.shield() < shield_hits(stats),
            Prayer::Healing => self.health.fraction() < 1.0,
            Prayer::Exorcism => exorcism::reaches_someone(self.position(), enemies),
        }
    }

    /// Applique les effets de `prayer`, déjà payée.
    fn receive(
        &mut self,
        prayer: Prayer,
        stats: MonkStats,
        commands: &mut Commands,
        clips: &PrayerClips,
        enemies: &mut ExorcismTargets,
    ) {
        match prayer {
            Prayer::Blessing => {
                commands
                    .entity(self.entity)
                    .insert(Blessing::new(stats.prayer_power()));
            }
            Prayer::Protection => self.health.raise_shield(shield_hits(stats)),
            Prayer::Healing => {
                self.health.heal(HEALING * stats.prayer_power());
                commands.entity(self.entity).with_child(one_shot_effect(
                    SpriteAnimation::new(&clips.healing),
                    Vec3::Z * IN_FRONT_OF_MONK,
                ));
            }
            Prayer::Exorcism => {
                exorcism::strike(self.position(), stats.prayer_power(), enemies);
                commands.spawn(one_shot_effect(
                    SpriteAnimation::new(&clips.exorcism),
                    self.position().extend(GROUND_EFFECT_Z),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests;
