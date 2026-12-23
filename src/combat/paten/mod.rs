//! Patène : un disque doré qui ricoche sur les murs et revient au moine.
//!
//! Elle traverse les ennemis et blesse tous ceux qu'elle croise, une fois par
//! trajet entre deux murs. Son dernier ricochet la renvoie au moine, qui doit
//! la rattraper avant de la relancer (voir [`throw`]).
//!
//! C'est le donjon qui connaît les murs : il appelle [`Paten::ricochet`].

use bevy::prelude::*;

use super::attack_speed::AttackClock;
use super::recovery::inflict;
use super::upgrades::Levels;
use super::{
    CombatSet, EquippedWeapon, Health, HitRecovery, Hitbox, Projectile, Team, Upgrade,
    WEAPON_EFFECTS, WeaponUpgrades,
};
use crate::controls::{AimIntent, ControlsSet, FireIntent};
use crate::run::RunScoped;
use crate::sprites::{
    Clip, ClipLoader, EFFECT_Z, PROJECTILE_Z, Pivot, SpriteAnimation, one_shot_effect,
};

mod throw;

pub use throw::{PatenGesture, PatenThrower};

/// Fait lancer, voler et revenir la patène.
pub(super) struct PatenPlugin;

impl Plugin for PatenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PatenClips>().add_systems(
            Update,
            (
                (stow_patens, throw_patens)
                    .chain()
                    .in_set(CombatSet::Tick)
                    .after(ControlsSet),
                fly_patens.in_set(CombatSet::MoveProjectiles),
                hit_with_patens.in_set(CombatSet::ResolveHits),
                show_ricochets.in_set(CombatSet::Cleanup),
            ),
        );
    }
}

/// Rayon de la patène, en pixels, contre les ennemis et contre les murs.
pub const PATEN_RADIUS: f32 = 16.0;
/// Vitesse de la patène, en pixels par seconde.
const PATEN_SPEED: f32 = 900.0;
/// Points de vie retirés par la patène à chaque passage, à chaque niveau :
/// elle frappe fort, car le moine est désarmé tant qu'elle vole.
pub(super) const PATEN_DAMAGE: Levels<f32> = [3.0, 3.5, 4.0, 5.0];
/// Nombre de ricochets à chaque niveau : le dernier renvoie la patène au moine.
pub(super) const RICOCHETS: Levels<u8> = [3, 4, 5, 6];
/// Durée maximale de l'aller pour chaque ricochet permis, en secondes : sans
/// mur à sa portée, la patène revient d'elle-même.
const SECONDS_PER_RICOCHET: f32 = 0.5;
/// Distance au moine où il rattrape la patène, en pixels.
const CATCH_DISTANCE: f32 = 24.0;

/// Une patène en vol.
///
/// Elle n'a pas de [`Hitbox`] : ce n'est pas un corps à garder sur le sol,
/// elle passe par-dessus les murs au retour.
#[derive(Component, Debug, Clone)]
#[require(RunScoped)]
pub struct Paten {
    direction: Vec2,
    /// Où elle était à l'image précédente.
    previous_position: Vec2,
    /// Points de vie retirés à chaque passage.
    damage: f32,
    ricochets_left: u8,
    /// Temps restant avant de revenir d'elle-même, en secondes.
    outbound_left: f32,
    returning: bool,
    /// Les ennemis déjà blessés pendant ce trajet.
    struck: Vec<Entity>,
    /// Elle vient de ricocher : il reste à montrer l'éclat.
    sparks: bool,
}

impl Paten {
    /// Une patène lancée de `position` vers `direction` (de longueur 1), avec
    /// les améliorations du moine.
    #[must_use]
    pub fn thrown_from(position: Vec2, direction: Vec2, upgrades: &WeaponUpgrades) -> Self {
        let ricochets = upgrades.pick(Upgrade::PatenRicochets, &RICOCHETS);
        Self {
            direction,
            previous_position: position,
            damage: upgrades.pick(Upgrade::PatenEdge, &PATEN_DAMAGE),
            ricochets_left: ricochets,
            outbound_left: f32::from(ricochets) * SECONDS_PER_RICOCHET,
            returning: false,
            struck: Vec::new(),
            sparks: false,
        }
    }

    /// Direction du vol (longueur 1).
    #[must_use]
    pub fn direction(&self) -> Vec2 {
        self.direction
    }

    /// Où elle était à l'image précédente.
    #[must_use]
    pub fn previous_position(&self) -> Vec2 {
        self.previous_position
    }

    /// Vrai quand elle revient au moine : les murs ne l'arrêtent plus.
    #[must_use]
    pub fn is_returning(&self) -> bool {
        self.returning
    }

    /// Ricoche sur un mur et repart vers `direction`, ou vers le moine si
    /// c'était le dernier ricochet.
    pub fn ricochet(&mut self, direction: Vec2) {
        self.direction = direction;
        self.sparks = true;
        self.struck.clear();
        self.ricochets_left = self.ricochets_left.saturating_sub(1);
        if self.ricochets_left == 0 {
            self.recall();
        }
    }

    /// Revient vers le moine.
    pub fn recall(&mut self) {
        self.returning = true;
        self.struck.clear();
    }

    /// Dit si elle blesse `target`, qu'elle est en train de toucher : une
    /// seule fois par trajet.
    fn strikes(&mut self, target: Entity) -> bool {
        let is_new = !self.struck.contains(&target);
        if is_new {
            self.struck.push(target);
        }
        is_new
    }
}

/// La patène qui tournoie et son éclat sur les murs, chargés une seule fois.
#[derive(Resource)]
struct PatenClips {
    flight: Clip,
    ricochet: Clip,
}

impl FromWorld for PatenClips {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(WEAPON_EFFECTS, Pivot::Center);
        Self {
            flight: clips.clip("patene-vol"),
            ricochet: clips.clip("patene-ricochet"),
        }
    }
}

/// Fait disparaître la patène en vol quand le moine change d'arme ou tombe :
/// il l'aura en main la prochaine fois.
fn stow_patens(
    mut commands: Commands,
    weapon: Res<EquippedWeapon>,
    mut throwers: Query<(&mut PatenThrower, Option<&Health>)>,
    patens: Query<Entity, With<Paten>>,
) {
    for (mut thrower, health) in &mut throwers {
        if *weapon == EquippedWeapon::Paten && !health.is_some_and(Health::is_dead) {
            continue;
        }
        if thrower.is_empty_handed() {
            for paten in &patens {
                commands.entity(paten).despawn();
            }
        }
        *thrower = PatenThrower::default();
    }
}

fn throw_patens(
    mut commands: Commands,
    clock: AttackClock,
    fire: Res<FireIntent>,
    aim: Res<AimIntent>,
    weapon: Res<EquippedWeapon>,
    upgrades: Res<WeaponUpgrades>,
    clips: Res<PatenClips>,
    mut throwers: Query<(&mut PatenThrower, &Transform, Option<&Health>)>,
) {
    if *weapon != EquippedWeapon::Paten {
        return;
    }
    for (mut thrower, transform, health) in &mut throwers {
        if health.is_some_and(Health::is_dead) {
            continue;
        }
        let origin = transform.translation.truncate();
        let aimed = aim.direction_from(origin);
        // Elle part du centre du moine, toujours sur le sol, et non de sa
        // main, qui peut dépasser dans un mur.
        if let Some(direction) = thrower.advance(clock.delta_secs(), fire.0, aimed) {
            commands.spawn((
                Paten::thrown_from(origin, direction, &upgrades),
                SpriteAnimation::new(&clips.flight),
                Transform::from_translation(origin.extend(PROJECTILE_Z)),
            ));
        }
    }
}

/// Fait avancer les patènes. Sur le retour, elles suivent le moine, qui les
/// rattrape au passage.
fn fly_patens(
    mut commands: Commands,
    clock: AttackClock,
    mut patens: Query<(Entity, &mut Transform, &mut Paten)>,
    mut throwers: Query<(&Transform, &mut PatenThrower), Without<Paten>>,
) {
    let step = PATEN_SPEED * clock.delta_secs();
    for (entity, mut transform, mut paten) in &mut patens {
        let position = transform.translation.truncate();
        paten.previous_position = position;
        paten.outbound_left -= clock.delta_secs();
        if paten.outbound_left <= 0.0 && !paten.returning {
            paten.recall();
        }
        if paten.returning
            && let Some((thrower_transform, mut thrower)) = throwers.iter_mut().next()
        {
            let way_back = thrower_transform.translation.truncate() - position;
            if way_back.length() <= CATCH_DISTANCE + step {
                thrower.catch();
                commands.entity(entity).despawn();
                continue;
            }
            paten.direction = way_back.normalize_or_zero();
        }
        transform.translation += (paten.direction * step).extend(0.0);
    }
}

fn hit_with_patens(
    mut patens: Query<(&Transform, &mut Paten)>,
    mut targets: Query<
        (
            Entity,
            &Transform,
            &Hitbox,
            &Team,
            &mut Health,
            Option<&mut HitRecovery>,
        ),
        Without<Projectile>,
    >,
) {
    let paten_hitbox = Hitbox {
        radius: PATEN_RADIUS,
    };
    for (transform, mut paten) in &mut patens {
        let position = transform.translation.truncate();
        for (target, target_transform, hitbox, team, mut health, mut recovery) in &mut targets {
            let target_position = target_transform.translation.truncate();
            if *team == Team::Enemies
                && !health.is_dead()
                && paten_hitbox.overlaps(position, *hitbox, target_position)
                && paten.strikes(target)
            {
                inflict(&mut health, recovery.as_deref_mut(), paten.damage);
            }
        }
    }
}

/// Montre un éclat là où une patène vient de ricocher.
fn show_ricochets(
    mut commands: Commands,
    clips: Res<PatenClips>,
    mut patens: Query<(&Transform, &mut Paten)>,
) {
    for (transform, mut paten) in &mut patens {
        if paten.sparks {
            paten.sparks = false;
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&clips.ricochet),
                transform.translation.with_z(EFFECT_Z),
            ));
        }
    }
}

#[cfg(test)]
mod tests;
