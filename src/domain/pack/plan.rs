use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::domain::cli_profile::value_objects::CliId;
use crate::domain::error::DomainError;
use crate::domain::pack::entity::{Pack, PackItem};
use crate::domain::pack::installed::INDEX_FILENAME;

/// A single planned copy: source file inside the pack, destination inside the target repo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedCopy {
    pub source: PathBuf,
    pub destination: PathBuf,
}

/// Compute the installation plan of a pack for one target CLI inside `target_root`.
///
/// Domain rule: each item destination is resolved against the target root and
/// must stay inside it; a destination already claimed by another item is a
/// collision and must be rejected before any filesystem write.
pub fn plan_copies(
    pack: &Pack,
    cli: &CliId,
    target_root: &Path,
) -> Result<Vec<PlannedCopy>, DomainError> {
    let mut planned = Vec::new();
    let mut claimed: HashSet<PathBuf> = HashSet::new();

    for item in &pack.items {
        let destination = resolve_destination(item, cli, target_root)?;
        if !claimed.insert(destination.clone()) {
            return Err(DomainError::InstallCollision(
                destination.to_string_lossy().into_owned(),
            ));
        }
        planned.push(PlannedCopy {
            source: item.source.clone(),
            destination,
        });
    }

    Ok(planned)
}

fn resolve_destination(
    item: &PackItem,
    cli: &CliId,
    target_root: &Path,
) -> Result<PathBuf, DomainError> {
    if item.source.as_os_str().is_empty() {
        return Err(DomainError::EmptyItemSource);
    }

    let destination = item
        .destination_for(cli)
        .ok_or(DomainError::EmptyItemDestination)?;

    let resolved = normalize_in_target(&destination, target_root)?;
    // The install index at the target root is managed by the application,
    // never by a pack item.
    if resolved.file_name().is_some_and(|f| f == INDEX_FILENAME)
        && resolved.parent().is_some_and(|p| p == target_root)
    {
        return Err(DomainError::ReservedDestination(destination.to_string()));
    }
    Ok(resolved)
}

/// Join `target_root` with a relative destination, rejecting absolute or
/// upward-escaping paths (`..`).
///
/// Creation-time validation lives in [`validate_item_destination`]; both
/// share the relative-path rule but differ on empty and root-only
/// destinations (see the characterization test).
fn normalize_in_target(destination: &str, target_root: &Path) -> Result<PathBuf, DomainError> {
    let rel = Path::new(destination);
    if rel.is_absolute() {
        return Err(DomainError::ItemDestinationOutsideTarget(
            destination.to_string(),
        ));
    }
    let mut resolved = target_root.to_path_buf();
    for component in rel.components() {
        match component {
            std::path::Component::Normal(part) => {
                resolved.push(part);
            }
            std::path::Component::CurDir => {}
            _ => {
                return Err(DomainError::ItemDestinationOutsideTarget(
                    destination.to_string(),
                ));
            }
        }
    }
    Ok(resolved)
}

/// Validate a raw item destination at pack-creation time, without a target
/// root: it must be non-empty, relative (no absolute path, no `..`) and
/// name something inside the target (`.`/`./` alone is rejected). This is
/// the same rule [`normalize_in_target`] enforces at install time, applied
/// early so a created pack can always be installed; the characterization
/// test pins the shared rule and the difference on empty/root-only
/// destinations.
pub fn validate_item_destination(destination: &str) -> Result<(), DomainError> {
    if destination.trim().is_empty() {
        return Err(DomainError::EmptyItemDestination);
    }
    let rel = Path::new(destination);
    if rel.is_absolute() {
        return Err(DomainError::ItemDestinationOutsideTarget(
            destination.to_string(),
        ));
    }
    let mut has_normal = false;
    for component in rel.components() {
        match component {
            std::path::Component::Normal(_) => has_normal = true,
            std::path::Component::CurDir => {}
            _ => {
                return Err(DomainError::ItemDestinationOutsideTarget(
                    destination.to_string(),
                ));
            }
        }
    }
    if !has_normal {
        return Err(DomainError::EmptyItemDestination);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::pack::value_objects::{PackItemKind, PackName, PackVersion, TargetCliMap};

    fn sample_pack() -> Pack {
        Pack::new(
            PackName::new("tdd").unwrap(),
            PackVersion::new("1.0.0").unwrap(),
            "TDD pack".to_string(),
            vec![CliId::new("vibe").unwrap()],
            vec![PackItem::new(
                PackItemKind::Skill,
                PathBuf::from("skills/tdd/SKILL.md"),
                TargetCliMap::from_pairs(&[(CliId::new("vibe").unwrap(), ".agents/skills/tdd/")]),
            )
            .unwrap()],
        )
        .unwrap()
    }

    #[test]
    fn plan_copies_resolves_destination_in_target() {
        let pack = sample_pack();
        let plan =
            plan_copies(&pack, &CliId::new("vibe").unwrap(), Path::new("/repo")).expect("plan");
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].source, PathBuf::from("skills/tdd/SKILL.md"));
        assert_eq!(
            plan[0].destination,
            PathBuf::from("/repo/.agents/skills/tdd")
        );
    }

    #[test]
    fn plan_copies_rejects_absolute_destination() {
        let mut pack = sample_pack();
        pack.items[0] = PackItem::new(
            PackItemKind::Skill,
            PathBuf::from("skills/tdd/SKILL.md"),
            TargetCliMap::from_pairs(&[(CliId::new("vibe").unwrap(), "/etc/passwd")]),
        )
        .unwrap();
        let err = plan_copies(&pack, &CliId::new("vibe").unwrap(), Path::new("/repo"))
            .expect_err("must reject absolute destination");
        assert!(matches!(err, DomainError::ItemDestinationOutsideTarget(_)));
    }

    #[test]
    fn plan_copies_rejects_escaping_destination() {
        let mut pack = sample_pack();
        pack.items[0] = PackItem::new(
            PackItemKind::Skill,
            PathBuf::from("skills/tdd/SKILL.md"),
            TargetCliMap::from_pairs(&[(CliId::new("vibe").unwrap(), "../outside/")]),
        )
        .unwrap();
        let err = plan_copies(&pack, &CliId::new("vibe").unwrap(), Path::new("/repo"))
            .expect_err("must reject escaping destination");
        assert!(matches!(err, DomainError::ItemDestinationOutsideTarget(_)));
    }

    #[test]
    fn plan_copies_rejects_collision() {
        let item = || {
            PackItem::new(
                PackItemKind::Skill,
                PathBuf::from("skills/tdd/SKILL.md"),
                TargetCliMap::from_pairs(&[(
                    CliId::new("vibe").unwrap(),
                    ".agents/skills/tdd/SKILL.md",
                )]),
            )
            .unwrap()
        };
        let mut pack = sample_pack();
        pack.items.push(item());
        pack.items.push(item());
        let err = plan_copies(&pack, &CliId::new("vibe").unwrap(), Path::new("/repo"))
            .expect_err("must reject collision");
        assert!(matches!(err, DomainError::InstallCollision(_)));
    }

    #[test]
    fn plan_copies_empty_destination_for_cli_is_rejected() {
        let pack = sample_pack();
        let err = plan_copies(&pack, &CliId::new("gemini").unwrap(), Path::new("/repo"))
            .expect_err("must reject missing destination");
        assert!(matches!(err, DomainError::EmptyItemDestination));
    }

    #[test]
    fn normalize_accepts_dot_components() {
        let resolved = normalize_in_target("./a/./b", Path::new("/repo")).unwrap();
        assert_eq!(resolved, PathBuf::from("/repo/a/b"));
    }

    #[test]
    fn validate_item_destination_accepts_relative_paths() {
        assert!(validate_item_destination(".agents/skills/tdd/").is_ok());
        assert!(validate_item_destination("./a/./b").is_ok());
        assert!(validate_item_destination("review.toml").is_ok());
    }

    #[test]
    fn validate_item_destination_rejects_absolute_and_escaping_paths() {
        let err = validate_item_destination("/etc/passwd").unwrap_err();
        assert!(matches!(err, DomainError::ItemDestinationOutsideTarget(_)));
        let err = validate_item_destination("../../outside").unwrap_err();
        assert!(matches!(err, DomainError::ItemDestinationOutsideTarget(_)));
        let err = validate_item_destination("a/../../b").unwrap_err();
        assert!(matches!(err, DomainError::ItemDestinationOutsideTarget(_)));
    }

    #[test]
    fn validate_item_destination_rejects_empty_and_root_only() {
        assert!(matches!(
            validate_item_destination("   ").unwrap_err(),
            DomainError::EmptyItemDestination
        ));
        assert!(matches!(
            validate_item_destination(".").unwrap_err(),
            DomainError::EmptyItemDestination
        ));
        assert!(matches!(
            validate_item_destination("./").unwrap_err(),
            DomainError::EmptyItemDestination
        ));
    }

    #[test]
    fn plan_copies_rejects_index_file_destination() {
        let mut pack = sample_pack();
        pack.items[0] = PackItem::new(
            PackItemKind::Skill,
            PathBuf::from("skills/tdd/SKILL.md"),
            TargetCliMap::from_pairs(&[(CliId::new("vibe").unwrap(), "packs_index.toml")]),
        )
        .unwrap();
        let err = plan_copies(&pack, &CliId::new("vibe").unwrap(), Path::new("/repo"))
            .expect_err("must reject the index file destination");
        assert!(matches!(err, DomainError::ReservedDestination(_)));
    }

    #[test]
    fn plan_copies_allows_index_file_name_below_root() {
        let mut pack = sample_pack();
        pack.items[0] = PackItem::new(
            PackItemKind::Skill,
            PathBuf::from("skills/tdd/SKILL.md"),
            TargetCliMap::from_pairs(&[(CliId::new("vibe").unwrap(), ".agents/packs_index.toml")]),
        )
        .unwrap();
        let plan = plan_copies(&pack, &CliId::new("vibe").unwrap(), Path::new("/repo"))
            .expect("only the root index file is reserved");
        assert_eq!(plan.len(), 1);
    }

    #[test]
    fn characterization_validation_contexts_share_the_path_rule_but_differ_on_root_only() {
        // E16 plan D1: pin both behaviors on a shared matrix before any
        // merge decision (D3).
        for dest in ["/abs", "../x", "a/../../b"] {
            assert!(matches!(
                validate_item_destination(dest),
                Err(DomainError::ItemDestinationOutsideTarget(_))
            ));
            assert!(matches!(
                normalize_in_target(dest, Path::new("/repo")),
                Err(DomainError::ItemDestinationOutsideTarget(_))
            ));
        }
        for dest in ["a/./b", "a/b", "review.toml"] {
            assert!(validate_item_destination(dest).is_ok());
            assert!(normalize_in_target(dest, Path::new("/repo")).is_ok());
        }
        // Difference (D3 outcome): creation-time validation rejects empty,
        // blank and root-only destinations; install-time normalization
        // accepts them (TargetCliMap::from_pairs does not validate
        // destinations, so the install path can see them). Both functions
        // are kept, cross-referenced in their doc comments.
        for dest in ["", "   ", ".", "./"] {
            assert!(matches!(
                validate_item_destination(dest),
                Err(DomainError::EmptyItemDestination)
            ));
            assert!(normalize_in_target(dest, Path::new("/repo")).is_ok());
        }
    }
}
