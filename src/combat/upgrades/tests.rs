//! Tests des améliorations des armes.

use super::*;

#[test]
fn each_branch_belongs_to_one_weapon() {
    let branches: Vec<Upgrade> = EquippedWeapon::ALL
        .into_iter()
        .flat_map(Upgrade::of)
        .collect();
    assert_eq!(branches, Upgrade::ALL);
}

#[test]
fn levels_cost_more_and_more_then_stop() {
    let mut upgrades = WeaponUpgrades::default();
    let mut last_price = 0;
    for level in 0..MAX_LEVEL {
        assert_eq!(upgrades.level(Upgrade::HostFan), level);
        let price = upgrades.next_price(Upgrade::HostFan).expect("il en reste");
        assert!(price > last_price);
        last_price = price;
        upgrades.raise(Upgrade::HostFan);
    }
    assert_eq!(upgrades.next_price(Upgrade::HostFan), None);
    upgrades.raise(Upgrade::HostFan);
    assert_eq!(upgrades.level(Upgrade::HostFan), MAX_LEVEL);
    assert_eq!(upgrades.level(Upgrade::HostPierce), 0);
}

#[test]
fn every_level_changes_something() {
    for upgrade in Upgrade::ALL {
        for level in 0..MAX_LEVEL {
            assert_ne!(upgrade.effect(level), upgrade.effect(level + 1));
        }
    }
}

#[test]
fn numbers_are_written_the_french_way() {
    assert_eq!(decimal(2.5), "2,5");
    assert_eq!(decimal(2.0), "2");
    assert_eq!(decimal(2.0 / 1.6), "1,25");
    assert_eq!(Upgrade::AspergillumWash.effect(0), "+50 % sur les laves");
}

#[test]
fn a_save_from_another_version_is_understood() {
    let saved = r#"{"hosties-volee": 2, "fiole-magique": 1, "patene-rebonds": 200}"#;
    let upgrades: WeaponUpgrades = serde_json::from_str(saved).expect("lisible");
    assert_eq!(upgrades.level(Upgrade::HostFan), 2);
    assert_eq!(upgrades.level(Upgrade::PatenRicochets), MAX_LEVEL);
    assert_eq!(upgrades.level(Upgrade::HostPierce), 0);
}
