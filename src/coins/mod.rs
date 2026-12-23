//! Les deniers : la monnaie que les ennemis vaincus laissent tomber et que le
//! moine ramasse. Elle sert à améliorer ses armes au monastère.
//!
//! - ce fichier tient les comptes ([`Purse`]) ;
//! - `drops` : les pièces au sol, attirées par le moine quand il s'approche ;
//! - `display` affiche la bourse sous la barre de vie.
//!
//! Les pénitences choisies au monastère rapportent des deniers en plus.
//!
//! Contrairement à la foi, la bourse est gardée d'une run à l'autre, même
//! quand le moine tombe.

use bevy::prelude::*;

use crate::penances::Penances;

mod display;
mod drops;

pub use display::PurseLabel;
pub use drops::Coin;

/// Fait tomber les deniers, les fait ramasser et affiche la bourse.
pub struct CoinsPlugin;

impl Plugin for CoinsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Purse>()
            .init_resource::<Penances>()
            .add_plugins((drops::DropsPlugin, display::DisplayPlugin));
    }
}

/// Les deniers que possède le joueur.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Purse(u32);

impl Purse {
    /// Une bourse qui contient `coins` deniers.
    #[must_use]
    pub fn new(coins: u32) -> Self {
        Self(coins)
    }

    /// Deniers disponibles.
    #[must_use]
    pub fn coins(self) -> u32 {
        self.0
    }

    /// Ajoute `amount` deniers.
    pub fn gain(&mut self, amount: u32) {
        self.0 = self.0.saturating_add(amount);
    }

    /// Dépense `price` deniers, s'il y en a assez. Dit si c'est payé.
    #[must_use = "sans assez de deniers, rien n'est payé"]
    pub fn spend(&mut self, price: u32) -> bool {
        let left = self.0.checked_sub(price);
        self.0 = left.unwrap_or(self.0);
        left.is_some()
    }
}

/// Les deniers qu'un ennemi laisse tomber quand il est vaincu.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoinReward(pub u32);

#[cfg(test)]
mod tests;
