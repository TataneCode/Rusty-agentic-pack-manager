//! Integration UI: renders the split screen with ratatui TestBackend and
//! asserts on the flattened buffer text (pattern rusty-console UI tests).

use std::fs;

use ratatui::{backend::TestBackend, Terminal as RTerminal};

use rusty_agentic_pack_manager::application::cli_profile::service::CliProfileService;
use rusty_agentic_pack_manager::application::explorer::service::ExplorerService;
use rusty_agentic_pack_manager::application::pack::service::PackService;
use rusty_agentic_pack_manager::application::pack_view::service::PackViewService;
use rusty_agentic_pack_manager::infrastructure::cli_profile::loader::FsCliProfileRepository;
use rusty_agentic_pack_manager::infrastructure::filesystem::explorer::{
    FsExplorer, FsInstallDestination,
};
use rusty_agentic_pack_manager::infrastructure::pack::content::FsPackContentRepository;
use rusty_agentic_pack_manager::infrastructure::pack::index::FsInstallIndexRepository;
use rusty_agentic_pack_manager::presentation::tui::app::{App, Focus, PackLine, Popup};
use rusty_agentic_pack_manager::presentation::tui::split_view;
use tempfile::TempDir;

fn test_registry() -> rusty_agentic_pack_manager::domain::cli_profile::profile::CliProfileRegistry {
    use rusty_agentic_pack_manager::domain::cli_profile::profile::{
        CliProfile, CliProfileRegistry, DestinationTemplates,
    };
    use rusty_agentic_pack_manager::domain::cli_profile::value_objects::CliId;
    let profile = |id: &str| {
        CliProfile::new(
            CliId::new(id).unwrap(),
            id.to_string(),
            DestinationTemplates {
                skill: ".agents/skills/{name}/SKILL.md".to_string(),
                skill_dir: Some(".agents/skills/{name}/".to_string()),
                agent: ".vibe/agents/{name}.toml".to_string(),
                agent_dir: None,
                rule: None,
                rule_dir: None,
                command: ".vibe/commands/{name}.toml".to_string(),
                command_dir: None,
            },
        )
        .unwrap()
    };
    CliProfileRegistry::new(vec![profile("vibe"), profile("gemini")])
}

fn pack_repo(
    roots: Vec<std::path::PathBuf>,
) -> rusty_agentic_pack_manager::infrastructure::pack::loader::FsPackRepository {
    rusty_agentic_pack_manager::infrastructure::pack::loader::FsPackRepository::with_profiles(
        roots,
        test_registry(),
    )
    .unwrap()
}

fn make_pack(packs_dir: &std::path::Path) {
    let pack_dir = packs_dir.join("review");
    fs::create_dir_all(pack_dir.join("skills/code-review")).unwrap();
    fs::write(
        pack_dir.join("skills/code-review/SKILL.md"),
        "# Code review skill",
    )
    .unwrap();
    fs::write(
        pack_dir.join("pack.toml"),
        r#"
name = "review"
version = "1.0.0"
description = "Code review pack"
cli = ["vibe"]

[[items]]
kind = "skill"
source = "skills/code-review"
[items.destinations]
vibe = ".agents/skills/code-review"
"#,
    )
    .unwrap();
}

fn build_app(tmp: &TempDir) -> App {
    let packs_dir = tmp.path().join("packs");
    fs::create_dir_all(&packs_dir).unwrap();
    make_pack(&packs_dir);
    fs::create_dir_all(tmp.path().join("start/subdir")).unwrap();
    fs::write(tmp.path().join("start/file.txt"), "x").unwrap();
    wire_app(
        &packs_dir,
        &tmp.path().join("start"),
        &tmp.path().join("clis"),
    )
}

/// A real CliProfileService over tempdir profile fixtures (E17: profiles
/// are a required constructor dependency). Test packs carry explicit
/// destinations, so templates are never rendered.
fn profile_service(
    packs_dir: &std::path::Path,
    profile_root: &std::path::Path,
) -> CliProfileService {
    for id in ["vibe", "gemini"] {
        fs::create_dir_all(profile_root).unwrap();
        fs::write(
            profile_root.join(format!("{id}.toml")),
            format!(
                r#"
[cli]
name = "{id}"
[defaults]
skill = ".agents/skills/{{name}}/SKILL.md"
skill_dir = ".agents/skills/{{name}}/"
agent = ".vibe/agents/{{name}}.toml"
command = ".vibe/commands/{{name}}.toml"
"#
            ),
        )
        .unwrap();
    }
    CliProfileService::new(
        Box::new(FsCliProfileRepository::new(
            vec![profile_root.to_path_buf()],
        )),
        Box::new(FsPackContentRepository::new(vec![packs_dir.to_path_buf()]).unwrap()),
    )
}

fn wire_app(
    packs_dir: &std::path::Path,
    start: &std::path::Path,
    profile_root: &std::path::Path,
) -> App {
    let repo = pack_repo(vec![packs_dir.to_path_buf()]);
    let destination = FsInstallDestination::new(vec![packs_dir.to_path_buf()]);
    let pack_service = PackService::new(
        Box::new(repo),
        Box::new(destination),
        Box::new(FsInstallIndexRepository),
        profile_service(packs_dir, profile_root),
        None,
    );
    let explorer = ExplorerService::new(Box::new(FsExplorer));
    let view_service = PackViewService::new(Box::new(
        FsPackContentRepository::new(vec![packs_dir.to_path_buf()]).unwrap(),
    ));
    App::new(pack_service, explorer, view_service, start.to_path_buf())
}

/// A pack declaring both vibe and gemini, next to the single-CLI `review`.
fn make_multi_cli_pack(packs_dir: &std::path::Path) {
    let pack_dir = packs_dir.join("multi-cli");
    fs::create_dir_all(pack_dir.join("skills/multi")).unwrap();
    fs::write(pack_dir.join("skills/multi/SKILL.md"), "# Multi").unwrap();
    fs::write(
        pack_dir.join("pack.toml"),
        r#"
name = "multi-cli"
version = "1.0.0"
description = "Multi CLI pack"
cli = ["vibe", "gemini"]

[[items]]
kind = "skill"
source = "skills/multi"
[items.destinations]
vibe = ".agents/skills/multi"
gemini = ".gemini/skills/multi"
"#,
    )
    .unwrap();
}

fn render_snapshot(app: &mut App) -> String {
    let backend = TestBackend::new(100, 24);
    let mut terminal = RTerminal::new(backend).unwrap();
    terminal.draw(|f| split_view::render(f, app)).unwrap();
    let mut out = String::new();
    let buffer = terminal.backend().buffer();
    let width = buffer.area().width as usize;
    for y in 0..buffer.area().height as usize {
        let row: String = buffer
            .content()
            .iter()
            .skip(y * width)
            .take(width)
            .map(|c| c.symbol().to_string())
            .collect();
        let trimmed = row.trim_end();
        out.push_str(trimmed);
        out.push('\n');
    }
    out
}

#[test]
fn split_screen_shows_both_panels_and_pack() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    let snapshot = render_snapshot(&mut app);
    assert!(snapshot.contains("Packs"), "packs panel title missing");
    assert!(
        snapshot.contains("Explorer"),
        "explorer panel title missing"
    );
    assert!(snapshot.contains("Vibe"), "CLI group header missing");
    assert!(snapshot.contains("review"), "pack entry missing");
    assert!(snapshot.contains("subdir"), "directory entry missing");
}

#[test]
fn packs_panel_lists_one_row_per_target_cli_and_installs_for_the_row_cli() {
    let tmp = TempDir::new().unwrap();
    let packs_dir = tmp.path().join("packs");
    fs::create_dir_all(&packs_dir).unwrap();
    make_pack(&packs_dir);
    make_multi_cli_pack(&packs_dir);
    fs::create_dir_all(tmp.path().join("start")).unwrap();
    let mut app = wire_app(
        &packs_dir,
        &tmp.path().join("start"),
        &tmp.path().join("clis"),
    );

    let snapshot = render_snapshot(&mut app);
    assert!(
        snapshot.contains("Gemini"),
        "gemini group header missing: {snapshot}"
    );
    assert!(snapshot.contains("Vibe"), "vibe group header missing");
    assert_eq!(
        snapshot.matches("Multi CLI pack").count(),
        2,
        "one row per target CLI: {snapshot}"
    );

    // Rows sort by CLI then name: the first row is multi-cli under gemini.
    assert_eq!(app.packs[0].name, "multi-cli");
    assert_eq!(app.packs[0].clis, vec!["gemini".to_string()]);

    // 'A' installs for the selected row's CLI (gemini), not the pack default.
    app.dispatch(&key(crossterm::event::KeyCode::Char('a')));
    assert!(tmp
        .path()
        .join("start/.gemini/skills/multi/SKILL.md")
        .is_file());
    assert!(!tmp.path().join("start/.agents/skills/multi").exists());
    assert_eq!(app.installed.items.len(), 1);
    assert_eq!(app.installed.items[0].cli, "gemini");

    // The gemini row is gone, the vibe row of the same pack remains.
    let rows: Vec<(&str, &str)> = app
        .packs
        .iter()
        .map(|p| (p.name.as_str(), p.clis[0].as_str()))
        .collect();
    assert!(rows.contains(&("multi-cli", "vibe")));
    assert!(!rows.contains(&("multi-cli", "gemini")));
}

#[test]
fn tab_cycles_through_packs_installed_and_explorer() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    assert_eq!(app.focus, Focus::Packs);
    app.dispatch(&key(crossterm::event::KeyCode::Tab));
    assert_eq!(app.focus, Focus::Installed);
    app.dispatch(&key(crossterm::event::KeyCode::Tab));
    assert_eq!(app.focus, Focus::Explorer);
    app.dispatch(&key(crossterm::event::KeyCode::Tab));
    assert_eq!(app.focus, Focus::Packs);
}

#[test]
fn shift_tab_reverses_the_focus_cycle() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    let back = key(crossterm::event::KeyCode::BackTab);
    assert_eq!(app.focus, Focus::Packs);
    app.dispatch(&back);
    assert_eq!(app.focus, Focus::Explorer, "Shift+Tab from packs goes back");
    app.dispatch(&back);
    assert_eq!(app.focus, Focus::Installed);
    app.dispatch(&back);
    assert_eq!(app.focus, Focus::Packs);
    // mixed forward/backward stays consistent
    app.dispatch(&key(crossterm::event::KeyCode::Tab));
    app.dispatch(&back);
    assert_eq!(app.focus, Focus::Packs);
}

#[test]
fn shift_p_i_e_jump_directly_to_their_panel_from_any_panel() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.focus = Focus::Explorer;
    app.dispatch(&shifted('p'));
    assert_eq!(app.focus, Focus::Packs);
    app.dispatch(&shifted('i'));
    assert_eq!(app.focus, Focus::Installed);
    app.dispatch(&shifted('e'));
    assert_eq!(app.focus, Focus::Explorer);
    // legacy terminals report Shift+letter as the uppercase char alone
    app.dispatch(&key(crossterm::event::KeyCode::Char('P')));
    assert_eq!(app.focus, Focus::Packs);
}

#[test]
fn c_collapses_and_expands_the_cli_group_and_the_header_keeps_the_count() {
    let tmp = TempDir::new().unwrap();
    let packs_dir = tmp.path().join("packs");
    fs::create_dir_all(&packs_dir).unwrap();
    make_pack(&packs_dir); // review, vibe only
    make_multi_cli_pack(&packs_dir); // multi-cli, vibe + gemini
    fs::create_dir_all(tmp.path().join("start")).unwrap();
    let mut app = wire_app(
        &packs_dir,
        &tmp.path().join("start"),
        &tmp.path().join("clis"),
    );

    // rows sort by CLI then name: the cursor starts on the first pack row
    // (multi-cli under gemini), right after the gemini header
    assert!(matches!(
        app.pack_list.selected(),
        Some(PackLine::Pack(p)) if p.clis[0] == "gemini"
    ));
    let snapshot = render_snapshot(&mut app);
    assert!(
        snapshot.contains("Gemini (1)"),
        "count on the CLI line: {snapshot}"
    );
    assert!(
        snapshot.contains("Vibe (2)"),
        "count on the CLI line: {snapshot}"
    );
    assert_eq!(snapshot.matches("Multi CLI pack").count(), 2);

    // 'c' collapses the gemini group: its row disappears, the count stays
    app.dispatch(&key(crossterm::event::KeyCode::Char('c')));
    assert!(app.collapsed_clis.contains("gemini"));
    assert!(app
        .pack_list
        .items
        .iter()
        .all(|l| !matches!(l, PackLine::Pack(p) if p.clis[0] == "gemini")));
    let snapshot = render_snapshot(&mut app);
    assert!(
        snapshot.contains("Gemini (1)"),
        "count stays on the collapsed line: {snapshot}"
    );
    assert_eq!(
        snapshot.matches("Multi CLI pack").count(),
        1,
        "only the vibe row remains: {snapshot}"
    );

    // the cursor stays on the gemini header, so 'c' again expands it back
    assert!(matches!(
        app.pack_list.selected(),
        Some(PackLine::Cli(cli)) if cli == "gemini"
    ));
    app.dispatch(&key(crossterm::event::KeyCode::Char('c')));
    assert!(app.collapsed_clis.is_empty());
    let snapshot = render_snapshot(&mut app);
    assert_eq!(snapshot.matches("Multi CLI pack").count(), 2);
}

#[test]
fn help_uses_lowercase_keys_and_plus_combos_in_all_windows() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);

    // packs panel help
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    let snapshot = render_snapshot(&mut app);
    assert!(snapshot.contains("Tab / Shift+Tab"), "{snapshot}");
    assert!(snapshot.contains("Shift+P/I/E"), "{snapshot}");
    assert!(snapshot.contains("Ctrl+C"), "{snapshot}");
    assert!(snapshot.contains("Install the selected pack"), "{snapshot}");
    assert!(snapshot.contains("Preview the install plan"), "{snapshot}");
    // all descriptions start at the same column, even after a long key label
    // (compare char columns: "↑/↓" are multi-byte)
    let column = |needle: &str| -> usize {
        let line = snapshot.lines().find(|l| l.contains(needle)).unwrap();
        line[..line.find(needle).unwrap()].chars().count()
    };
    assert_eq!(
        column("Direct access: packs"),
        column("Move in the pack list"),
        "help descriptions must be aligned: {snapshot}"
    );
    app.dispatch(&key(crossterm::event::KeyCode::Esc));

    // explorer help: lowercase r/m/d, Shift+D with a plus
    app.focus = Focus::Explorer;
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    let snapshot = render_snapshot(&mut app);
    assert!(snapshot.contains("Shift+D"), "{snapshot}");
    assert!(snapshot.contains("Create a folder here"), "{snapshot}");
    assert!(!snapshot.contains("Ctrl-C"), "combos use '+': {snapshot}");
    app.dispatch(&key(crossterm::event::KeyCode::Esc));

    // confirm dialog hint
    fs::write(tmp.path().join("start/file.txt"), "x").unwrap();
    app.refresh_dir();
    app.dir_entries.state.select(Some(1));
    app.dispatch(&key(crossterm::event::KeyCode::Char('d')));
    let snapshot = render_snapshot(&mut app);
    assert!(snapshot.contains("Enter: confirm"), "{snapshot}");
    assert!(snapshot.contains("Esc: cancel"), "{snapshot}");
    app.dispatch(&key(crossterm::event::KeyCode::Esc));

    // input dialog hint
    app.dispatch(&key(crossterm::event::KeyCode::Char('r')));
    let snapshot = render_snapshot(&mut app);
    assert!(snapshot.contains("Enter: confirm"), "{snapshot}");
    assert!(snapshot.contains("Esc: cancel"), "{snapshot}");
}

#[test]
fn ctrl_c_quits_from_the_viewer_too() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char('v')));
    assert!(app.viewer.is_some());
    app.dispatch(&ctrl('c'));
    assert!(app.quit, "Ctrl+C must quit from the viewer");
}

#[test]
fn popup_closes_with_any_key_in_the_viewer_too() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char('v')));
    assert!(app.viewer.is_some());

    // open the help inside the viewer
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    assert!(matches!(app.popup, Some(Popup::Help)));
    // any mapped key closes the popup, the viewer stays open
    app.dispatch(&key(crossterm::event::KeyCode::Down));
    assert!(
        app.popup.is_none(),
        "arrow must close the popup in the viewer"
    );
    assert!(app.viewer.is_some(), "the viewer must stay open");
    // Space toggles: reopen, then close
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    assert!(matches!(app.popup, Some(Popup::Help)));
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    assert!(app.popup.is_none());
    // Esc closes the viewer when no popup is open
    app.dispatch(&key(crossterm::event::KeyCode::Esc));
    assert!(app.viewer.is_none());
}

#[test]
fn refresh_snaps_the_selection_off_a_cli_header() {
    let tmp = TempDir::new().unwrap();
    let packs_dir = tmp.path().join("packs");
    fs::create_dir_all(&packs_dir).unwrap();
    make_pack(&packs_dir);
    make_multi_cli_pack(&packs_dir);
    fs::create_dir_all(tmp.path().join("start")).unwrap();
    let mut app = wire_app(
        &packs_dir,
        &tmp.path().join("start"),
        &tmp.path().join("clis"),
    );

    // cursor on the gemini header (line 0), then a refresh (install/uninstall)
    app.pack_list.state.select(Some(0));
    assert!(matches!(app.pack_list.selected(), Some(PackLine::Cli(_))));
    app.refresh_dir();
    assert!(
        matches!(app.pack_list.selected(), Some(PackLine::Pack(_))),
        "after a refresh the cursor must sit on a pack row, not a CLI header"
    );
}

#[test]
fn input_dialog_types_uppercase_on_shift_letter_in_both_protocols() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.focus = Focus::Explorer;
    app.dispatch(&key(crossterm::event::KeyCode::Char('r')));
    app.dispatch(&shifted('a')); // kitty: Char('a') + SHIFT
    app.dispatch(&key(crossterm::event::KeyCode::Char('B'))); // legacy: Char('B')
    app.dispatch(&key(crossterm::event::KeyCode::Char('b'))); // plain lowercase
    assert_eq!(app.input.as_ref().unwrap().value, "ABb");
}

#[test]
fn installed_panel_lists_pack_and_hides_it_from_available() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char('a')));

    // r2 lists the installation, with the CLI and item count
    assert_eq!(app.installed.items.len(), 1);
    assert_eq!(app.installed.items[0].name, "review");
    assert_eq!(app.installed.items[0].cli, "vibe");
    let snapshot = render_snapshot(&mut app);
    assert!(
        snapshot.contains("Installed"),
        "installed panel title missing"
    );
    assert!(
        snapshot.contains("review v1.0.0"),
        "installed entry missing"
    );

    // r1 no longer offers the installed pack
    assert!(app.packs.iter().all(|p| p.name != "review"));
    assert!(app
        .pack_list
        .items
        .iter()
        .all(|l| !matches!(l, PackLine::Pack(p) if p.name == "review")));
}

#[test]
fn uninstall_removes_assets_and_restores_pack_as_available() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char('a')));
    assert!(tmp
        .path()
        .join("start/.agents/skills/code-review/SKILL.md")
        .is_file());

    // Close the success popup first (popups have priority over keys), then
    // Tab to the installed panel; U asks for confirmation.
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    app.dispatch(&key(crossterm::event::KeyCode::Tab));
    assert_eq!(app.focus, Focus::Installed);
    app.dispatch(&key(crossterm::event::KeyCode::Char('u')));
    assert!(app.confirm.is_some(), "uninstall must ask for confirmation");

    // confirm with Yes
    app.dispatch(&key(crossterm::event::KeyCode::Up));
    app.dispatch(&key(crossterm::event::KeyCode::Enter));

    // assets are gone, the index entry is dropped, the pack is available again
    assert!(!tmp.path().join("start/.agents/skills/code-review").exists());
    assert!(app.installed.items.is_empty());
    assert!(app.packs.iter().any(|p| p.name == "review"));
    assert!(matches!(
        app.popup,
        Some(rusty_agentic_pack_manager::presentation::tui::app::Popup::Success(_))
    ));
}

#[test]
fn uninstall_cancel_keeps_assets_and_entry() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char('a')));

    app.focus = Focus::Installed;
    app.dispatch(&key(crossterm::event::KeyCode::Char('u')));
    app.dispatch(&key(crossterm::event::KeyCode::Esc));

    assert!(app.confirm.is_none());
    assert_eq!(app.installed.items.len(), 1);
    assert!(tmp
        .path()
        .join("start/.agents/skills/code-review/SKILL.md")
        .is_file());
}

#[test]
fn installed_help_lists_uninstall() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.focus = Focus::Installed;
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    let snapshot = render_snapshot(&mut app);
    assert!(snapshot.contains("Uninstall"), "installed help missing");
}

#[test]
fn apply_installs_in_the_explorer_current_dir_and_refreshes() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char('a')));
    assert!(matches!(
        app.popup,
        Some(rusty_agentic_pack_manager::presentation::tui::app::Popup::Success(_))
    ));
    // files installed under the explorer's current dir (start/)
    assert!(tmp
        .path()
        .join("start/.agents/skills/code-review/SKILL.md")
        .is_file());
    // explorer refreshed: the new .agents dir is listed
    assert!(app
        .dir_entries
        .items
        .iter()
        .any(|(name, is_dir)| name == ".agents" && *is_dir));
}

#[test]
fn space_shows_contextual_help_and_closes() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    let snapshot = render_snapshot(&mut app);
    assert!(snapshot.contains("Help"), "help popup missing");
    assert!(snapshot.contains("Install the selected pack"));
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    assert!(app.popup.is_none());
}

#[test]
fn viewer_opens_with_v_and_lists_files() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char('v')));
    assert!(app.viewer.is_some());
    assert!(app
        .viewer
        .as_ref()
        .unwrap()
        .files
        .items
        .iter()
        .any(|p| p.contains("SKILL.md")));
    app.dispatch(&key(crossterm::event::KeyCode::Esc));
    assert!(app.viewer.is_none());
}

fn key(code: crossterm::event::KeyCode) -> crossterm::event::KeyEvent {
    crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
}

fn shifted(c: char) -> crossterm::event::KeyEvent {
    crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Char(c),
        crossterm::event::KeyModifiers::SHIFT,
    )
}

#[test]
fn plan_preview_on_p_shows_the_install_plan_and_writes_nothing() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char('p')));
    assert!(matches!(
        app.popup,
        Some(rusty_agentic_pack_manager::presentation::tui::app::Popup::Plan(_))
    ));
    let snapshot = render_snapshot(&mut app);
    assert!(snapshot.contains("Plan"), "plan popup title missing");
    assert!(snapshot.contains("review"), "pack name missing");
    assert!(snapshot.contains("ok"), "ok status missing");
    assert!(snapshot.contains("skills/code-review"), "source missing");
    assert!(
        snapshot.contains(".agents/skills/code-review"),
        "destination missing"
    );
    // E04 acceptance: the preview is a dry-run, nothing is written.
    assert!(!tmp.path().join("start/packs_index.toml").exists());
    assert!(!tmp.path().join("start/.agents").exists());

    // Any key closes the popup.
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    assert!(app.popup.is_none());
}

#[test]
fn plan_preview_marks_an_existing_untracked_destination_hors_index() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    // A user file already sits at the destination (no index entry tracks it).
    fs::create_dir_all(tmp.path().join("start/.agents/skills/code-review")).unwrap();
    app.dispatch(&key(crossterm::event::KeyCode::Char('p')));
    let snapshot = render_snapshot(&mut app);
    assert!(snapshot.contains("hors index"), "snapshot: {snapshot}");
}

#[test]
fn packs_help_lists_the_plan_preview_key() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char(' ')));
    let snapshot = render_snapshot(&mut app);
    assert!(
        snapshot.contains("Preview the install plan"),
        "packs help must mention P: {snapshot}"
    );
}

#[test]
fn rename_opens_prefilled_input_and_renames() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    fs::write(tmp.path().join("start/file.txt"), "x").unwrap();
    app.refresh_dir();
    app.focus = Focus::Explorer;

    // select file.txt (dirs first: subdir at 0, file.txt at 1)
    app.dir_entries.state.select(Some(1));
    app.dispatch(&key(crossterm::event::KeyCode::Char('m')));
    let (input, kind) = (app.input.as_ref().unwrap(), app.input_kind.clone());
    assert_eq!(input.value, "file.txt");
    assert!(matches!(
        kind,
        Some(rusty_agentic_pack_manager::presentation::tui::app::InputKind::Rename { .. })
    ));

    // type new name: clear with backspaces then type
    for _ in 0..8 {
        app.dispatch(&key(crossterm::event::KeyCode::Backspace));
    }
    for c in "renamed.txt".chars() {
        app.dispatch(&key(crossterm::event::KeyCode::Char(c)));
    }
    app.dispatch(&key(crossterm::event::KeyCode::Enter));
    assert!(tmp.path().join("start/renamed.txt").is_file());
    assert!(app.input.is_none() && app.input_kind.is_none());
}

#[test]
fn delete_shows_confirm_and_deletes_on_yes() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    fs::write(tmp.path().join("start/file.txt"), "x").unwrap();
    app.refresh_dir();
    app.focus = Focus::Explorer;

    app.dir_entries.state.select(Some(1));
    app.dispatch(&key(crossterm::event::KeyCode::Char('d')));
    assert!(app.confirm.is_some());

    // default is No; select Yes with ArrowUp then confirm
    app.dispatch(&key(crossterm::event::KeyCode::Up));
    app.dispatch(&key(crossterm::event::KeyCode::Enter));
    assert!(app.confirm.is_none());
    assert!(!tmp.path().join("start/file.txt").exists());
}

#[test]
fn delete_cancel_keeps_file() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    fs::write(tmp.path().join("start/file.txt"), "x").unwrap();
    app.refresh_dir();
    app.focus = Focus::Explorer;

    app.dir_entries.state.select(Some(1));
    app.dispatch(&key(crossterm::event::KeyCode::Char('d')));
    app.dispatch(&key(crossterm::event::KeyCode::Esc));
    assert!(app.confirm.is_none());
    assert!(tmp.path().join("start/file.txt").exists());
}

#[test]
fn force_delete_deletes_non_empty_folder_directly() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    fs::create_dir_all(tmp.path().join("start/subdir/inner")).unwrap();
    fs::write(tmp.path().join("start/subdir/inner/x.md"), "#").unwrap();
    app.refresh_dir();
    app.focus = Focus::Explorer;

    app.dir_entries.state.select(Some(0)); // subdir (dirs first)
    app.dispatch(&key(crossterm::event::KeyCode::Char('D')));
    assert!(app.confirm.is_none());
    assert!(!tmp.path().join("start/subdir").exists());
}

#[test]
fn ctrl_c_quits_from_any_mode() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);

    // from the packs panel
    app.dispatch(&ctrl('c'));
    assert!(app.quit);

    // from the explorer panel
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Tab));
    app.dispatch(&ctrl('c'));
    assert!(app.quit);
}

fn ctrl(c: char) -> crossterm::event::KeyEvent {
    crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Char(c),
        crossterm::event::KeyModifiers::CONTROL,
    )
}

#[test]
fn input_dialog_shows_typed_text_even_when_long() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.focus = Focus::Explorer;
    app.dispatch(&key(crossterm::event::KeyCode::Char('r')));

    let long_name = "a-very-long-folder-name-typed-by-the-user";
    for c in long_name.chars() {
        app.dispatch(&key(crossterm::event::KeyCode::Char(c)));
    }
    let snapshot = render_snapshot(&mut app);
    // the tail of the typed text and the cursor must be visible
    let tail: String = long_name.chars().skip(20).collect();
    assert!(
        snapshot.contains(&tail),
        "typed text tail should be visible in the input dialog"
    );
    assert!(snapshot.contains('_'), "cursor should be visible");
}

#[test]
fn viewer_opens_on_pack_toml() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_app(&tmp);
    app.dispatch(&key(crossterm::event::KeyCode::Char('v')));
    let viewer = app.viewer.as_ref().expect("viewer open");
    assert_eq!(
        viewer.files.selected().map(String::as_str),
        Some("pack.toml"),
        "viewer must open on the manifest"
    );
    assert!(!viewer.lines.is_empty(), "manifest content is loaded");
}

#[test]
fn corrupt_install_index_surfaces_an_error_popup_at_startup() {
    let tmp = TempDir::new().unwrap();
    let packs_dir = tmp.path().join("packs");
    fs::create_dir_all(&packs_dir).unwrap();
    make_pack(&packs_dir);
    let start = tmp.path().join("start");
    fs::create_dir_all(&start).unwrap();
    fs::write(start.join("packs_index.toml"), "not valid toml [[[").unwrap();

    let mut app = wire_app(&packs_dir, &start, &tmp.path().join("clis"));
    // E18 #16: the unreadable index surfaces as an error popup instead of
    // a silently empty Installed panel.
    match &app.popup {
        Some(Popup::Error(message)) => assert!(message.contains("install index"), "{message}"),
        Some(_) => panic!("expected an error popup"),
        None => panic!("expected an error popup, got none"),
    }
    // The healthy pack list still rendered.
    assert!(!app.packs.is_empty());
    let snapshot = render_snapshot(&mut app);
    assert!(
        snapshot.contains("Error"),
        "popup not rendered:\n{snapshot}"
    );
}
