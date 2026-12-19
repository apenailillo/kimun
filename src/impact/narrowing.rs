//! What a change comes to in each changed file: the functions it affects,
//! or why every use of the file counts.

use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

use serde::Serialize;

use crate::deps::graph::{Narrowed, Unnarrowed};
use crate::git::{ChangeKind, FileDiffStat};

/// What a change comes to in one changed file: the public functions it
/// affects, or why they cannot be told and every use of the file counts.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Narrowing {
    pub file: PathBuf,
    pub functions: Option<Vec<String>>,
    /// Why not, when `functions` is `None`.
    pub reason: Option<String>,
    /// The same why as a stable code, for tools that read the report: the
    /// words of `reason` may change, these do not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
    /// The module attributes the change touches that functions read, each
    /// with those functions: why they are among `functions`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<AttributeRead>,
}

/// A module attribute a change touches, and the functions that read it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AttributeRead {
    pub name: String,
    pub read_by: Vec<String>,
}

/// Why every use of a changed file counts, as a code that stays the same
/// from release to release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    NewFile,
    Deleted,
    Language,
    NoLines,
    Outside,
    CompileTime,
    Unread,
    Routes,
}

/// Why the change to a file cannot be narrowed: as a code, and in words.
/// A new or deleted file says so, whatever the lines.
fn unnarrowed(kind: ChangeKind, why: &Unnarrowed) -> (Cause, String) {
    match kind {
        ChangeKind::Added => (Cause::NewFile, "new file".to_string()),
        ChangeKind::Deleted => (Cause::Deleted, "deleted".to_string()),
        ChangeKind::Modified | ChangeKind::Renamed => untold(why),
    }
}

/// Why the lines a change touches cannot be narrowed.
fn untold(why: &Unnarrowed) -> (Cause, String) {
    match why {
        Unnarrowed::Language => (
            Cause::Language,
            "its language does not tell functions".to_string(),
        ),
        Unnarrowed::NoLines => (Cause::NoLines, "no changed line is known".to_string()),
        Unnarrowed::Outside(line) => (
            Cause::Outside,
            format!("line {line} is outside every function"),
        ),
        Unnarrowed::CompileTime(line, name) => (
            Cause::CompileTime,
            format!("line {line} sets {name}, read when the module compiles"),
        ),
        Unnarrowed::Unread(line, name) => (
            Cause::Unread,
            format!("line {line} sets {name}, which no function reads"),
        ),
        Unnarrowed::Routes(line) => (
            Cause::Routes,
            format!("line {line} declares routes, read when the router compiles"),
        ),
    }
}

impl Narrowing {
    /// What the change described by `stat` comes to in `file`.
    pub fn of(file: &Path, stat: &FileDiffStat, told: &Result<Narrowed, Unnarrowed>) -> Self {
        let mut narrowing = Narrowing {
            file: file.to_path_buf(),
            functions: None,
            reason: None,
            cause: None,
            attributes: Vec::new(),
        };
        match told {
            Ok(narrowed) => {
                narrowing.functions = Some(narrowed.functions.iter().cloned().collect());
                narrowing.attributes = narrowed.attributes.iter().map(AttributeRead::of).collect();
            }
            Err(why) => {
                let (cause, reason) = unnarrowed(stat.kind, why);
                narrowing.cause = Some(cause);
                narrowing.reason = Some(reason);
            }
        }
        narrowing
    }
}

impl AttributeRead {
    /// An attribute of `Narrowed::attributes`, with the functions that read it.
    fn of((name, read_by): (&String, &BTreeSet<String>)) -> Self {
        AttributeRead {
            name: name.clone(),
            read_by: read_by.iter().cloned().collect(),
        }
    }
}

#[cfg(test)]
#[path = "narrowing_test.rs"]
mod tests;
