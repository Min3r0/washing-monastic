## Quoi ?

<!-- En une ou deux phrases : ce que fait cette PR. -->

## Pourquoi ?

<!-- Le besoin, le bug ou le point du doc de design concerné. -->

## Comment tester ?

<!-- Les étapes pour vérifier à la main (ex. « cargo run, appuyer sur Espace, l'hostie part »). -->

## Checklist

- [ ] La PR fait **une seule chose** (sinon, la découper)
- [ ] `cargo fmt` lancé
- [ ] `cargo clippy --all-targets -- -D warnings` sans avertissement
- [ ] `cargo test` passe
- [ ] Le nouveau code suit [CONTRIBUTING.md](../CONTRIBUTING.md) (nommage, modules, pas de `unwrap`)
- [ ] Testé en lançant le jeu (`cargo run`) si ça touche au gameplay
