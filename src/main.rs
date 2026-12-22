use anyhow::{Context, Result};

use rusty_agentic_pack_manager::application::error::ApplicationError;
use rusty_agentic_pack_manager::composition;
use rusty_agentic_pack_manager::infrastructure::filesystem::library::PackLibrary;
use rusty_agentic_pack_manager::presentation::cli;
use rusty_agentic_pack_manager::presentation::tui::event::EventHandler;
use rusty_agentic_pack_manager::presentation::tui::split_view;

fn exit_with_error(err: ApplicationError) -> ! {
    eprintln!("error: {err}");
    // Usage errors exit 2 (shell convention), runtime errors 1.
    let code = match err {
        ApplicationError::Usage(_) => 2,
        _ => 1,
    };
    std::process::exit(code);
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = composition::load_config()?;
    let library = PackLibrary::discover_with(&config).ok_or_else(|| {
        anyhow::anyhow!(
            "no pack library found (expected the user library under the XDG data dir, ./packs next to the binary, ./packs in cwd, or /usr/share/rusty-agentic-pack-manager/packs)"
        )
    })?;
    composition::validate_config(&library, &config)?;

    // The CLI runs before any terminal setup: `rapm <subcommand>` never
    // enters raw mode, `rapm` alone launches the TUI.
    if cli::is_cli_invocation(&args) {
        // Parse once (E19 #21), then DI: the admin service (the only one
        // writing to the user library) is built solely for `add`/`remove`,
        // so that `install`/`uninstall`/`help` stay strictly read-only.
        let command = match cli::parse(&args) {
            Ok(command) => command,
            Err(err) => exit_with_error(err),
        };
        let needs_admin = matches!(
            &command,
            Some(cli::CliCommand::Add(_) | cli::CliCommand::Remove { .. })
        );
        let admin = if needs_admin {
            Some(composition::build_admin_service(&library)?)
        } else {
            None
        };
        let pack = composition::build_pack_service(&library, config.default_cli.clone())?;
        let cwd = std::env::current_dir().context("cannot read current directory")?;
        match cli::run(command, &pack, admin.as_ref(), &cwd) {
            Ok(code) => std::process::exit(code),
            Err(err) => exit_with_error(err),
        }
    }

    // The user library is the first read root: make sure it exists so the
    // TUI also starts on a fresh machine (idempotent create_dir_all via the
    // LibraryInitializer port).
    composition::ensure_user_root(&library)?;

    let start_dir = std::env::current_dir().context("cannot read current directory")?;

    // ratatui::init(): raw mode + alternate screen + panic hook. Paired with
    // ratatui::restore() in the exit path below (review finding: the terminal
    // was never set up, making every keypress line-buffered).
    let mut terminal = ratatui::init();
    let events = EventHandler::default();

    let result = (|| -> Result<()> {
        let mut app = composition::build_app(start_dir, &library, config.default_cli.clone())?;
        loop {
            terminal.draw(|frame| split_view::render(frame, &mut app))?;
            match events.next()? {
                rusty_agentic_pack_manager::presentation::tui::event::AppEvent::Key(key) => {
                    app.dispatch(&key);
                }
                rusty_agentic_pack_manager::presentation::tui::event::AppEvent::Tick => {}
            }
            if app.quit {
                break;
            }
        }
        Ok(())
    })();

    ratatui::restore();
    result
}
