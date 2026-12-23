//! Tests de la sauvegarde : fermer le jeu, le relancer, et tout retrouver.

use std::fs;
use std::path::Path;

use bevy::state::app::StatesPlugin;

use super::*;
use crate::combat::{MAX_LEVEL, Upgrade, upgraded};
use crate::penances::Penance;
use crate::prayers::Prayer;
use crate::ranks::Stat;

/// Un dossier vide propre à un test, effacé à la fin.
struct TestFolder(PathBuf);

impl TestFolder {
    fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("washing-monastic-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).expect("le dossier temporaire est accessible");
        Self(folder)
    }

    /// Dans un sous-dossier : le jeu doit le créer lui-même.
    fn save_path(&self) -> PathBuf {
        self.0.join("donnees").join("sauvegarde.json")
    }

    fn with_save(self, content: &str) -> Self {
        let path = self.save_path();
        fs::create_dir_all(path.parent().expect("il a un dossier")).expect("création");
        fs::write(path, content).expect("écriture");
        self
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        // Un reste dans le dossier temporaire ne gêne personne.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Lance le jeu, réduit à sa sauvegarde, dans l'état `state`.
fn launch(folder: &TestFolder, state: RunState) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(state)
        .add_plugins(SavePlugin {
            path: Some(folder.save_path()),
        });
    app.update();
    app
}

fn close_the_game(mut exits: MessageWriter<AppExit>) {
    exits.write(AppExit::Success);
}

fn coins(app: &App) -> u32 {
    app.world().resource::<Purse>().coins()
}

fn gain(app: &mut App, amount: u32) {
    app.world_mut().resource_mut::<Purse>().gain(amount);
    app.update();
}

fn exists(path: &Path) -> bool {
    path.try_exists().expect("le dossier est lisible")
}

#[test]
fn a_first_launch_starts_from_nothing() {
    let folder = TestFolder::new("premier");
    let app = launch(&folder, RunState::Monastery);
    assert_eq!(coins(&app), 0);
    assert!(!exists(&folder.save_path()), "rien à garder pour l'instant");
}

#[test]
fn everything_is_found_again_at_the_next_launch() {
    let folder = TestFolder::new("reprise");
    let mut app = launch(&folder, RunState::Monastery);
    app.insert_resource(EquippedWeapon::Monstrance);
    app.world_mut()
        .resource_mut::<EquippedPrayers>()
        .equip(0, Prayer::Exorcism);
    let prayers = *app.world().resource::<EquippedPrayers>();
    app.world_mut()
        .resource_mut::<Penances>()
        .light(Penance::Endurance);
    let penances = *app.world().resource::<Penances>();
    let mut career = Career::default();
    for _ in 0..3 {
        career.finish_run();
    }
    career.defeat_monster();
    let mut stats = MonkStats::default();
    assert!(stats.raise(Stat::Grace, career));
    app.insert_resource(career).insert_resource(stats);
    app.insert_resource(upgraded(Upgrade::PatenEdge, 2));
    gain(&mut app, 42);

    let app = launch(&folder, RunState::Monastery);

    assert_eq!(coins(&app), 42);
    assert_eq!(
        *app.world().resource::<EquippedWeapon>(),
        EquippedWeapon::Monstrance
    );
    assert_eq!(*app.world().resource::<EquippedPrayers>(), prayers);
    assert_eq!(*app.world().resource::<Penances>(), penances);
    assert_eq!(*app.world().resource::<Career>(), career);
    assert_eq!(*app.world().resource::<MonkStats>(), stats);
    assert_eq!(
        *app.world().resource::<WeaponUpgrades>(),
        upgraded(Upgrade::PatenEdge, 2)
    );
}

#[test]
fn during_a_run_the_game_is_saved_when_it_closes() {
    let folder = TestFolder::new("en-run");
    let mut app = launch(&folder, RunState::Playing);
    gain(&mut app, 5);
    assert!(!exists(&folder.save_path()));

    // Comme Bevy quand la fenêtre se ferme : à la toute fin de l'image.
    app.add_systems(Last, close_the_game.in_set(ExitSystems));
    app.update();

    assert_eq!(coins(&launch(&folder, RunState::Monastery)), 5);
}

#[test]
fn a_fallen_monk_saves_his_coins() {
    let folder = TestFolder::new("mort");
    let mut app = launch(&folder, RunState::GameOver);
    gain(&mut app, 7);
    assert_eq!(coins(&launch(&folder, RunState::Monastery)), 7);
}

#[test]
fn an_unknown_weapon_does_not_lose_the_coins() {
    let folder = TestFolder::new("arme-inconnue").with_save(
        r#"{"deniers": 30, "arme": "tronconneuse", "prieres": ["guerison", "guerison"]}"#,
    );
    let app = launch(&folder, RunState::Monastery);
    assert_eq!(coins(&app), 30);
    assert_eq!(
        *app.world().resource::<EquippedWeapon>(),
        EquippedWeapon::default()
    );
    assert_eq!(
        *app.world().resource::<EquippedPrayers>(),
        EquippedPrayers::default()
    );
}

#[test]
fn an_unreadable_save_is_put_aside() {
    let folder = TestFolder::new("illisible").with_save("{ deniers");
    let mut app = launch(&folder, RunState::Monastery);
    assert_eq!(coins(&app), 0);
    gain(&mut app, 3);

    let aside = folder.save_path().with_extension("illisible");
    assert_eq!(fs::read_to_string(aside).expect("il existe"), "{ deniers");
    assert_eq!(coins(&launch(&folder, RunState::Monastery)), 3);
}

/// Le format du fichier : le changer ferait perdre leur partie aux joueurs.
#[test]
fn the_names_in_the_file_never_change() {
    let names = |value: serde_json::Result<String>| value.expect("toujours possible");
    assert_eq!(
        names(serde_json::to_string(&SavedGame::default())),
        concat!(
            r#"{"deniers":0,"arme":"hosties","prieres":["benediction","guerison"],"#,
            r#""penitences":{"celerite":0,"legion":0,"endurance":0,"mortification":0,"jeune":0},"#,
            r#""carriere":{"runs":0,"monstres":0},"#,
            r#""stats":{"vie":0,"force":0,"ferveur":0,"grace":0,"cadence":0},"ameliorations":{}}"#
        )
    );
    assert_eq!(
        names(serde_json::to_string(&EquippedWeapon::ALL)),
        r#"["hosties","encensoir","patene","ostensoir","goupillon","crosse","ferule","chapelet","cierges","missel"]"#
    );
    assert_eq!(
        names(serde_json::to_string(&Prayer::ALL)),
        r#"["benediction","protection","guerison","exorcisme"]"#
    );
    let upgrades = Upgrade::ALL.map(|upgrade| {
        let saved = names(serde_json::to_string(&upgraded(upgrade, MAX_LEVEL)));
        saved
            .trim_matches(['{', '}'])
            .trim_end_matches(":3")
            .to_owned()
    });
    assert_eq!(
        upgrades.join(","),
        concat!(
            r#""hosties-volee","hosties-percee","encensoir-lourd","encensoir-tenace","#,
            r#""patene-rebonds","patene-tranchant","ostensoir-embrasement","ostensoir-bras","#,
            r#""goupillon-jet","goupillon-lavage","#,
            r#""crosse-lourde","crosse-etourdissement","#,
            r#""ferule-lourde","ferule-onde","#,
            r#""chapelet-lourd","chapelet-long","#,
            r#""cierges-nombre","cierges-flamme","#,
            r#""missel-parade","missel-verset""#,
        )
    );
}
