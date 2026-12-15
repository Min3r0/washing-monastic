# Contribuer à Washing Monastic

Ce guide fixe les règles du projet. Elles sont volontairement courtes : la CI vérifie
automatiquement tout ce qui peut l'être (formatage, lints, tests).

## 1. Le workflow : tout passe par une pull request

On ne pousse **jamais** directement sur `main` (c'est bloqué par GitHub).

```sh
git switch main
git pull                          # récupérer la dernière version
git switch -c feat/tir-hosties    # créer une branche pour UNE tâche
# ... coder, tester ...
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
git add .
git commit -m "feat(combat): tir d'hosties vers la souris"
git push -u origin feat/tir-hosties
```

Puis sur GitHub : « Compare & pull request », remplir le template, attendre que la CI soit verte,
relire le diff, et fusionner avec **« Squash and merge »**. Supprimer la branche ensuite.

Règles :

- **Une PR = une seule chose** (une fonctionnalité, un bug, un refactor). Petite, c'est mieux.
- La CI doit être verte pour fusionner.
- Après la fusion : `git switch main && git pull`.

## 2. Noms de branches

`type/description-courte-en-kebab-case`, par exemple :

| Type       | Usage                                      | Exemple                    |
|------------|--------------------------------------------|----------------------------|
| `feat`     | nouvelle fonctionnalité                    | `feat/generation-salles`   |
| `fix`      | correction de bug                          | `fix/porte-reste-fermee`   |
| `refactor` | réorganiser le code sans changer le jeu    | `refactor/module-combat`   |
| `docs`     | documentation                              | `docs/readme-windows`      |
| `chore`    | outillage, CI, dépendances                 | `chore/maj-ci`             |
| `test`     | ajout de tests seulement                   | `test/stats-joueur`        |

## 3. Messages de commit

Format [Conventional Commits](https://www.conventionalcommits.org/fr/) :
`type(zone): ce que fait le commit`, à l'impératif, en français, sans point final.

```
feat(combat): ajoute l'encensoir comme arme de mêlée
fix(salles): les portes se rouvrent quand la salle est vidée
chore(ci): met en cache la compilation
```

Le titre de la PR suit le même format (c'est lui qui devient le commit sur `main` au squash).

## 4. Nommage dans le code

Le code (identifiants) est en **anglais**, les commentaires et la doc peuvent être en **français**.

| Élément                         | Convention              | Exemple                       |
|---------------------------------|-------------------------|-------------------------------|
| Types, structs, enums, traits   | `UpperCamelCase`        | `Player`, `EnemyKind`         |
| Fonctions, variables, modules   | `snake_case`            | `spawn_player`, `max_health`  |
| Constantes                      | `SCREAMING_SNAKE_CASE`  | `PLAYER_SPEED`                |
| Plugins Bevy                    | suffixe `Plugin`        | `CombatPlugin`                |
| Composants marqueurs            | nom simple              | `MainCamera`, `Boss`          |
| Systèmes                        | verbe + objet           | `move_player`, `fire_hosts`   |
| Événements / messages           | nom + passé             | `EnemyKilled`, `RoomCleared`  |

Pas d'abréviations obscures (`plr`, `en_hp`) : `player`, `enemy_health`.

## 5. Organisation des modules

Un module par fonctionnalité du jeu, chacun expose **un plugin** que `GamePlugin`
(dans `src/lib.rs`) ajoute.

```
src/
├── main.rs          # point d'entrée, ne contient presque rien
├── lib.rs           # GamePlugin : assemble les plugins
├── camera.rs        # petite fonctionnalité = un fichier
└── combat/          # grosse fonctionnalité = un dossier
    ├── mod.rs       # CombatPlugin + ce qui est public
    ├── weapons.rs
    └── projectiles.rs
```

- Un fichier qui dépasse ~300 lignes doit être découpé.
- Ne rendre `pub` que ce dont les autres modules ont besoin.
- Les valeurs de réglage (vitesse, dégâts…) dans des `const` nommées, pas des nombres magiques.

## 6. Règles de clean code (vérifiées par Clippy)

Clippy est configuré en mode strict dans `Cargo.toml` (section `[lints]`) et la CI refuse
le moindre avertissement. En pratique :

- **Pas de `unwrap()` / `expect()` / `panic!`** dans le code du jeu : gérer le cas d'erreur
  (`if let`, `let ... else`, `?`). Autorisés dans les tests.
- **Pas de `println!` ni `dbg!`** : utiliser `info!`, `warn!`, `error!` de Bevy.
- **Pas de `todo!()`** fusionné dans `main`.
- **Pas de `unsafe`** (interdit dans tout le projet).
- Fonctions courtes qui font une seule chose ; un système Bevy = une responsabilité.
- Chaque élément `pub` a un commentaire de doc `///` qui dit à quoi il sert.
- Si une règle de Clippy doit vraiment être contournée, utiliser
  `#[expect(clippy::nom_de_la_regle, reason = "pourquoi")]` au plus près du code,
  jamais un `allow` global.

## 7. Tests

- La logique pure (calcul de dégâts, génération de salles, stats) a des tests unitaires
  dans un module `#[cfg(test)] mod tests` en bas du fichier.
- Pour tester un système Bevy : créer un `App` minimal, ajouter le plugin, appeler
  `app.update()`, puis vérifier le monde (voir `src/camera.rs`).

## 8. Dépendances

- Bevy reste en **0.20** : un changement de version se fait dans une PR dédiée.
- Toute nouvelle dépendance (crate) est justifiée dans la description de la PR.
- `Cargo.lock` est versionné.
