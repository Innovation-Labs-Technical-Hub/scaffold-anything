//! The messages that are not in the message file: those of the error types a
//! command shows. Each is made from its type, with the names of its fields in
//! braces. The matches name every variant, so a new one does not build before
//! it has its text here, and then needs its entry on the page of problems.

use std::io;
use std::path::PathBuf;

use scaffold_agent_files::{Error as AgentError, Finding};
use scaffold_answers::{GivenError, NameError};
use scaffold_plan::PlanError;
use scaffold_questions::{FlowError, HeldBack};
use scaffold_tree::{NameProblem, PathError};

/// The name and the text of one sample of each variant of `$kind`. One match
/// is made of the patterns, which the compiler wants complete.
macro_rules! each_variant {
    ($kind:ty: $($pattern:pat $(if $guard:expr)? => $name:literal = $sample:expr),+ $(,)?) => {{
        let named = |error: &$kind| match error {
            $($pattern $(if $guard)? => $name,)+
        };
        [$($sample),+].map(|error: $kind| (named(&error).to_owned(), error.to_string()))
    }};
}

fn path() -> PathBuf {
    PathBuf::from("{path}")
}

fn name() -> String {
    "{name}".to_owned()
}

fn key() -> String {
    "{key}".to_owned()
}

fn value() -> String {
    "{value}".to_owned()
}

fn reason() -> String {
    "{reason}".to_owned()
}

/// The text with `{reason}` where it says why, which a sample has to name.
fn open((name, text): (String, String)) -> (String, String) {
    // This one is nothing but such a reason.
    if name == "refusal.interrupted" {
        return (name, text);
    }
    let whys = [
        NameProblem::Reserved.to_string(),
        NameError::Reserved.to_string(),
        PlanError::Interrupted.to_string(),
    ];
    let text = whys
        .iter()
        .fold(text, |text, why| text.replace(why, "{reason}"));
    (name, text)
}

/// Why nothing was written. A path that cannot be in a project has its own.
fn plan() -> Vec<(String, String)> {
    let staging = path;
    let io = || PlanError::Io {
        action: "{action}",
        path: path(),
        source: io::Error::other("{reason}"),
    };
    let stopped = || Box::new(PlanError::Interrupted);
    each_variant!(PlanError:
        PlanError::NotEmpty { .. } => "refusal.not_empty" = PlanError::NotEmpty {
            directory: path(), entries: vec!["{files}".to_owned()], more: 0,
        },
        PlanError::NotADirectory { .. } => "refusal.not_a_directory"
            = PlanError::NotADirectory { path: path() },
        PlanError::DanglingLink { .. } => "refusal.dangling_link"
            = PlanError::DanglingLink { path: path() },
        PlanError::Name { .. } => "refusal.directory_name"
            = PlanError::Name { name: name(), problem: NameProblem::Reserved },
        // Its texts are those of `paths`.
        PlanError::Path(_) => "path.any"
            = PlanError::Path(PathError::GitDirectory { path: "{path}".to_owned() }),
        PlanError::BadState { .. } => "refusal.bad_state"
            = PlanError::BadState { file: path(), reason: reason() },
        PlanError::Link { .. } => "refusal.link" = PlanError::Link { path: path() },
        PlanError::InTheWay { .. } => "refusal.in_the_way"
            = PlanError::InTheWay { path: path() },
        PlanError::Busy { .. } => "refusal.busy" = PlanError::Busy { staging: staging() },
        PlanError::ForeignStaging { .. } => "refusal.foreign_staging"
            = PlanError::ForeignStaging { staging: staging() },
        PlanError::OtherOwner { .. } => "refusal.other_owner"
            = PlanError::OtherOwner { staging: staging() },
        PlanError::Unfinished { .. } => "refusal.unfinished"
            = PlanError::Unfinished { directory: path() },
        PlanError::ChangedMeanwhile { .. } => "refusal.changed_meanwhile"
            = PlanError::ChangedMeanwhile { path: path() },
        PlanError::Interrupted => "refusal.interrupted" = PlanError::Interrupted,
        PlanError::NotUndone { .. } => "refusal.not_undone"
            = PlanError::NotUndone { cause: stopped(), undo: stopped() },
        PlanError::Io { .. } => "refusal.io" = io(),
    )
    .into_iter()
    .filter(|(name, _)| name != "path.any")
    .collect()
}

fn paths() -> [(String, String); 4] {
    let path = || "{path}".to_owned();
    each_variant!(PathError:
        PathError::Name { .. } => "path.name"
            = PathError::Name { path: path(), problem: NameProblem::Reserved },
        PathError::NotAscii { .. } => "path.not_ascii" = PathError::NotAscii { path: path() },
        PathError::GitDirectory { .. } => "path.git_directory"
            = PathError::GitDirectory { path: path() },
        PathError::TooLong { .. } => "path.too_long" = PathError::TooLong { path: path() },
    )
}

/// Why answers do not fit the questions.
fn flow() -> [(String, String); 10] {
    let held = HeldBack {
        key: key(),
        value: value(),
        reason: reason(),
    };
    let not_offered = |allowed: Vec<String>| FlowError::NotOffered {
        key: key(),
        value: value(),
        allowed,
    };
    each_variant!(FlowError:
        FlowError::UnknownKey { closest: Some(_), .. } => "flow.unknown_key_like"
            = FlowError::UnknownKey { key: key(), closest: Some("{closest}".to_owned()) },
        FlowError::UnknownKey { closest: None, .. } => "flow.unknown_key"
            = FlowError::UnknownKey { key: key(), closest: None },
        FlowError::NotAsked { .. } => "flow.not_asked" = FlowError::NotAsked { key: key() },
        FlowError::HeldBack(_) => "flow.held_back" = FlowError::HeldBack(vec![held]),
        FlowError::NotOffered { allowed, .. } if allowed.is_empty() => "flow.nothing_offered"
            = not_offered(Vec::new()),
        FlowError::NotOffered { .. } => "flow.not_offered"
            = not_offered(vec!["{values}".to_owned()]),
        FlowError::Needs { .. } => "flow.needs"
            = FlowError::Needs { key: key(), value: value(), needed: "{needed}".to_owned() },
        FlowError::WrongShape { list: true, .. } => "flow.wants_a_list"
            = FlowError::WrongShape { key: key(), list: true },
        FlowError::WrongShape { list: false, .. } => "flow.wants_one_text"
            = FlowError::WrongShape { key: key(), list: false },
        FlowError::Name { .. } => "flow.name"
            = FlowError::Name { key: key(), value: value(), problem: NameError::Reserved },
    )
}

/// Why an answers file cannot be read; shown after the name of the file.
fn given() -> [(String, String); 6] {
    each_variant!(GivenError:
        GivenError::Syntax(_) => "given.syntax" = GivenError::Syntax(reason()),
        GivenError::SchemaMissing => "given.schema_missing" = GivenError::SchemaMissing,
        GivenError::SchemaUnknown(_) => "given.schema_unknown"
            = GivenError::SchemaUnknown("{found}".to_owned()),
        GivenError::Type { .. } => "given.type"
            = GivenError::Type { key: key(), expected: "{expected}" },
        GivenError::Name { .. } => "given.name"
            = GivenError::Name { key: key(), problem: NameError::Reserved },
        GivenError::UnknownKey(_) => "given.unknown_key" = GivenError::UnknownKey(key()),
    )
}

/// What `doctor` lists under `doctor.agents`.
fn findings() -> Vec<(String, String)> {
    let found = each_variant!(Finding:
        Finding::AgentsMdMissing => "finding.agents_missing" = Finding::AgentsMdMissing,
        Finding::AgentsMdTooLarge { .. } => "finding.agents_too_large"
            = Finding::AgentsMdTooLarge { bytes: 0 },
        Finding::ClaudeMdMissing => "finding.claude_missing" = Finding::ClaudeMdMissing,
        Finding::ClaudeMdNotAnImport => "finding.claude_not_an_import"
            = Finding::ClaudeMdNotAnImport,
        Finding::Link { .. } => "finding.link" = Finding::Link { path: path() },
        Finding::InTheWay { .. } => "finding.in_the_way" = Finding::InTheWay { path: path() },
        Finding::InvalidSkill { .. } => "finding.invalid_skill"
            = Finding::InvalidSkill { dir: path(), file: None, reason: reason() },
        Finding::GeneratedMissing { .. } => "finding.generated_missing"
            = Finding::GeneratedMissing { path: path() },
        Finding::GeneratedDiffers { .. } => "finding.generated_differs"
            = Finding::GeneratedDiffers { path: path() },
        Finding::GeneratedStale { .. } => "finding.generated_stale"
            = Finding::GeneratedStale { path: path() },
        Finding::SkillWithoutSource { .. } => "finding.skill_without_source"
            = Finding::SkillWithoutSource { dir: path() },
    );
    found
        .into_iter()
        .map(|(name, text)| (name, text.replace("has 0 bytes", "has {bytes} bytes")))
        .collect()
}

/// Why the agent files could not be read.
fn agents() -> Vec<(String, String)> {
    each_variant!(AgentError:
        AgentError::Io { .. } => "agents.io"
            = AgentError::Io { path: path(), source: io::Error::other("{reason}") },
        AgentError::InvalidSource { .. } => "agents.invalid_source"
            = AgentError::InvalidSource { findings: Vec::new() },
    )
    .into()
}

/// Every message of these types, by the name a page quotes it with.
pub(super) fn texts() -> Vec<(String, String)> {
    let mut texts = plan();
    texts.extend(paths());
    texts.extend(flow());
    texts.extend(given());
    texts.extend(findings());
    texts.extend(agents());
    texts.into_iter().map(open).collect()
}
