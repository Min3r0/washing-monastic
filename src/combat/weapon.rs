//! L'arme portée par le moine : une seule à la fois.

use bevy::prelude::*;

use crate::controls::{ControlsSet, SwitchWeaponIntent};

/// Retient l'arme portée et permet d'en changer.
pub(super) struct WeaponPlugin;

impl Plugin for WeaponPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EquippedWeapon>()
            .add_systems(Update, switch_weapon.in_set(WeaponSet).after(ControlsSet));
    }
}

/// Le choix de l'arme : les armes se placent `.after(WeaponSet)` pour savoir
/// laquelle est portée à cette image.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct WeaponSet;

/// L'arme portée par le moine. Elle est gardée d'une run à l'autre.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum EquippedWeapon {
    /// Les hosties, lancées de loin en rafale.
    #[default]
    Hosts,
    /// L'encensoir, qui tourne autour du moine.
    Censer,
    /// La patène, qui ricoche sur les murs et revient.
    Paten,
    /// L'ostensoir, qui brûle d'un rayon continu.
    Monstrance,
    /// Le goupillon, qui arrose devant le moine.
    Aspergillum,
}

impl EquippedWeapon {
    /// L'arme suivante, en revenant à la première après la dernière.
    fn next(self) -> Self {
        match self {
            Self::Hosts => Self::Censer,
            Self::Censer => Self::Paten,
            Self::Paten => Self::Monstrance,
            Self::Monstrance => Self::Aspergillum,
            Self::Aspergillum => Self::Hosts,
        }
    }
}

/// Provisoire : change d'arme en pleine run, en attendant le monastère.
fn switch_weapon(
    switch: Res<SwitchWeaponIntent>,
    time: Res<Time<Virtual>>,
    mut weapon: ResMut<EquippedWeapon>,
) {
    // Pas sous l'écran de fin, où le jeu est figé.
    if switch.0 && !time.is_paused() {
        *weapon = weapon.next();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_goes_through_the_weapons_and_back() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, WeaponPlugin))
            .insert_resource(SwitchWeaponIntent(true));
        let weapon = |app: &App| *app.world().resource::<EquippedWeapon>();
        assert_eq!(weapon(&app), EquippedWeapon::Hosts);

        app.update();
        assert_eq!(weapon(&app), EquippedWeapon::Censer);

        app.update();
        assert_eq!(weapon(&app), EquippedWeapon::Paten);

        app.update();
        assert_eq!(weapon(&app), EquippedWeapon::Monstrance);

        app.update();
        assert_eq!(weapon(&app), EquippedWeapon::Aspergillum);

        app.update();
        assert_eq!(weapon(&app), EquippedWeapon::Hosts);
    }
}
