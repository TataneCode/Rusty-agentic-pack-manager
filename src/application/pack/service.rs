use std::path::{Path, PathBuf};

use crate::application::cli_profile::service::CliProfileService;
use crate::application::error::ApplicationError;
use crate::application::pack::dto::{
    InstallPlanDto, InstallResultDto, InstalledPackDto, PackSummaryDto, PlanEntryDto,
    PlanEntryStatus, UninstallResultDto,
};
use crate::application::pack::traits::{
    InstallDestination, InstallIndexRepository, PackRepository,
};
use crate::domain::cli_profile::value_objects::CliId;
use crate::domain::error::DomainError;
use crate::domain::pack::entity::Pack;
use crate::domain::pack::installed::InstalledPack;
use crate::domain::pack::plan::{plan_copies, PlannedCopy};

/// Application service for the packs panel: list, install (traced in the
/// target's install index), uninstall from the index, and list the
/// installations recorded for a target.
pub struct PackService {
    repository: Box<dyn PackRepository>,
    destination: Box<dyn InstallDestination>,
    index: Box<dyn InstallIndexRepository>,
    profiles: CliProfileService,
    /// Default target CLI from the user configuration (E12), if any.
    default_cli: Option<String>,
}

impl PackService {
    pub fn new(
        repository: Box<dyn PackRepository>,
        destination: Box<dyn InstallDestination>,
        index: Box<dyn InstallIndexRepository>,
        profiles: CliProfileService,
        default_cli: Option<String>,
    ) -> PackService {
        PackService {
            repository,
            destination,
            index,
            profiles,
            default_cli,
        }
    }

    /// All packs as UI rows — one row per (pack, target CLI), sorted by CLI
    /// then name for UI grouping: a multi-CLI pack is listed once under each
    /// CLI it declares, and each row carries exactly that one CLI (so the
    /// group header, the availability filter and the row's install target
    /// all use `clis.first()`).
    pub fn list(&self) -> Result<Vec<PackSummaryDto>, ApplicationError> {
        let packs = self.repository.list()?;
        let mut rows: Vec<PackSummaryDto> = Vec::new();
        for pack in &packs {
            let dto = PackSummaryDto::from_pack(pack);
            for cli in &dto.clis {
                let mut row = dto.clone();
                row.clis = vec![cli.clone()];
                rows.push(row);
            }
        }
        rows.sort_by(|a, b| a.clis.cmp(&b.clis).then_with(|| a.name.cmp(&b.name)));
        Ok(rows)
    }

    /// Summary of one pack as a UI DTO — never the domain entity (E17 #17).
    pub fn find_summary(&self, name: &str) -> Result<PackSummaryDto, ApplicationError> {
        Ok(PackSummaryDto::from_pack(&self.repository.find(name)?))
    }

    /// Installations recorded in the install index of `target_root`.
    pub fn installed_in(
        &self,
        target_root: &str,
    ) -> Result<Vec<InstalledPackDto>, ApplicationError> {
        Ok(self
            .index
            .load(target_root)?
            .iter()
            .map(InstalledPackDto::from_installed)
            .collect())
    }

    /// Default CLI a pack installs for: the configured `default_cli`
    /// (E12) when the pack declares it, else the pack's first declared
    /// CLI. Returns the CLI identifier (`CliId::as_str()`).
    pub fn default_cli(&self, pack_name: &str) -> Result<String, ApplicationError> {
        let pack = self.repository.find(pack_name)?;
        if let Some(configured) = &self.default_cli {
            let cli = CliId::parse(configured)?;
            if pack.supports(&cli) {
                return Ok(cli.as_str().to_string());
            }
        }
        // Pack::new guarantees a non-empty cli list; the error is defensive
        // against pub-field mutation (E17 #20: no hardcoded fallback).
        Ok(pack
            .clis
            .first()
            .ok_or(DomainError::EmptyCliList)?
            .as_str()
            .to_string())
    }

    /// Install `pack_name` for `cli` (a `CliId::as_str()` identifier)
    /// inside `target_root`. The domain install plan is computed first (no
    /// partial writes on validation errors); existing destinations abort the
    /// install unless `overwrite` is set. On success the installation is
    /// recorded in the target's install index — after the copies, never
    /// before. On failure, the destinations already copied are rolled back
    /// best-effort (E17 #18).
    pub fn install(
        &self,
        pack_name: &str,
        cli: &str,
        target_root: &str,
        overwrite: bool,
    ) -> Result<InstallResultDto, ApplicationError> {
        let (pack, cli, root, plan) = self.resolve_plan(pack_name, cli, target_root)?;

        for copy in &plan {
            if !overwrite && self.destination.exists(&copy.destination) {
                return Err(ApplicationError::DestinationExists(
                    copy.destination.to_string_lossy().into_owned(),
                ));
            }
        }
        let mut copied: Vec<PathBuf> = Vec::new();
        for copy in &plan {
            if let Err(cause) = self
                .destination
                .copy(pack_name, &copy.source, &copy.destination)
            {
                return Err(self.rollback_error(&copied, cause));
            }
            copied.push(copy.destination.clone());
        }

        let paths = plan
            .iter()
            .map(|copy| relative_to_root(&root, &copy.destination))
            .collect::<Result<Vec<PathBuf>, _>>()?;
        let entry =
            InstalledPack::new(pack.name.clone(), pack.version.clone(), cli.clone(), paths)?;
        if let Err(cause) = self.index.record(target_root, &entry) {
            return Err(self.rollback_error(&copied, cause));
        }

        Ok(InstallResultDto {
            pack_name: pack.name.as_str().to_string(),
            target_root: target_root.to_string(),
            copied_count: copied.len(),
        })
    }

    /// Best-effort rollback of the destinations already copied by a failed
    /// install (E17 #18): removes them in reverse order. The original cause
    /// is always preserved; when a removal also fails, the returned error
    /// says the cleanup was incomplete instead of hiding it.
    fn rollback_error(&self, copied: &[PathBuf], cause: ApplicationError) -> ApplicationError {
        let mut failures = Vec::new();
        for destination in copied.iter().rev() {
            if let Err(err) = self.destination.remove(destination) {
                failures.push(format!("{}: {err}", destination.display()));
            }
        }
        if failures.is_empty() {
            cause
        } else {
            ApplicationError::RollbackIncomplete {
                cause: cause.to_string(),
                cleanup: failures.join("; "),
            }
        }
    }

    /// Compute the install plan of `pack_name` for `cli` inside
    /// `target_root` without writing anything (E04 dry-run). Each planned
    /// copy is classified against the disk (`exists`) and the install index
    /// (tracked paths): `Ok` = free destination, `Collision` = existing
    /// destination recorded in the index, `Untracked` = existing destination
    /// owned by no index entry.
    pub fn plan_install(
        &self,
        pack_name: &str,
        cli: &str,
        target_root: &str,
    ) -> Result<InstallPlanDto, ApplicationError> {
        let (pack, cli, root, plan) = self.resolve_plan(pack_name, cli, target_root)?;

        let tracked: std::collections::HashSet<PathBuf> = self
            .index
            .load(target_root)?
            .iter()
            .flat_map(|entry| entry.paths.iter().cloned())
            .collect();

        let mut entries = Vec::with_capacity(plan.len());
        for copy in &plan {
            let relative = relative_to_root(&root, &copy.destination)?;
            let status = if !self.destination.exists(&copy.destination) {
                PlanEntryStatus::Ok
            } else if tracked.contains(&relative) {
                PlanEntryStatus::Collision
            } else {
                PlanEntryStatus::Untracked
            };
            entries.push(PlanEntryDto {
                source: copy.source.to_string_lossy().into_owned(),
                destination: relative.to_string_lossy().into_owned(),
                status,
            });
        }

        Ok(InstallPlanDto {
            pack_name: pack.name.as_str().to_string(),
            cli: cli.as_str().to_string(),
            target_root: target_root.to_string(),
            entries,
        })
    }

    /// Resolve `pack_name` for `cli` (CLI profiles applied, E02) and compute
    /// its strict domain install plan inside `target_root`. Shared by
    /// `plan_install` (E04 dry-run) and `install` so both see exactly the
    /// same entries.
    fn resolve_plan(
        &self,
        pack_name: &str,
        cli: &str,
        target_root: &str,
    ) -> Result<(Pack, CliId, PathBuf, Vec<PlannedCopy>), ApplicationError> {
        let cli = CliId::parse(cli)?;
        let pack = self.repository.find(pack_name)?;
        if !pack.supports(&cli) {
            return Err(ApplicationError::Domain(DomainError::UnknownCli(
                cli.as_str().to_string(),
            )));
        }

        let pack = self.profiles.resolve_pack(&pack, &cli)?;

        let root = Path::new(target_root).to_path_buf();
        let plan = plan_copies(&pack, &cli, &root)?;
        Ok((pack, cli, root, plan))
    }

    /// Uninstall a pack recorded in the index of `target_root`: remove every
    /// listed asset (files or directory trees), then drop the index entry.
    /// Assets already missing on disk are tolerated; the entry is only
    /// dropped when no removal failed.
    pub fn uninstall(
        &self,
        pack_name: &str,
        cli: &str,
        target_root: &str,
    ) -> Result<UninstallResultDto, ApplicationError> {
        let cli = CliId::parse(cli)?;
        let root = Path::new(target_root);
        let entries = self.index.load(target_root)?;
        let entry = entries
            .iter()
            .find(|e| e.matches(pack_name, &cli))
            .ok_or_else(|| ApplicationError::InstallNotFound(format!("{pack_name} ({cli})")))?;

        let mut removed = 0usize;
        for rel in &entry.paths {
            let destination = root.join(rel);
            if !self.destination.exists(&destination) {
                continue;
            }
            self.destination.remove(&destination)?;
            removed += 1;
        }
        self.index.remove(target_root, pack_name, cli.clone())?;

        Ok(UninstallResultDto {
            pack_name: pack_name.to_string(),
            cli: cli.as_str().to_string(),
            removed_count: removed,
        })
    }
}

/// Path of a planned destination relative to the target root (for the
/// install index). The plan guarantees the destination is inside the root.
fn relative_to_root(root: &Path, destination: &Path) -> Result<PathBuf, ApplicationError> {
    destination
        .strip_prefix(root)
        .map(Path::to_path_buf)
        .map_err(|_| {
            ApplicationError::Domain(crate::domain::error::DomainError::InstallPathOutsideTarget(
                destination.to_string_lossy().into_owned(),
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::cli_profile::traits::MockCliProfileRepository;
    use crate::application::pack::traits::{
        MockInstallDestination, MockInstallIndexRepository, MockPackRepository,
    };
    use crate::application::pack_view::traits::MockPackContentRepository;
    use crate::domain::cli_profile::profile::{CliProfile, DestinationTemplates};
    use crate::domain::error::DomainError;
    use crate::domain::pack::entity::{Pack, PackItem};
    use crate::domain::pack::value_objects::{PackItemKind, PackName, PackVersion, TargetCliMap};
    use std::path::PathBuf;

    /// A CliProfileService over mocks: `find` answers any CLI with a valid
    /// profile (templates unused — test packs carry explicit destinations)
    /// and `source_is_dir` is never called. Open cardinality because some
    /// tests never reach profile resolution.
    fn stub_profiles() -> CliProfileService {
        let mut profiles = MockCliProfileRepository::new();
        profiles.expect_find().times(0..).returning(|id| {
            Ok(CliProfile::new(
                id.clone(),
                id.as_str().to_string(),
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
            )?)
        });
        CliProfileService::new(
            Box::new(profiles),
            Box::new(MockPackContentRepository::new()),
        )
    }

    /// A two-item pack with explicit destinations, for rollback tests.
    fn two_item_pack() -> Pack {
        let cli = CliId::new("vibe").unwrap();
        let item = |source: &str, dest: &str| {
            PackItem::new(
                PackItemKind::Skill,
                PathBuf::from(source),
                TargetCliMap::from_pairs(&[(cli.clone(), dest)]),
            )
            .unwrap()
        };
        Pack::new(
            PackName::new("tdd").unwrap(),
            PackVersion::new("1.0.0").unwrap(),
            "desc".to_string(),
            vec![cli.clone()],
            vec![
                item("skills/a/SKILL.md", ".agents/skills/a/"),
                item("skills/b/SKILL.md", ".agents/skills/b/"),
            ],
        )
        .unwrap()
    }

    fn sample_pack(name: &str, cli: CliId) -> Pack {
        Pack::new(
            PackName::new(name).unwrap(),
            PackVersion::new("1.0.0").unwrap(),
            "desc".to_string(),
            vec![cli.clone()],
            vec![PackItem::new(
                PackItemKind::Skill,
                PathBuf::from("skills/tdd/SKILL.md"),
                TargetCliMap::from_pairs(&[(cli, ".agents/skills/tdd/")]),
            )
            .unwrap()],
        )
        .unwrap()
    }

    fn cli_of(pack: &Pack) -> String {
        pack.clis[0].as_str().to_string()
    }

    fn entry_for(pack_name: &str, cli: CliId) -> InstalledPack {
        InstalledPack::new(
            PackName::new(pack_name).unwrap(),
            PackVersion::new("1.0.0").unwrap(),
            cli,
            vec![PathBuf::from(".agents/skills/tdd")],
        )
        .unwrap()
    }

    fn service_with(
        pack: Pack,
    ) -> (
        MockPackRepository,
        MockInstallDestination,
        MockInstallIndexRepository,
    ) {
        let pack_for_repo = pack.clone();
        let mut repo = MockPackRepository::new();
        repo.expect_find()
            .returning(move |_| Ok(pack_for_repo.clone()));
        (
            repo,
            MockInstallDestination::new(),
            MockInstallIndexRepository::new(),
        )
    }

    fn sample_pack_multi(name: &str, clis: &[&str]) -> Pack {
        let clis: Vec<CliId> = clis.iter().map(|c| CliId::new(c).unwrap()).collect();
        Pack::new(
            PackName::new(name).unwrap(),
            PackVersion::new("1.0.0").unwrap(),
            "desc".to_string(),
            clis.clone(),
            vec![PackItem::new(
                PackItemKind::Skill,
                PathBuf::from("skills/x/SKILL.md"),
                TargetCliMap::from_pairs(&[(clis[0].clone(), ".agents/skills/x/")]),
            )
            .unwrap()],
        )
        .unwrap()
    }

    #[test]
    fn list_expands_one_row_per_target_cli_and_sorts_by_cli_then_name() {
        let mut repo = MockPackRepository::new();
        let zeta = sample_pack("zeta", CliId::new("vibe").unwrap());
        let alpha = sample_pack("alpha", CliId::new("gemini").unwrap());
        let multi = sample_pack_multi("multi", &["vibe", "gemini"]);
        repo.expect_list()
            .returning(move || Ok(vec![zeta.clone(), alpha.clone(), multi.clone()]));
        let service = PackService::new(
            Box::new(repo),
            Box::new(MockInstallDestination::new()),
            Box::new(MockInstallIndexRepository::new()),
            stub_profiles(),
            None,
        );
        let dtos = service.list().unwrap();
        // Every row carries exactly one CLI; rows sort by CLI then name
        // (CLI ids sort lexicographically, data-driven E02: gemini < vibe).
        assert!(dtos.iter().all(|d| d.clis.len() == 1));
        let keys: Vec<(&str, &str)> = dtos
            .iter()
            .map(|d| (d.clis[0].as_str(), d.name.as_str()))
            .collect();
        assert_eq!(
            keys,
            vec![
                ("gemini", "alpha"),
                ("gemini", "multi"),
                ("vibe", "multi"),
                ("vibe", "zeta"),
            ]
        );
    }

    #[test]
    fn default_cli_is_the_first_declared_cli() {
        let pack = sample_pack("tdd", CliId::new("gemini").unwrap());
        let (repo, dest, index) = service_with(pack);
        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        assert_eq!(service.default_cli("tdd").unwrap(), "gemini");
    }

    #[test]
    fn default_cli_prefers_the_configured_cli_when_the_pack_supports_it() {
        let pack = sample_pack("tdd", CliId::new("gemini").unwrap());
        let (repo, dest, index) = service_with(pack);
        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            Some("gemini".to_string()),
        );
        assert_eq!(service.default_cli("tdd").unwrap(), "gemini");
    }

    #[test]
    fn default_cli_falls_back_to_the_first_declared_cli_when_the_pack_does_not_support_the_configured_one(
    ) {
        // The pack declares only vibe; the config says gemini (unsupported).
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let (repo, dest, index) = service_with(pack);
        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            Some("gemini".to_string()),
        );
        assert_eq!(service.default_cli("tdd").unwrap(), "vibe");
    }

    #[test]
    fn default_cli_rejects_a_malformed_configured_cli() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let (repo, dest, index) = service_with(pack);
        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            Some("Not An Id".to_string()),
        );
        assert!(service.default_cli("tdd").is_err());
    }

    #[test]
    fn install_copies_plan_records_index_and_reports_count() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let cli = cli_of(&pack);
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().returning(|_| false);
        dest.expect_copy().times(1).returning(|_p, _s, _d| Ok(()));
        index
            .expect_record()
            .times(1)
            .withf(|root, entry| {
                root == "/repo"
                    && entry.name.as_str() == "tdd"
                    && entry.cli.as_str() == "vibe"
                    && entry.paths == vec![PathBuf::from(".agents/skills/tdd")]
            })
            .returning(|_, _| Ok(()));

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let result = service.install("tdd", &cli, "/repo", false).unwrap();
        assert_eq!(result.copied_count, 1);
        assert_eq!(result.pack_name, "tdd");
    }

    #[test]
    fn install_does_not_record_index_when_copy_fails() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let cli = cli_of(&pack);
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().returning(|_| false);
        dest.expect_copy()
            .returning(|_p, _s, _d| Err(ApplicationError::DestinationExists("boom".into())));
        // The first copy fails: nothing was copied, so no rollback removal.
        dest.expect_remove().never();
        index.expect_record().never();

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        assert!(service.install("tdd", &cli, "/repo", false).is_err());
    }

    #[test]
    fn install_aborts_when_destination_exists_without_overwrite() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let cli = cli_of(&pack);
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().returning(|_| true);
        dest.expect_copy().never();
        index.expect_record().never();

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let err = service.install("tdd", &cli, "/repo", false).unwrap_err();
        assert!(matches!(err, ApplicationError::DestinationExists(_)));
    }

    #[test]
    fn install_with_overwrite_proceeds_on_existing_destination() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let cli = cli_of(&pack);
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().returning(|_| true);
        dest.expect_copy().times(1).returning(|_p, _s, _d| Ok(()));
        index.expect_record().times(1).returning(|_, _| Ok(()));

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        assert!(service.install("tdd", &cli, "/repo", true).is_ok());
    }

    #[test]
    fn install_rejects_unsupported_cli() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let (repo, dest, index) = service_with(pack);

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let err = service
            .install("tdd", "gemini", "/repo", false)
            .unwrap_err();
        assert!(matches!(
            err,
            ApplicationError::Domain(DomainError::UnknownCli(_))
        ));
    }

    #[test]
    fn plan_install_marks_free_destinations_ok_without_any_write() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().returning(|_| false);
        dest.expect_copy().never();
        index.expect_load().returning(|_| Ok(vec![]));
        index.expect_record().never();

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let plan = service.plan_install("tdd", "vibe", "/repo").unwrap();
        assert_eq!(plan.pack_name, "tdd");
        assert_eq!(plan.cli, "vibe");
        assert_eq!(plan.target_root, "/repo");
        assert_eq!(plan.entries.len(), 1);
        assert_eq!(plan.entries[0].source, "skills/tdd/SKILL.md");
        assert_eq!(plan.entries[0].destination, ".agents/skills/tdd");
        assert_eq!(plan.entries[0].status, PlanEntryStatus::Ok);
    }

    #[test]
    fn plan_install_marks_indexed_existing_destination_as_collision() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().returning(|_| true);
        index
            .expect_load()
            .returning(|_| Ok(vec![entry_for("tdd", CliId::new("vibe").unwrap())]));

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let plan = service.plan_install("tdd", "vibe", "/repo").unwrap();
        assert_eq!(plan.entries[0].status, PlanEntryStatus::Collision);
    }

    #[test]
    fn plan_install_marks_untracked_existing_destination_as_hors_index() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().returning(|_| true);
        // The index records another pack's path only: this destination is
        // on disk but tracked by no index entry.
        let other = InstalledPack::new(
            PackName::new("other").unwrap(),
            PackVersion::new("1.0.0").unwrap(),
            CliId::new("vibe").unwrap(),
            vec![PathBuf::from(".agents/skills/other")],
        )
        .unwrap();
        index
            .expect_load()
            .returning(move |_| Ok(vec![other.clone()]));

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let plan = service.plan_install("tdd", "vibe", "/repo").unwrap();
        assert_eq!(plan.entries[0].status, PlanEntryStatus::Untracked);
        assert_eq!(plan.entries[0].status.as_str(), "hors index");
    }

    #[test]
    fn plan_install_rejects_unsupported_cli() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let (repo, dest, index) = service_with(pack);

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let err = service.plan_install("tdd", "gemini", "/repo").unwrap_err();
        assert!(matches!(
            err,
            ApplicationError::Domain(DomainError::UnknownCli(_))
        ));
    }

    #[test]
    fn installed_in_maps_index_entries_to_dtos() {
        let mut index = MockInstallIndexRepository::new();
        index
            .expect_load()
            .with(mockall::predicate::eq("/repo"))
            .returning(|_| Ok(vec![entry_for("tdd", CliId::new("vibe").unwrap())]));

        let service = PackService::new(
            Box::new(MockPackRepository::new()),
            Box::new(MockInstallDestination::new()),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let dtos = service.installed_in("/repo").unwrap();
        assert_eq!(dtos.len(), 1);
        assert_eq!(dtos[0].name, "tdd");
        assert_eq!(dtos[0].cli, "vibe");
        assert_eq!(dtos[0].paths, vec![PathBuf::from(".agents/skills/tdd")]);
    }

    #[test]
    fn uninstall_removes_assets_then_index_entry() {
        let mut index = MockInstallIndexRepository::new();
        let entry = entry_for("tdd", CliId::new("vibe").unwrap());
        let entry_for_load = entry.clone();
        index
            .expect_load()
            .returning(move |_| Ok(vec![entry_for_load.clone()]));
        index
            .expect_remove()
            .times(1)
            .with(
                mockall::predicate::eq("/repo"),
                mockall::predicate::eq("tdd"),
                mockall::predicate::eq(CliId::new("vibe").unwrap()),
            )
            .returning(|_, _, _| Ok(()));

        let mut dest = MockInstallDestination::new();
        dest.expect_exists().returning(|_| true);
        dest.expect_remove()
            .times(1)
            .with(mockall::predicate::eq(Path::new(
                "/repo/.agents/skills/tdd",
            )))
            .returning(|_| Ok(()));

        let service = PackService::new(
            Box::new(MockPackRepository::new()),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let result = service.uninstall("tdd", "vibe", "/repo").unwrap();
        assert_eq!(result.removed_count, 1);
        assert_eq!(result.pack_name, "tdd");
        assert_eq!(result.cli, "vibe");
    }

    #[test]
    fn uninstall_tolerates_assets_already_missing() {
        let mut index = MockInstallIndexRepository::new();
        let entry_for_load = entry_for("tdd", CliId::new("vibe").unwrap());
        index
            .expect_load()
            .returning(move |_| Ok(vec![entry_for_load.clone()]));
        index.expect_remove().times(1).returning(|_, _, _| Ok(()));

        let mut dest = MockInstallDestination::new();
        dest.expect_exists().returning(|_| false);
        dest.expect_remove().never();

        let service = PackService::new(
            Box::new(MockPackRepository::new()),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let result = service.uninstall("tdd", "vibe", "/repo").unwrap();
        assert_eq!(result.removed_count, 0);
    }

    #[test]
    fn uninstall_keeps_index_entry_when_a_removal_fails() {
        let mut index = MockInstallIndexRepository::new();
        let entry_for_load = entry_for("tdd", CliId::new("vibe").unwrap());
        index
            .expect_load()
            .returning(move |_| Ok(vec![entry_for_load.clone()]));
        index.expect_remove().never();

        let mut dest = MockInstallDestination::new();
        dest.expect_exists().returning(|_| true);
        dest.expect_remove()
            .returning(|_| Err(ApplicationError::DestinationExists("locked".into())));

        let service = PackService::new(
            Box::new(MockPackRepository::new()),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        assert!(service.uninstall("tdd", "vibe", "/repo").is_err());
    }

    #[test]
    fn uninstall_rejects_unknown_entry() {
        let mut index = MockInstallIndexRepository::new();
        index.expect_load().returning(|_| Ok(vec![]));

        let service = PackService::new(
            Box::new(MockPackRepository::new()),
            Box::new(MockInstallDestination::new()),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let err = service.uninstall("ghost", "vibe", "/repo").unwrap_err();
        assert!(matches!(err, ApplicationError::InstallNotFound(_)));
    }

    #[test]
    fn find_summary_returns_a_dto() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let (repo, dest, index) = service_with(pack);
        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let dto = service.find_summary("tdd").unwrap();
        assert_eq!(dto.name, "tdd");
        assert_eq!(dto.clis, vec!["vibe".to_string()]);
        assert_eq!(dto.item_count, 1);
    }

    #[test]
    fn install_rolls_back_copies_when_a_later_copy_fails() {
        let pack = two_item_pack();
        let cli = cli_of(&pack);
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().times(2).returning(|_| false);
        dest.expect_copy().times(1).returning(|_p, _s, _d| Ok(()));
        dest.expect_copy()
            .times(1)
            .returning(|_p, _s, _d| Err(ApplicationError::DestinationExists("boom".into())));
        // Rollback removes the first copy, in reverse order.
        dest.expect_remove()
            .times(1)
            .with(mockall::predicate::eq(Path::new("/repo/.agents/skills/a")))
            .returning(|_| Ok(()));
        index.expect_record().never();

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let err = service.install("tdd", &cli, "/repo", false).unwrap_err();
        // The original cause is preserved when the cleanup succeeds.
        assert!(matches!(err, ApplicationError::DestinationExists(_)));
    }

    #[test]
    fn install_rolls_back_all_copies_when_index_record_fails() {
        let pack = sample_pack("tdd", CliId::new("vibe").unwrap());
        let cli = cli_of(&pack);
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().times(1).returning(|_| false);
        dest.expect_copy().times(1).returning(|_p, _s, _d| Ok(()));
        index
            .expect_record()
            .times(1)
            .returning(|_, _| Err(ApplicationError::DestinationExists("index".into())));
        dest.expect_remove()
            .times(1)
            .with(mockall::predicate::eq(Path::new(
                "/repo/.agents/skills/tdd",
            )))
            .returning(|_| Ok(()));

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let err = service.install("tdd", &cli, "/repo", false).unwrap_err();
        assert!(matches!(err, ApplicationError::DestinationExists(_)));
    }

    #[test]
    fn install_reports_incomplete_rollback_when_cleanup_fails() {
        let pack = two_item_pack();
        let cli = cli_of(&pack);
        let (repo, mut dest, mut index) = service_with(pack);

        dest.expect_exists().times(2).returning(|_| false);
        dest.expect_copy().times(1).returning(|_p, _s, _d| Ok(()));
        dest.expect_copy()
            .times(1)
            .returning(|_p, _s, _d| Err(ApplicationError::DestinationExists("boom".into())));
        dest.expect_remove()
            .times(1)
            .returning(|_| Err(ApplicationError::DestinationExists("locked".into())));
        index.expect_record().never();

        let service = PackService::new(
            Box::new(repo),
            Box::new(dest),
            Box::new(index),
            stub_profiles(),
            None,
        );
        let err = service.install("tdd", &cli, "/repo", false).unwrap_err();
        match err {
            ApplicationError::RollbackIncomplete { cause, cleanup } => {
                assert!(cause.contains("boom"));
                assert!(cleanup.contains("locked"));
            }
            other => panic!("expected RollbackIncomplete, got {other}"),
        }
    }
}
