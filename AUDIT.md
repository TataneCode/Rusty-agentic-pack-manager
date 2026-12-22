# Audit : harnais, structure, conception

Périmètre : tout le dépôt (`src/`, `tests/`, `rules/`, `docs/`, CI). Audit en lecture seule, jugé contre les règles du repo (`AGENTS.md`, `CONTEXT.md`, `rules/`), pas contre des préférences personnelles.

Vérifications exécutées (constats, aucune correction) :

- `cargo fmt --check` : OK
- `cargo clippy --all-targets -- -D warnings` : OK
- `cargo test` : OK — 243 tests (174 UT co-localisés + 69 IT), 0 échec, 0 ignoré

## Synthèse

L'état global est sain : le quality gate est vert, le flux de dépendances strictement entrant est respecté dans `src/` (vérifié par grep et par `tests/architecture.rs`), le domaine est pur (ni `serde`, ni `toml`, ni I/O), et la couverture de tests est réelle et bien nommée. La dette principale n'est pas dans le code mais autour du code : (1) des violations explicites des règles de couches que le harnais censé les verrouiller ne détecte pas, (2) une documentation de règles en dérive par rapport à l'arborescence réelle, (3) des erreurs silencieusement avalées dans l'UI. Quatre violations de règles (« forbidden anti-patterns » ou règles explicites) sont constatées ; elles se corrigent par des refactors planifiés, pas par des rustines.

## Findings

### Harnais de test & CI

| # | Sévérité | Localisation | Finding | Suggestion |
|---|---|---|---|---|
| 1 | 🔴 | `tests/architecture.rs:38-56` | Le test d'architecture ne scanne que les lignes commençant par `use ` : un chemin pleinement qualifié (`crate::domain::…` en ligne dans le code) contourne la règle sans être détecté. | Étendre la détection aux chemins qualifiés dans tout le source (hors commentaires), pas seulement aux `use`. |
| 2 | 🔴 | `tests/architecture.rs:87-95` | La règle « pas d'I/O direct en présentation » ne cherche que la chaîne littérale `std::fs` : `Path::is_dir()`, `std::env::current_exe()` ou `fs::` après import l'évitent. Preuve par l'absurde : la violation finding #14 (`library.rs:154,180`) existe aujourd'hui sans que le test la voie. | Détecter les appels I/O par leurs points d'entrée (`is_dir`, `read_dir`, `env::`, `File`, `fs::` après import), ou compléter par une revue de dépendances par couche plutôt que par du grep. |
| 3 | 🟡 | `.github/workflows/ci.yml` | Aucun job ne vérifie la MSRV 1.88 annoncée (`Cargo.toml`, `rules/quality.md`) : la CI tourne uniquement sur `stable` et ne détectera pas l'usage accidentel d'une API plus récente. | Ajouter un job `cargo +1.88 check` (toolchain MSRV) dans la CI. |
| 4 | 🟡 | `rules/testing.md` vs `docs/` | `rules/testing.md` renvoie à une « scenario matrix » dans `docs/` qui n'existe pas (seuls `docs/adr/` et `docs/plans/` sont présents). Le contrat de couverture utilisateur annoncé n'est nulle part écrit. | Créer la matrice de scénarios (ou corriger la règle si elle est abandonnée). |
| 5 | 🟡 | `src/presentation/tui/router.rs` (428 lignes), `src/presentation/tui/split_view.rs` (291 lignes) | Zéro test co-localisé sur le routeur (toute la logique d'actions) et sur les fonctions pures de rendu, alors que `rules/testing.md` demande des UT pour la logique de presenter et les fonctions pures de vue. Ces fichiers ne sont couverts qu'indirectement par les IT. | Ajouter des UT co-localisés sur les handlers du routeur et les fonctions pures de `split_view.rs`. |
| 6 | 🟢 | `tests/split_screen_ui.rs:16-60` | Les IT recâblent les services à la main (duplication du wiring de `main.rs`) : une évolution du DI dans `main.rs` peut casser la prod sans faire échouer les IT. | Extraire une fabrique de wiring partagée, utilisée par les IT et le binaire. |

### Structure

| # | Sévérité | Localisation | Finding | Suggestion |
|---|---|---|---|---|
| 7 | 🟡 | `rules/README.md`, `rules/domain.md`, `CONTEXT.md` vs `src/` | Dérive doc/code : les règles et la map décrivent `src/01_domain/`, `src/02_application/`, etc., alors que l'arborescence réelle est `src/domain/`, `src/application/` (sans préfixes numériques). `rules/testing.md` mentionne aussi un `presenter.rs` inexistant. | Réaligner les docs sur l'arborescence réelle (moindre changement) ou renuméroter les dossiers. |
| 8 | 🟡 | `rules/domain.md` (règles 1 et 2) | Contradiction interne : « zero external crates » et « Errors: thiserror only » ne peuvent pas être vraies ensemble. Le code tranche en implémentant `Display`/`Error` à la main (aucun `thiserror` dans `src/domain/`) — la règle 1 gagne, sans que la règle 2 soit corrigée. | Trancher dans la règle : soit autoriser `thiserror` en domaine, soit réécrire la règle 2 (implémentation manuelle de `Display`/`Error`). |
| 9 | 🟡 | `src/domain/pack/error.rs:96-206` | Le module `error.rs` (206 lignes hors tests) mélange l'enum d'erreurs et la logique métier du plan d'installation (`plan_install`, `PlannedCopy`, `normalize_in_target`, `validate_item_destination`). Un fichier « error » qui contient du comportement est un piège de navigation. | Scinder : `error.rs` (enum + Display) et un module dédié au plan d'installation. |
| 10 | 🟡 | `src/domain/pack/error.rs:130-176` vs `:178-206` | `normalize_in_target` (install) et `validate_item_destination` (création) implémentent deux fois la même règle de validation de chemin — le commentaire l'assume, mais toute évolution devra être répercutée deux fois (risque de drift). | Factoriser la règle de validation en une fonction unique paramétrée par le contexte. |
| 11 | 🟡 | `src/presentation/library.rs:133-185` | `resolve_roots` et `resolve_profile_roots` sont quasi identiques (même algorithme appliqué à `packs/` puis `clis/`) : duplication de la logique de résolution de racines. | Factoriser en une fonction générique paramétrée par le sous-répertoire. |
| 12 | 🟢 | `src/domain/config/value_objects.rs:5`, `src/domain/cli_profile/profile.rs:6` | `DomainError` est défini dans `domain::pack::error` et importé par les sous-domaines `config` et `cli_profile` : couplage entre sous-domaines via le module d'erreurs du pack. | Remonter l'enum d'erreurs partagées à la racine `domain`, ou définir des erreurs par sous-domaine. |
| 13 | 🟢 | `src/domain/pack/error.rs:96` vs `src/application/pack/service.rs:165` | Collision de nommage : `plan_install` désigne le plan domaine (copies planifiées) et le dry-run applicatif (classification contre le disque) — deux sémantiques différentes, même nom. | Renommer l'un des deux (ex. `plan_copies` côté domaine, `dry_run_install` côté application). |

### Conception

| # | Sévérité | Localisation | Finding | Suggestion |
|---|---|---|---|---|
| 14 | 🔴 | `src/presentation/library.rs:48-185` | La découverte de la bibliothèque de packs (variables d'environnement, `current_exe`, `current_dir`, tests `is_dir()` sur le disque) vit dans la couche présentation et effectue des I/O hors `#[cfg(test)]` (`library.rs:154,180`). `rules/presentation.md` l'interdit explicitement (« library.rs test fixtures … are the only exception, inside #[cfg(test)] »). C'est de la logique de composition qui devrait vivre au point d'injection. | Déplacer `PackLibrary` et sa découverte vers l'infrastructure (ou un module de composition appelé depuis `main.rs`) ; la présentation ne reçoit que les racines déjà résolues. |
| 15 | 🔴 | `src/domain/pack/entity.rs:11-14,42-46`, `src/domain/pack/installed.rs:16-19` | `Pack`, `PackItem` et `InstalledPack` exposent tous leurs champs en `pub` mutables, et les tests les mutent directement (`pack.items[0] = …`, `error.rs:225`). `rules/domain.md` l'interdit (« Mutable pub fields on entities: state changes through named methods »). | Passer les champs en privé avec des méthodes nommées — ou, si ce choix pragmatique est assumé, amender la règle pour la refléter. |
| 16 | 🔴 | `src/presentation/tui/app.rs:108-122,152,168-169` | Les erreurs des services sont avalées silencieusement : `pack_service.list().unwrap_or_default()`, `installed_in(…).unwrap_or_default()`, `if let Ok(listing)` dans `refresh_dir`. `rules/presentation.md` règle 5 impose « catch ApplicationError → popup message ». Concrètement : une bibliothèque illisible affiche une liste vide sans aucun message. | Remonter les erreurs dans le `popup` de l'app au lieu de les convertir en listes vides. |
| 17 | 🟡 | `src/application/pack/service.rs:79` | `PackService::find` retourne l'entité domaine `Pack` en API publique, alors que `rules/application.md` interdit de retourner une entité domaine (toujours un DTO). Aucun appelant hors du service : code mort + violation latente. | Supprimer la méthode ou la convertir en DTO si un besoin réel existe. |
| 18 | 🟡 | `src/application/pack/service.rs:120-152` | L'installation n'est pas transactionnelle : les copies sont faites puis l'index est enregistré ; un échec en cours de copie (ou sur `index.record`) laisse des fichiers partiels sans nettoyage ni rollback. Le commentaire « after the copies, never before » assume le choix sans gérer le cas d'échec. | Documenter le comportement partiel assumé, ou ajouter un rollback des copies déjà faites en cas d'échec. |
| 19 | 🟡 | `src/application/pack/service.rs:26-58` | `PackService` se construit dans des états dégradés par convention : `profiles: Option<CliProfileService>` et `default_cli: Option<String>` passés par builders `with_*`. Un service sans profiles « n'installe que les items à destination explicite » — une validité portée par la convention, pas par le type. | Rendre les dépendances obligatoires au constructeur, ou encoder les modes dans le type. |
| 20 | 🟢 | `src/application/pack/service.rs:112` | Fallback `"vibe"` en dur dans la couche application (« the v1 default ») : une décision de configuration fuit dans le service. | Remonter ce défaut dans la configuration (ou le passer en paramètre explicite). |
| 21 | 🟢 | `src/main.rs:131` vs `:142` | Double parsing des arguments : `cli::parse(&args)` est appelé pour déterminer `needs_admin`, puis `cli::run` re-parse (`cli.rs:89`). | Parser une fois et passer le résultat aux deux consommateurs. |
| 22 | 🟢 | `src/presentation/tui/router.rs:202` | `self.confirm.take().unwrap()` : logiquement sûr (le `let-else` en tête de fonction garantit la présence), mais c'est un `unwrap` sur le chemin UI, que `rules/presentation.md` veut sans panic. | Remplacer par un `let Some(dialog) = self.confirm.take() else { return };`. |
| 23 | 🟢 | `Cargo.toml` | `mockall` est en `[dependencies]` (requis par `#[automock]` sur des traits hors test) : poids compilé dans le binaire de release. | Assumer et documenter, ou basculer les `#[automock]` derrière `cfg_attr(test)` pour passer mockall en dev-dependency. |

## Bonnes pratiques observées

- **Gate qualité vert et réellement exécuté** : fmt, clippy strict (tests inclus) et 243 tests passent ; la CI ajoute build multi-plateforme et smoke tests des paquets RPM/DEB.
- **Flux de dépendances strictement entrant respecté dans `src/`** : vérifié par grep — aucun import `domain`/`infrastructure` depuis `presentation`, aucun import `infrastructure` depuis `application`, domaine sans `serde`/`toml`/I/O.
- **Domaine pur et déterministe** : constructeurs validants (`PackName`, `CliId`, `LibraryPath`…), invariants dans les types, erreurs typées sans `String` ni `anyhow`.
- **Protections de chemin pertinentes** : rejet des destinations absolues et évadantes (`..`), détection de collision avant toute écriture, nom de l'index d'installation réservé — le plan est calculé avant le premier write (pas d'écriture partielle sur erreur de validation).
- **Harnais de test soigné** : tests nommés par comportement, infra testée sur `tempfile::TempDir` (jamais de chemins système), `tests/architecture.rs` lui-même couvert par des tests unitaires, IT pilotant le vrai `App` via `TestBackend`.
- **Ports & adapters propres** : traits `automock` dans l'application, adaptateurs `Fs*` confinés dans l'infrastructure, DTO systématiques côté UI, `anyhow` réservé à `main.rs`.
- **Documentation de navigation exemplaire** : `CONTEXT.md` en map « quoi lire / quoi ne pas lire », ADR et plans par évolution (E01–E13).

## Pistes d'amélioration — classées par importance

1. **🔴 Déplacer la découverte `PackLibrary` hors de la présentation** (finding #14) : la violation de couche la plus structurante — de la logique d'environnement et d'I/O disque dans l'UI, au point d'injection contourné. À planifier via `/plan`.
2. **🔴 Durcir `tests/architecture.rs`** (findings #1, #2) : tant que le garde-fou ne détecte ni les chemins qualifiés ni les I/O via `Path`/`std::env`, les règles de couches restent déclaratives. À faire conjointement avec le point 1 pour verrouiller le déplacement.
3. **🔴 Remonter les erreurs dans l'UI** (finding #16) : impact utilisateur direct (panne silencieuse = liste vide). Remplacer les `unwrap_or_default` par des popups d'erreur.
4. **🔴 Trancher les champs `pub` des entités domaine** (finding #15) : soit conformité (champs privés + méthodes), soit amendement assumé de `rules/domain.md`. Une règle non tenue et non amendée est du bruit pour tous les agents.
5. **🟡 Ajouter le job MSRV 1.88 en CI** (finding #3) : faible coût, protège une garantie affichée partout.
6. **🟡 Réaligner la documentation de règles** (findings #7, #8, #4) : arborescence réelle, contradiction thiserror/zéro-crate, matrice de scénarios promise. La doc fait foi pour les agents — sa dérive dégrade toutes les tâches futures.
7. **🟡 Scinder `domain/pack/error.rs` et factoriser les validations de chemin** (findings #9, #10, #11) : dette de structure localisée, refactor à planification douce.
8. **🟡 Couvrir le routeur et les vues pures en UT** (finding #5) et **partager le wiring IT/`main.rs`** (finding #6) : renforce le harnais là où la logique UI concentre le risque.
9. **🟡 Sécuriser l'installation** (finding #18) : documenter le partiellement-assumé ou ajouter un rollback ; et **traiter `PackService::find`** (finding #17) : supprimer ou convertir en DTO.
10. **🟢 Petit nettoyage** (findings #12, #13, #19–#23) : erreurs par sous-domaine, collision de nommage `plan_install`, états dégradés du service, `"vibe"` en dur, double parse, `unwrap` du routeur, mockall en dependencies.

---

*Audit réalisé en lecture seule sur `873c0a2` (main). Seul livrable écrit : ce fichier `AUDIT.md`, à la demande explicite de l'utilisateur. Aucune correction de code, aucun commit.*
