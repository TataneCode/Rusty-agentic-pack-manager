# User scenario matrix

This matrix maps every integration suite in `tests/` to the user or architecture
scenarios it covers. It is the coverage map referenced by
[rules/testing.md](../rules/testing.md); co-located unit tests remain documented
with their modules and are not duplicated here.

| Suite | Scenarios covered | How it is driven |
|---|---|---|
| [architecture.rs](../tests/architecture.rs) | Presentation never references domain/infrastructure, never performs direct filesystem/environment I/O (test modules included), and application never references infrastructure. Detector cases cover qualified paths, comments, string literals and DTO field access. | Real `src/` scan plus in-memory detector unit tests. |
| [cli_cross_compat.rs](../tests/cli_cross_compat.rs) | Every shipped CLI profile renders the contracted destination for file skills, directory skills, agents, rules and commands; the cross-CLI pack installs and uninstalls cleanly for every shipped CLI. | Real shipped `clis/` profiles and tempdir packs through the composition-root `PackService`. |
| [cli_headless.rs](../tests/cli_headless.rs) | Help and removed/invalid commands use the documented exit codes; install honors default CLI/destination, collisions and `--force`; the index is written; uninstall removes recorded assets; unknown packs fail; read-only commands do not create the user library. | Real `rapm` binary in an isolated tempdir environment, without a TTY. |
| [cli_profiles.rs](../tests/cli_profiles.rs) | A profiled CLI installs without explicit destinations; a user profile overrides the shipped one; a CLI without a profile is rejected; every shipped pack produces a valid install plan and destination for each of its declared CLIs. | Real repositories and services on tempdir fixtures, plus the shipped packs and profiles. |
| [config_cli.rs](../tests/config_cli.rs) | XDG defaults apply without a config file; `packs_dir` relocates the writable library and resolves relative paths; `default_cli` selects or falls back to the pack's first CLI; tilde paths, malformed TOML and unknown profiles are reported with their config context. | Real `rapm` binary with an isolated `XDG_CONFIG_HOME` and tempdir library. |
| [pack_admin.rs](../tests/pack_admin.rs) | `add` imports kind directories into the canonical layout and generates the manifest; explicit names and `--force` work; empty, missing or conflicting inputs fail; an added pack installs; `remove` deletes only user-library packs and rejects invalid names. | Real `rapm` binary on tempdir workspaces. |
| [pack_install.rs](../tests/pack_install.rs) | A real pack installs with collision/overwrite handling; the index records and upserts entries; uninstall removes exactly the recorded assets; a collision leaves the existing index unchanged; explorer creation/listing and missing-pack errors work; every shipped pack installs for Vibe and Gemini when declared. | Composition-root services and real filesystem adapters on tempdirs, plus the shipped packs. |
| [split_screen_ui.rs](../tests/split_screen_ui.rs) | Split-screen rendering, focus and CLI groups; contextual help; install for the selected row CLI in the explorer directory; plan preview; installed-panel visibility and uninstall/cancel; viewer; rename/delete/force-delete; input, popups and Ctrl-C; corrupt install index surfaces an error popup. | Real `App` built through the composition root, dispatched key events and rendered with `ratatui::backend::TestBackend`. |

Every new user-facing behavior must add a scenario to the relevant suite and
update this matrix in the same change. A new integration suite must also get its
own row.
