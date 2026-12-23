//! Architecture test (E01, hardened in E15): the strictly-inward dependency
//! flow is enforced on the real sources — the build fails if a layer boundary
//! is crossed again.
//!
//! Rules:
//! 1. No file under `src/presentation/` (co-located `#[cfg(test)]` modules
//!    included) references `crate::domain` or `crate::infrastructure`, whether
//!    in a `use` statement or a fully-qualified path.
//! 2. No file under `src/presentation/` performs direct I/O or environment
//!    access (filesystem entry points, `std::env`, `Path::is_dir()`…), test
//!    modules included: presentation code goes through application ports.
//! 3. No file under `src/application/` references `crate::infrastructure`,
//!    in a `use` statement or a fully-qualified path.
//!
//! Detection strips `//` line comments and string-literal contents before
//! matching, so commented-out code and string literals never flag. Char
//! literals and raw strings are not handled (none appear in the scanned
//! sources).

use std::path::{Path, PathBuf};

fn src_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        for entry in std::fs::read_dir(&current).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// Line with `//` comments and string-literal contents removed, so detection
/// never flags commented-out code or string literals.
fn code_part(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '/' if chars.peek() == Some(&'/') => break,
            _ => out.push(c),
        }
    }
    out
}

/// Line numbers whose code part contains any of the needles.
fn flagged_lines(source: &str, needles: &[&str]) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let code = code_part(line);
            needles.iter().any(|needle| code.contains(needle))
        })
        .map(|(index, _)| index + 1)
        .collect()
}

/// Filesystem / environment I/O entry points forbidden in presentation.
/// DTO field access (`e.is_dir`, no parentheses) does not match.
const IO_PATTERNS: &[&str] = &[
    "std::fs",
    "std::env",
    "fs::",
    "env::",
    ".is_dir()",
    ".is_file()",
    "read_dir",
    "File::",
    "current_exe",
    "current_dir(",
    ".metadata(",
];

fn direct_io_lines(source: &str) -> Vec<usize> {
    flagged_lines(source, IO_PATTERNS)
}

#[test]
fn presentation_never_references_domain_or_infrastructure() {
    let presentation = src_root().join("presentation");
    let mut violations = Vec::new();
    for file in rust_files(&presentation) {
        let source = std::fs::read_to_string(&file).unwrap();
        for line in flagged_lines(&source, &["crate::domain", "crate::infrastructure"]) {
            violations.push(format!(
                "{}:{line} references a forbidden layer",
                file.display()
            ));
        }
    }
    assert!(
        violations.is_empty(),
        "presentation layer must not reference domain/infrastructure:\n{}",
        violations.join("\n")
    );
}

#[test]
fn presentation_does_no_direct_io() {
    let presentation = src_root().join("presentation");
    let mut violations = Vec::new();
    for file in rust_files(&presentation) {
        let source = std::fs::read_to_string(&file).unwrap();
        for line in direct_io_lines(&source) {
            violations.push(format!(
                "{}:{line} uses direct I/O or environment access",
                file.display()
            ));
        }
    }
    assert!(
        violations.is_empty(),
        "presentation layer must not do direct I/O or environment access:\n{}",
        violations.join("\n")
    );
}

#[test]
fn application_never_references_infrastructure() {
    let application = src_root().join("application");
    let mut violations = Vec::new();
    for file in rust_files(&application) {
        let source = std::fs::read_to_string(&file).unwrap();
        for line in flagged_lines(&source, &["crate::infrastructure"]) {
            violations.push(format!(
                "{}:{line} references `crate::infrastructure`",
                file.display()
            ));
        }
    }
    assert!(
        violations.is_empty(),
        "application layer must not reference infrastructure:\n{}",
        violations.join("\n")
    );
}

#[cfg(test)]
mod unit {
    use super::{code_part, direct_io_lines, flagged_lines};

    #[test]
    fn flagged_lines_finds_qualified_paths_outside_use_statements() {
        let source = "let pack = crate::domain::pack::entity::Pack;\n";
        assert_eq!(flagged_lines(source, &["crate::domain"]), vec![1]);
    }

    #[test]
    fn flagged_lines_ignores_comments_and_string_literals() {
        let source = "// use crate::domain::fake;\nlet x = \"crate::domain\";\nlet y = 1; // crate::infrastructure\n";
        assert!(flagged_lines(source, &["crate::domain", "crate::infrastructure"]).is_empty());
    }

    #[test]
    fn code_part_drops_comment_and_string_content() {
        assert_eq!(code_part("let a = 1; // trailing"), "let a = 1; ");
        assert_eq!(code_part("let s = \"a // b\";"), "let s = ;");
        assert_eq!(code_part("let q = \"esc \\\" quote\";"), "let q = ;");
    }

    #[test]
    fn direct_io_lines_detects_entry_points() {
        let source = "if next.is_dir() {}\nlet d = std::env::current_dir();\n";
        assert_eq!(direct_io_lines(source), vec![1, 2]);
    }

    #[test]
    fn direct_io_lines_ignores_dto_field_access_and_comments() {
        let source = "let entries = l.entries.iter().map(|e| (e.name.clone(), e.is_dir));\n// std::fs::read(dir)\n";
        assert!(direct_io_lines(source).is_empty());
    }
}
