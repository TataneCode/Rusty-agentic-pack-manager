use ratatui::{
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::presentation::tui::app::{App, Focus, Popup};
use crate::presentation::tui::common::action_bar;
use crate::presentation::tui::common::help;
use crate::presentation::tui::common::theme::Theme;
use crate::presentation::tui::common::widgets;

/// Main screen: split packs/explorer + action bar + popups.
pub fn render(frame: &mut Frame, app: &mut App) {
    if app.viewer.is_some() {
        crate::presentation::tui::viewer::view::render(frame, app);
        render_popups(frame, app);
        return;
    }

    let area = frame.area();
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(3),
        Constraint::Length(3),
    ])
    .split(area);

    render_header(frame, chunks[0], app);

    let panels = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    let left =
        Layout::vertical([Constraint::Percentage(60), Constraint::Percentage(40)]).split(panels[0]);

    render_packs_panel(frame, left[0], app);
    render_installed_panel(frame, left[1], app);
    render_explorer_panel(frame, panels[1], app);

    action_bar::render_action_bar(frame, chunks[2], &action_bar::base_footer_text());

    render_input(frame, app);
    render_confirm(frame, app);
    render_popups(frame, app);
}

/// Display label of a CLI identifier DTO (e.g. "vibe" -> "Vibe"). Pure
/// presentation: the DTO carries the raw id, the label is rendered here.
fn cli_label(cli: &str) -> String {
    let mut chars = cli.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => cli.to_string(),
    }
}

/// Application title header (rusty-console layout: header / content /
/// action bar, all in shared section blocks).
fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let selected = app
        .selected_pack()
        .map(|p| format!(" — {} v{}", p.name, p.version))
        .unwrap_or_default();
    let title = format!(" Rusty Agentic Pack Manager{selected} ");
    let header = Paragraph::new(ratatui::text::Text::from(Span::styled(
        title,
        Theme::title_style(),
    )))
    .block(Theme::section_block(None));
    frame.render_widget(header, area);
}

fn render_packs_panel(frame: &mut Frame, area: Rect, app: &mut App) {
    let block = Theme::block("Packs", app.focus == Focus::Packs);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // The panel lines come straight from app.pack_list (CLI group headers
    // + pack rows of non-collapsed groups), so the highlight is line-aligned.
    // Each CLI header shows the number of available packs of that CLI, even
    // when the group is collapsed with 'c'.
    let mut lines: Vec<Line> = Vec::new();
    for line in app.pack_list.items.clone() {
        match line {
            crate::presentation::tui::app::PackLine::Cli(cli) => {
                let label = if cli.is_empty() {
                    "Unknown".to_string()
                } else {
                    cli_label(&cli)
                };
                let count = app
                    .packs
                    .iter()
                    .filter(|p| p.clis.first().cloned().unwrap_or_default() == cli)
                    .count();
                let collapsed = app.collapsed_clis.contains(&cli);
                let marker = if collapsed { "▸" } else { "▾" };
                lines.push(Line::from(Span::styled(
                    format!(" {label} ({count}) {marker} "),
                    Theme::header_style(),
                )));
            }
            crate::presentation::tui::app::PackLine::Pack(pack) => {
                lines.push(Line::from(Span::raw(format!(
                    " {} v{} — {} ({} items)",
                    pack.name, pack.version, pack.description, pack.item_count
                ))));
            }
        }
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            " No packs found",
            Theme::error_style(),
        )));
    }

    let mut state = app.pack_list.state;
    widgets::render_lines(frame, inner, lines, &mut state);
    app.pack_list.state = state;
}

fn render_installed_panel(frame: &mut Frame, area: Rect, app: &mut App) {
    let focused = app.focus == Focus::Installed;
    let block = Theme::block("Installed", focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines = Vec::new();
    for entry in app.installed.items.clone() {
        lines.push(Line::from(Span::raw(format!(
            " {} v{} — {} ({} item(s))",
            entry.name,
            entry.version,
            cli_label(&entry.cli),
            entry.paths.len()
        ))));
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            " None installed",
            Theme::file_style(),
        )));
    }

    let mut state = app.installed.state;
    widgets::render_lines(frame, inner, lines, &mut state);
    app.installed.state = state;
}

fn render_explorer_panel(frame: &mut Frame, area: Rect, app: &mut App) {
    let focused = app.focus == Focus::Explorer;
    let title = format!("Explorer — {}", app.current_dir.display());
    let block = Theme::block(&title, focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines = Vec::new();
    for (name, is_dir) in app.dir_entries.items.clone() {
        let span = if is_dir {
            Span::styled(format!(" {name}/"), Theme::dir_style())
        } else {
            Span::styled(format!(" {name}"), Theme::file_style())
        };
        lines.push(Line::from(span));
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::raw(" (empty)")));
    }

    let mut state = app.dir_entries.state;
    widgets::render_lines(frame, inner, lines, &mut state);
    app.dir_entries.state = state;
}

fn render_input(frame: &mut Frame, app: &App) {
    let Some(input) = &app.input else {
        return;
    };
    let title = match &app.input_kind {
        Some(crate::presentation::tui::app::InputKind::Rename { .. }) => " New name ",
        _ => " New folder name ",
    };
    let area = action_bar::centered_rect(frame.area(), 60, 20);
    frame.render_widget(ratatui::widgets::Clear, area);
    input.render(frame, area, title);
    let hint_area = Rect {
        x: area.x,
        y: area.y + area.height.saturating_sub(1),
        width: area.width,
        height: 1,
    };
    frame.render_widget(
        ratatui::widgets::Paragraph::new(Line::from(Span::styled(
            " Enter: confirm · Esc: cancel",
            Theme::file_style(),
        ))),
        hint_area,
    );
}

fn render_confirm(frame: &mut Frame, app: &App) {
    use ratatui::text::Span;
    let Some(dialog) = &app.confirm else {
        return;
    };
    let yes = Span::styled(
        if dialog.selected_yes {
            " [Yes] "
        } else {
            "  Yes  "
        },
        Theme::highlight_style(),
    );
    let no = Span::styled(
        if dialog.selected_yes {
            "  No  "
        } else {
            " [No] "
        },
        if dialog.selected_yes {
            Theme::file_style()
        } else {
            Theme::highlight_style()
        },
    );
    let lines = vec![
        Line::from(Span::styled(
            format!(" {} ", dialog.message),
            Theme::error_style(),
        )),
        Line::from(vec![yes, no]),
        Line::from(Span::styled(
            " ←/→ or Tab: select · Enter: confirm · Esc: cancel",
            Theme::file_style(),
        )),
    ];
    action_bar::render_popup(frame, frame.area(), " Confirm ", lines);
}

fn render_popups(frame: &mut Frame, app: &App) {
    match &app.popup {
        Some(Popup::Help) => {
            let lines = match (&app.viewer.is_some(), &app.focus) {
                (true, _) => help::viewer_help(),
                (false, Focus::Packs) => help::packs_help(),
                (false, Focus::Installed) => help::installed_help(),
                (false, Focus::Explorer) => help::explorer_help(),
            };
            action_bar::render_popup(frame, frame.area(), " Help ", lines);
        }
        Some(Popup::Error(message)) => {
            let lines = vec![Line::from(Span::styled(
                message.clone(),
                Theme::error_style(),
            ))];
            action_bar::render_popup(frame, frame.area(), " Error ", lines);
        }
        Some(Popup::Success(message)) => {
            let lines = vec![Line::from(Span::styled(
                message.clone(),
                Theme::help_style(),
            ))];
            action_bar::render_popup(frame, frame.area(), " Success ", lines);
        }
        Some(Popup::Plan(plan)) => {
            let mut lines = vec![Line::from(Span::styled(
                format!(
                    "'{}' for {} in {} — {} entr(y/ies)",
                    plan.pack_name,
                    plan.cli,
                    plan.target_root,
                    plan.entries.len()
                ),
                Theme::header_style(),
            ))];
            for entry in &plan.entries {
                lines.push(Line::from(format!(
                    "{}  {} -> {}",
                    entry.status.as_str(),
                    entry.source,
                    entry.destination
                )));
            }
            action_bar::render_popup(frame, frame.area(), " Plan ", lines);
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::tui::app::fixtures::test_app;

    #[test]
    fn cli_label_capitalizes_the_first_letter() {
        assert_eq!(cli_label("vibe"), "Vibe");
        assert_eq!(cli_label("gemini"), "Gemini");
        assert_eq!(cli_label("opencode"), "Opencode");
    }

    #[test]
    fn cli_label_keeps_an_empty_id_empty() {
        assert_eq!(cli_label(""), "");
    }

    #[test]
    fn render_shows_the_empty_state_of_every_panel() {
        let mut app = test_app(|_| {});
        let backend = ratatui::backend::TestBackend::new(100, 24);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for cell in buffer.content() {
            text.push_str(cell.symbol());
        }
        assert!(text.contains("Rusty Agentic Pack Manager"));
        assert!(text.contains("No packs found"));
        assert!(text.contains("None installed"));
        assert!(text.contains("(empty)"));
    }
}
