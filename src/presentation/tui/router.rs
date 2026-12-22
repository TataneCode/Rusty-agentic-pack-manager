use crate::presentation::tui::app::{App, ConfirmDialog, ConfirmKind, Focus, InputKind, Popup};
use crate::presentation::tui::common::keys::{map_key, AppAction, KeyContext};

/// Screen routing: maps user actions to handlers (pattern rusty-console
/// router.rs, synchronous). Screens: split screen, viewer, dialogs.
impl App {
    pub fn highlighter(&self) -> &crate::presentation::tui::viewer::highlight::Highlighter {
        &self.highlighter
    }

    pub fn key_context(&self) -> KeyContext {
        if self.input.is_some() {
            return KeyContext::Dialog;
        }
        if self.viewer.is_some() {
            return KeyContext::Viewer;
        }
        match self.focus {
            Focus::Packs => KeyContext::PacksPanel,
            Focus::Installed => KeyContext::InstalledPanel,
            Focus::Explorer => KeyContext::ExplorerPanel,
        }
    }

    pub fn dispatch(&mut self, key: &crossterm::event::KeyEvent) {
        let context = self.key_context();

        if self.confirm.is_some() {
            self.handle_confirm_key(key);
            return;
        }

        if self.input.is_some() {
            self.handle_input_key(key);
            return;
        }

        let Some(action) = map_key(key, context) else {
            return;
        };

        // Quit works from any mode/focus/popup (advertised as Ctrl-C).
        if let AppAction::Quit = action {
            self.quit = true;
            return;
        }
        // Popup has priority over everything else (viewer included): any
        // mapped key closes it.
        if self.popup.is_some() {
            self.popup = None;
            return;
        }

        if self.viewer.is_some() {
            self.handle_viewer_action(action);
            return;
        }

        self.handle_action(action);
    }

    fn handle_action(&mut self, action: AppAction) {
        // Direct panel access and reverse focus work from any panel.
        match action {
            AppAction::FocusPacks => self.focus = Focus::Packs,
            AppAction::FocusInstalled => self.focus = Focus::Installed,
            AppAction::FocusExplorer => self.focus = Focus::Explorer,
            AppAction::ToggleFocusBack => {
                self.focus = match self.focus {
                    Focus::Packs => Focus::Explorer,
                    Focus::Installed => Focus::Packs,
                    Focus::Explorer => Focus::Installed,
                };
            }
            _ => match self.focus {
                Focus::Packs => self.handle_packs_action(action),
                Focus::Installed => self.handle_installed_action(action),
                Focus::Explorer => self.handle_explorer_action(action),
            },
        }
    }

    fn handle_packs_action(&mut self, action: AppAction) {
        match action {
            AppAction::NavigateUp => self.pack_list.select_previous(),
            AppAction::NavigateDown => self.pack_list.select_next(),
            AppAction::Apply => self.install_here(),
            AppAction::PlanPreview => self.preview_plan(),
            AppAction::View => self.open_viewer(),
            AppAction::ToggleCliGroup => self.toggle_cli_group(),
            AppAction::Help => self.popup = Some(Popup::Help),
            AppAction::ToggleFocus => self.focus = Focus::Installed,
            _ => {}
        }
    }

    fn handle_installed_action(&mut self, action: AppAction) {
        match action {
            AppAction::NavigateUp => self.installed.select_previous(),
            AppAction::NavigateDown => self.installed.select_next(),
            AppAction::Uninstall => self.ask_uninstall(),
            AppAction::Help => self.popup = Some(Popup::Help),
            AppAction::ToggleFocus => self.focus = Focus::Explorer,
            _ => {}
        }
    }

    fn handle_explorer_action(&mut self, action: AppAction) {
        match action {
            AppAction::NavigateUp => self.dir_entries.select_previous(),
            AppAction::NavigateDown => self.dir_entries.select_next(),
            AppAction::Enter => self.open_selected_dir(),
            AppAction::Back => self.go_parent(),
            AppAction::CreateFolder => {
                self.input = Some(Default::default());
                self.input_kind = Some(InputKind::CreateFolder);
            }
            AppAction::Rename => self.start_rename(),
            AppAction::Delete => self.ask_delete(false),
            AppAction::ForceDelete => self.ask_delete(true),
            AppAction::Help => self.popup = Some(Popup::Help),
            AppAction::ToggleFocus => self.focus = Focus::Packs,
            _ => {}
        }
    }

    fn ask_uninstall(&mut self) {
        let Some(entry) = self.selected_installed() else {
            return;
        };
        let (name, cli, count) = (entry.name.clone(), entry.cli.clone(), entry.paths.len());
        self.confirm = Some(ConfirmDialog {
            message: format!("Uninstall '{name}' ({cli}) — remove {count} item(s)?"),
            selected_yes: false,
            kind: ConfirmKind::Uninstall { name, cli },
        });
    }

    fn execute_uninstall(&mut self, name: &str, cli: &str) {
        let root = self.current_dir.to_string_lossy().into_owned();
        match self.pack_service.uninstall(name, cli, &root) {
            Ok(result) => {
                self.refresh_dir();
                self.popup = Some(Popup::Success(format!(
                    "{} uninstalled: {} item(s) removed from {}",
                    result.pack_name, result.removed_count, root
                )));
            }
            Err(err) => self.show_error(err.to_string()),
        }
    }

    fn start_rename(&mut self) {
        let Some((name, _)) = self.dir_entries.selected() else {
            return;
        };
        let mut input = crate::presentation::tui::common::widgets::TextInput::new();
        input.value = name.clone();
        input.cursor = name.len();
        self.input = Some(input);
        self.input_kind = Some(InputKind::Rename {
            original: name.clone(),
        });
    }

    fn ask_delete(&mut self, force: bool) {
        let Some((name, _)) = self.dir_entries.selected() else {
            return;
        };
        if force {
            let name = name.clone();
            self.execute_delete(&name);
        } else {
            self.confirm = Some(ConfirmDialog {
                message: format!("Delete '{name}'?"),
                selected_yes: false,
                kind: ConfirmKind::Delete { name: name.clone() },
            });
        }
    }

    fn execute_delete(&mut self, name: &str) {
        let parent = self.current_dir.to_string_lossy().into_owned();
        match self.explorer.remove(&parent, name) {
            Ok(()) => self.refresh_dir(),
            Err(err) => self.show_error(err.to_string()),
        }
    }

    fn handle_confirm_key(&mut self, key: &crossterm::event::KeyEvent) {
        use crossterm::event::KeyCode;
        let Some(dialog) = &mut self.confirm else {
            return;
        };
        match key.code {
            KeyCode::Left | KeyCode::Right | KeyCode::Tab => {
                dialog.selected_yes = !dialog.selected_yes;
            }
            KeyCode::Up | KeyCode::Char('k') => dialog.selected_yes = true,
            KeyCode::Down | KeyCode::Char('j') => dialog.selected_yes = false,
            KeyCode::Enter => {
                let Some(dialog) = self.confirm.take() else {
                    return;
                };
                if dialog.selected_yes {
                    match &dialog.kind {
                        ConfirmKind::Delete { name } => {
                            let name = name.clone();
                            self.execute_delete(&name);
                        }
                        ConfirmKind::Uninstall { name, cli } => {
                            let (name, cli) = (name.clone(), cli.clone());
                            self.execute_uninstall(&name, &cli);
                        }
                    }
                }
            }
            KeyCode::Esc => self.confirm = None,
            _ => {}
        }
    }

    fn open_selected_dir(&mut self) {
        let Some((name, is_dir)) = self.dir_entries.selected() else {
            return;
        };
        if !*is_dir {
            return;
        }
        let next = self.current_dir.join(name);
        match self.explorer.is_dir(&next.to_string_lossy()) {
            Ok(true) => {
                self.current_dir = next;
                self.refresh_dir();
            }
            Ok(false) => {}
            Err(err) => self.show_error(err.to_string()),
        }
    }

    fn go_parent(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            self.current_dir = parent.to_path_buf();
            self.refresh_dir();
        }
    }

    /// Preview the install plan of the selected pack row (E04, 'p'): the
    /// pack is listed once per target CLI, so the plan is computed for the
    /// CLI of the selected row, in the explorer's current directory.
    /// 'a' stays the direct install.
    fn preview_plan(&mut self) {
        let Some(pack) = self.selected_pack() else {
            return;
        };
        let pack_name = pack.name.clone();
        let row_cli = pack.clis.first().cloned();
        let cli = match row_cli {
            Some(cli) => cli,
            None => match self.pack_service.default_cli(&pack_name) {
                Ok(cli) => cli,
                Err(err) => {
                    self.show_error(err.to_string());
                    return;
                }
            },
        };
        let root = self.current_dir.to_string_lossy().into_owned();
        match self.pack_service.plan_install(&pack_name, &cli, &root) {
            Ok(plan) => self.popup = Some(Popup::Plan(plan)),
            Err(err) => self.show_error(err.to_string()),
        }
    }

    /// Install the selected pack row in the explorer's current directory
    /// (user decision: 'a' alone, no separate install mode). The pack is
    /// listed once per target CLI: the row's CLI is the install target.
    /// The headless CLI keeps the default_cli rule (application layer).
    fn install_here(&mut self) {
        let Some(pack) = self.selected_pack() else {
            return;
        };
        let pack_name = pack.name.clone();
        let row_cli = pack.clis.first().cloned();
        let cli = match row_cli {
            Some(cli) => cli,
            None => match self.pack_service.default_cli(&pack_name) {
                Ok(cli) => cli,
                Err(err) => {
                    self.show_error(err.to_string());
                    return;
                }
            },
        };
        let root = self.current_dir.to_string_lossy().into_owned();
        match self.pack_service.install(&pack_name, &cli, &root, false) {
            Ok(result) => {
                self.refresh_dir();
                self.popup = Some(Popup::Success(format!(
                    "{} installed: {} item(s) into {}",
                    result.pack_name, result.copied_count, result.target_root
                )));
            }
            Err(err) => self.show_error(err.to_string()),
        }
    }

    fn handle_input_key(&mut self, key: &crossterm::event::KeyEvent) {
        use crossterm::event::{KeyCode, KeyModifiers};
        if self.input.is_none() {
            return;
        }
        match key.code {
            KeyCode::Esc => {
                self.input = None;
                self.input_kind = None;
            }
            KeyCode::Enter => {
                if let Some(input) = self.input.take() {
                    let kind = self.input_kind.take();
                    let parent = self.current_dir.to_string_lossy().into_owned();
                    let result = match kind {
                        Some(InputKind::Rename { original }) => {
                            self.explorer.rename(&parent, &original, &input.value)
                        }
                        _ => self.explorer.create_dir(&parent, &input.value),
                    };
                    match result {
                        Ok(()) => self.refresh_dir(),
                        Err(err) => self.show_error(err.to_string()),
                    }
                }
            }
            KeyCode::Backspace => {
                if let Some(input) = &mut self.input {
                    input.backspace();
                }
            }
            KeyCode::Char(c) => {
                if let Some(input) = &mut self.input {
                    // Same Shift+letter normalization as map_key: kitty
                    // reports Char('p')+SHIFT, legacy Char('P'); both must
                    // type 'P'.
                    let c = if key.modifiers.contains(KeyModifiers::SHIFT) && c.is_ascii_lowercase()
                    {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    };
                    input.input(c);
                }
            }
            _ => {}
        }
    }

    fn handle_viewer_action(&mut self, action: AppAction) {
        let Some(viewer) = &mut self.viewer else {
            return;
        };
        match action {
            AppAction::ToggleFocus | AppAction::ToggleFocusBack => {
                if !viewer.files.items.is_empty() {
                    viewer.show_content = !viewer.show_content
                }
            }
            AppAction::NavigateUp => {
                if viewer.show_content {
                    viewer.content_scroll = viewer.content_scroll.saturating_sub(1);
                } else {
                    viewer.files.select_previous();
                    self.load_viewer_content();
                }
            }
            AppAction::NavigateDown => {
                if viewer.show_content {
                    let max_scroll = viewer.lines.len().saturating_sub(1) as u16;
                    viewer.content_scroll = (viewer.content_scroll + 1).min(max_scroll);
                } else {
                    viewer.files.select_next();
                    self.load_viewer_content();
                }
            }
            AppAction::Back => viewer.show_content = false,
            AppAction::Close => self.viewer = None,
            AppAction::Enter => viewer.show_content = true,
            AppAction::Help => self.popup = Some(Popup::Help),
            _ => {}
        }
    }

    fn load_viewer_content(&mut self) {
        let Some(viewer) = &self.viewer else {
            return;
        };
        let Some(path) = viewer.files.selected().cloned() else {
            return;
        };
        let pack = viewer.pack.clone();
        if let Ok(content) = self.view_service.read(&pack, &path) {
            let lines = self.highlighter.highlight(&path, &content);
            if let Some(viewer) = &mut self.viewer {
                viewer.lines = lines;
                viewer.content_scroll = 0;
            }
        }
    }

    pub fn open_viewer(&mut self) {
        let Some(pack) = self.selected_pack() else {
            return;
        };
        let pack_name = pack.name.clone();
        match self.view_service.list_viewable(&pack_name) {
            Ok(files) => {
                let paths: Vec<String> = files.into_iter().map(|f| f.path).collect();
                let mut viewer = crate::presentation::tui::app::ViewerState {
                    pack: pack_name.clone(),
                    files: crate::presentation::tui::common::widgets::SelectList::new(paths),
                    lines: Vec::new(),
                    content_scroll: 0,
                    show_content: false,
                };
                if let Some(first) = viewer.files.items.first().cloned() {
                    if let Ok(content) = self.view_service.read(&pack_name, &first) {
                        viewer.lines = self.highlighter.highlight(&first, &content);
                    }
                }
                self.viewer = Some(viewer);
            }
            Err(err) => self.show_error(err.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::tui::app::fixtures::{ctrl_c, key, test_app};
    use crossterm::event::KeyCode;

    fn confirm(kind: ConfirmKind, selected_yes: bool) -> ConfirmDialog {
        ConfirmDialog {
            message: "Sure?".to_string(),
            selected_yes,
            kind,
        }
    }

    #[test]
    fn confirm_escape_closes_the_dialog_without_action() {
        let mut app = test_app(|repo| {
            repo.expect_remove().never();
        });
        app.confirm = Some(confirm(
            ConfirmKind::Delete {
                name: "x".to_string(),
            },
            false,
        ));
        app.dispatch(&key(KeyCode::Esc));
        assert!(app.confirm.is_none());
    }

    #[test]
    fn confirm_enter_on_no_closes_without_action() {
        let mut app = test_app(|repo| {
            repo.expect_remove().never();
        });
        app.confirm = Some(confirm(
            ConfirmKind::Delete {
                name: "x".to_string(),
            },
            false,
        ));
        app.dispatch(&key(KeyCode::Enter));
        assert!(app.confirm.is_none());
    }

    #[test]
    fn confirm_enter_on_yes_dispatches_the_delete_and_refreshes() {
        let mut app = test_app(|repo| {
            repo.expect_remove()
                .times(1)
                .with(
                    mockall::predicate::eq("/start"),
                    mockall::predicate::eq("x"),
                )
                .returning(|_, _| Ok(()));
        });
        app.confirm = Some(confirm(
            ConfirmKind::Delete {
                name: "x".to_string(),
            },
            true,
        ));
        app.dispatch(&key(KeyCode::Enter));
        assert!(app.confirm.is_none());
        // The remove expectation (verified at drop) proves the dispatch;
        // refresh_dir ran against the mocked empty listing.
    }

    #[test]
    fn confirm_enter_on_yes_reports_an_unknown_uninstall_as_an_error_popup() {
        let mut app = test_app(|_| {});
        app.confirm = Some(confirm(
            ConfirmKind::Uninstall {
                name: "tdd".to_string(),
                cli: "vibe".to_string(),
            },
            true,
        ));
        app.dispatch(&key(KeyCode::Enter));
        assert!(app.confirm.is_none());
        match &app.popup {
            Some(Popup::Error(_)) => {}
            _ => panic!("expected an error popup for the unknown install"),
        }
    }

    #[test]
    fn confirm_arrow_keys_drive_the_selection() {
        let mut app = test_app(|_| {});
        app.confirm = Some(confirm(
            ConfirmKind::Delete {
                name: "x".to_string(),
            },
            false,
        ));
        app.dispatch(&key(KeyCode::Right));
        assert!(app.confirm.as_ref().unwrap().selected_yes);
        app.dispatch(&key(KeyCode::Left));
        assert!(!app.confirm.as_ref().unwrap().selected_yes);
        app.dispatch(&key(KeyCode::Up));
        assert!(app.confirm.as_ref().unwrap().selected_yes);
        app.dispatch(&key(KeyCode::Down));
        assert!(!app.confirm.as_ref().unwrap().selected_yes);
    }

    #[test]
    fn a_mapped_key_closes_a_popup_before_reaching_the_panels() {
        let mut app = test_app(|_| {});
        app.popup = Some(Popup::Help);
        app.dispatch(&key(KeyCode::Down));
        assert!(app.popup.is_none());
        assert_eq!(app.focus, Focus::Packs);
    }

    #[test]
    fn ctrl_c_quits_from_any_state() {
        let mut app = test_app(|_| {});
        app.popup = Some(Popup::Help);
        app.dispatch(&ctrl_c());
        assert!(app.quit);
    }
}
