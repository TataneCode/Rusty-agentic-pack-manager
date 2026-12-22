//! Integration: cross-CLI compatibility of the shipped CLI profiles.
//!
//! The `cross` pack declares every shipped CLI and one item of each kind
//! (file skill, directory skill, agent, rule, command) with NO explicit
//! destinations: every path is resolved from the real shipped `clis/*.toml`.
//! The EXPECTED table is the cross-CLI contract — changing a shipped
//! profile template breaks this suite until the table is deliberately
//! updated, and adding or dropping a profile fails the coverage guard.

use std::fs;
use std::path::{Path, PathBuf};

use rusty_agentic_pack_manager::application::cli_profile::service::CliProfileService;
use rusty_agentic_pack_manager::application::cli_profile::traits::CliProfileRepository;
use rusty_agentic_pack_manager::application::pack::service::PackService;
use rusty_agentic_pack_manager::application::pack::traits::PackRepository;
use rusty_agentic_pack_manager::domain::cli_profile::value_objects::CliId;
use rusty_agentic_pack_manager::infrastructure::cli_profile::loader::FsCliProfileRepository;
use rusty_agentic_pack_manager::infrastructure::filesystem::explorer::FsInstallDestination;
use rusty_agentic_pack_manager::infrastructure::pack::content::FsPackContentRepository;
use rusty_agentic_pack_manager::infrastructure::pack::index::FsInstallIndexRepository;
use rusty_agentic_pack_manager::infrastructure::pack::loader::FsPackRepository;
use tempfile::TempDir;

/// Pack item sources, in manifest order. The directory skill exercises the
/// `skill_dir` templates; agent/rule/command are file sources because no
/// shipped profile declares `agent_dir`/`rule_dir`/`command_dir`.
const ITEM_SOURCES: &[&str] = &[
    "skills/cross/SKILL.md",
    "skills/cross-dir",
    "agents/cross-agent.md",
    "rules/cross-rule.md",
    "commands/cross-command.md",
];

/// The cross-CLI contract: expected rendered destination of each item
/// (same order as ITEM_SOURCES) for each shipped CLI profile, in the
/// registry's sorted id order. Directory destinations keep the trailing
/// slash rendered by the `skill_dir` templates.
const EXPECTED: &[(&str, [&str; 5])] = &[
    (
        "claude",
        [
            ".claude/skills/cross/SKILL.md",
            ".claude/skills/cross-dir/",
            ".claude/agents/cross-agent.md",
            ".claude/rules/cross-rule.md",
            ".claude/commands/cross-command.md",
        ],
    ),
    (
        "codex",
        [
            ".codex/skills/cross/SKILL.md",
            ".codex/skills/cross-dir/",
            ".codex/agents/cross-agent.toml",
            ".codex/rules/cross-rule.md",
            ".codex/commands/cross-command.md",
        ],
    ),
    (
        "copilot",
        [
            ".github/skills/cross/SKILL.md",
            ".github/skills/cross-dir/",
            ".github/agents/cross-agent.agent.md",
            ".github/instructions/cross-rule.instructions.md",
            ".github/prompts/cross-command.prompt.md",
        ],
    ),
    (
        "cursor",
        [
            ".cursor/skills/cross/SKILL.md",
            ".cursor/skills/cross-dir/",
            ".cursor/agents/cross-agent.md",
            ".cursor/rules/cross-rule.mdc",
            ".cursor/commands/cross-command.md",
        ],
    ),
    (
        "gemini",
        [
            ".gemini/skills/cross/SKILL.md",
            ".gemini/skills/cross-dir/",
            ".gemini/agents/cross-agent.toml",
            ".gemini/rules/cross-rule.md",
            ".gemini/commands/cross-command.toml",
        ],
    ),
    (
        "opencode",
        [
            ".opencode/skills/cross/SKILL.md",
            ".opencode/skills/cross-dir/",
            ".opencode/agent/cross-agent.md",
            ".opencode/rules/cross-rule.md",
            ".opencode/command/cross-command.md",
        ],
    ),
    (
        "vibe",
        [
            ".agents/skills/cross/SKILL.md",
            ".agents/skills/cross-dir/",
            ".vibe/agents/cross-agent.toml",
            ".vibe/rules/cross-rule.md",
            ".vibe/commands/cross-command.toml",
        ],
    ),
];

fn shipped_clis_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("clis")
}

/// Write the `cross` pack (all item kinds, all shipped CLIs, no explicit
/// destinations) into `packs_root`.
fn write_cross_pack(packs_root: &Path) {
    let dir = packs_root.join("cross");
    fs::create_dir_all(dir.join("skills/cross")).unwrap();
    fs::create_dir_all(dir.join("skills/cross-dir")).unwrap();
    fs::create_dir_all(dir.join("agents")).unwrap();
    fs::create_dir_all(dir.join("rules")).unwrap();
    fs::create_dir_all(dir.join("commands")).unwrap();
    fs::write(dir.join("skills/cross/SKILL.md"), "# Cross skill\n").unwrap();
    fs::write(dir.join("skills/cross-dir/SKILL.md"), "# Cross dir skill\n").unwrap();
    fs::write(dir.join("skills/cross-dir/reference.md"), "ref\n").unwrap();
    fs::write(dir.join("agents/cross-agent.md"), "# Cross agent\n").unwrap();
    fs::write(dir.join("rules/cross-rule.md"), "# Cross rule\n").unwrap();
    fs::write(dir.join("commands/cross-command.md"), "# Cross command\n").unwrap();
    fs::write(
        dir.join("pack.toml"),
        r#"
name = "cross"
version = "1.0.0"
description = "Cross-CLI compatibility pack: every item kind, profile-driven destinations"
cli = ["claude", "codex", "copilot", "cursor", "gemini", "opencode", "vibe"]

[[items]]
kind = "skill"
source = "skills/cross/SKILL.md"

[[items]]
kind = "skill"
source = "skills/cross-dir"

[[items]]
kind = "agent"
source = "agents/cross-agent.md"

[[items]]
kind = "rule"
source = "rules/cross-rule.md"

[[items]]
kind = "command"
source = "commands/cross-command.md"
"#,
    )
    .unwrap();
}

/// Real adapters on the shipped `clis/` profiles and the temp pack library,
/// wired exactly like main.rs.
fn wired(packs_root: &Path) -> PackService {
    let profiles = FsCliProfileRepository::new(vec![shipped_clis_root()]);
    let registry = profiles.registry().unwrap();
    let repository =
        FsPackRepository::with_profiles(vec![packs_root.to_path_buf()], registry).unwrap();
    let content = FsPackContentRepository::new(vec![packs_root.to_path_buf()]).unwrap();
    PackService::new(
        Box::new(repository),
        Box::new(FsInstallDestination::new(vec![packs_root.to_path_buf()])),
        Box::new(FsInstallIndexRepository),
    )
    .with_profiles(CliProfileService::new(
        Box::new(profiles),
        Box::new(content),
    ))
}

#[test]
fn shipped_profiles_render_the_expected_destination_of_every_item() {
    let tmp = TempDir::new().unwrap();
    let packs_root = tmp.path().join("packs");
    write_cross_pack(&packs_root);

    let profiles = FsCliProfileRepository::new(vec![shipped_clis_root()]);
    let registry = profiles.registry().unwrap();

    // Coverage guard: the contract table covers exactly the shipped
    // profiles — a new or dropped profile must update EXPECTED deliberately.
    let shipped: Vec<&str> = registry.ids().map(|id| id.as_str()).collect();
    let table: Vec<&str> = EXPECTED.iter().map(|(cli, _)| *cli).collect();
    assert_eq!(shipped, table, "EXPECTED must cover every shipped profile");

    let repository = FsPackRepository::with_profiles(vec![packs_root.clone()], registry).unwrap();
    let content = FsPackContentRepository::new(vec![packs_root.clone()]).unwrap();
    let resolver = CliProfileService::new(Box::new(profiles), Box::new(content));

    let pack = repository.find("cross").unwrap();
    assert_eq!(pack.items.len(), ITEM_SOURCES.len());

    for (cli, expected) in EXPECTED {
        let cli_id = CliId::new(cli).unwrap();
        let resolved = resolver
            .resolve_pack(&pack, &cli_id)
            .unwrap_or_else(|err| panic!("resolve cross for {cli}: {err}"));
        for (i, item) in resolved.items.iter().enumerate() {
            assert_eq!(
                item.source,
                PathBuf::from(ITEM_SOURCES[i]),
                "unexpected item order for {cli}"
            );
            assert_eq!(
                item.destination_for(&cli_id).unwrap(),
                expected[i],
                "destination of {} for {cli}",
                ITEM_SOURCES[i]
            );
        }
    }
}

#[test]
fn cross_pack_installs_and_uninstalls_for_every_shipped_cli() {
    let tmp = TempDir::new().unwrap();
    let packs_root = tmp.path().join("packs");
    write_cross_pack(&packs_root);
    let service = wired(&packs_root);

    for (cli, expected) in EXPECTED {
        let target = tmp.path().join(format!("repo-{cli}"));
        fs::create_dir_all(&target).unwrap();
        let root = target.to_str().unwrap();

        let result = service
            .install("cross", cli, root, false)
            .unwrap_or_else(|err| panic!("install cross for {cli}: {err}"));
        assert_eq!(result.copied_count, ITEM_SOURCES.len(), "install {cli}");

        // Every expected destination exists on disk (dir sources as trees).
        for (i, dest) in expected.iter().enumerate() {
            let path = target.join(dest.trim_end_matches('/'));
            if ITEM_SOURCES[i] == "skills/cross-dir" {
                assert!(path.is_dir(), "{cli}: {dest} must be a directory");
                assert!(path.join("SKILL.md").is_file(), "{cli}: {dest} tree");
                assert!(path.join("reference.md").is_file(), "{cli}: {dest} tree");
            } else {
                assert!(path.is_file(), "{cli}: {dest} must be a file");
            }
        }

        // The index records exactly the expected relative paths.
        let installed = service.installed_in(root).unwrap();
        assert_eq!(installed.len(), 1, "{cli}: one index entry");
        assert_eq!(installed[0].cli, *cli);
        let mut recorded = installed[0].paths.clone();
        recorded.sort();
        let mut wanted: Vec<PathBuf> = expected
            .iter()
            .map(|dest| PathBuf::from(dest.trim_end_matches('/')))
            .collect();
        wanted.sort();
        assert_eq!(recorded, wanted, "{cli}: index paths");

        // Uninstall removes every asset and drops the index entry.
        let removed = service
            .uninstall("cross", cli, root)
            .unwrap_or_else(|err| panic!("uninstall cross for {cli}: {err}"));
        assert_eq!(removed.removed_count, ITEM_SOURCES.len(), "uninstall {cli}");
        for dest in expected.iter() {
            assert!(
                !target.join(dest.trim_end_matches('/')).exists(),
                "{cli}: {dest} must be removed"
            );
        }
        assert!(service.installed_in(root).unwrap().is_empty());
    }
}
