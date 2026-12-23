use serde::Deserialize;

/// What a module adds. The order is the order of composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// What every project has.
    Base,
    /// The terms of the project's license.
    License,
    /// The workspace of one ecosystem.
    Ecosystem,
    /// The directory and rules of one platform.
    Platform,
    /// A library shared inside one ecosystem.
    Library,
    /// One app or service.
    Stack,
    /// A capability added to a stack.
    Feature,
    /// An adapter of a port for one provider.
    Provider,
    /// Containers and infrastructure.
    Infrastructure,
}

/// The content of a `module.toml`. A field the engine does not know is an
/// error, so a module cannot ask for a script or a text patch.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Identity of the module.
    pub module: Identity,
    /// Where its files go.
    #[serde(default)]
    pub placement: Placement,
    /// Modules that must be present as well.
    #[serde(default)]
    pub requires: ModuleList,
    /// Modules it cannot be combined with.
    #[serde(default)]
    pub conflicts: ModuleList,
    /// What else can affect it, for the choice of tested combinations.
    #[serde(default)]
    pub interaction: Interaction,
    /// Its parts of files that several modules write.
    #[serde(default)]
    pub contribute: Vec<Contribution>,
    /// The lock file of an ecosystem's workspace.
    pub lock: Option<Lock>,
    /// Commands that prove the module, run by CI on every combination.
    #[serde(default)]
    pub checks: Vec<Check>,
}

/// Identity of a module.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    /// Its id, equal to its directory with `.` for `/`.
    pub id: String,
    /// What it adds.
    pub kind: Kind,
    /// Message id of the sentence that says what it adds.
    pub summary: String,
    /// The ecosystem its code belongs to, such as `ts` or `go`.
    pub ecosystem: Option<String>,
    /// For a module of kind `base`: it is part of a project only while no
    /// module of this kind is, for what is true only until then.
    pub only_without: Option<Kind>,
}

/// Where the files of a module go.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    /// The directory below the project. May start with `{libs_core}` or
    /// `{libs_utils}` and may contain `{service}`.
    #[serde(default)]
    pub root: String,
    /// Files, relative to `files/`, that are programs. Declared here because
    /// not every platform stores it with the file.
    #[serde(default)]
    pub executable: Vec<String>,
}

/// A list of module ids.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleList {
    /// The ids.
    #[serde(default)]
    pub modules: Vec<String>,
}

/// Effects between modules that their files do not show.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interaction {
    /// Contracts it offers, such as `openapi:api`.
    #[serde(default)]
    pub provides: Vec<String>,
    /// Contracts it relies on.
    #[serde(default)]
    pub consumes: Vec<String>,
    /// Modules it affects in another way.
    #[serde(default)]
    pub interacts_with: Vec<String>,
}

/// One part of a shared file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contribution {
    /// The shared file, relative to the project.
    pub file: String,
    /// The format id, which decides the merger.
    pub format: String,
    /// The part, relative to the module.
    pub fragment: String,
}

/// The lock file of a workspace that several modules add members to. No module
/// can carry it, so the catalog stores one for each tested combination.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    /// The lock file, relative to the project.
    pub file: String,
    /// The part of the root README of a project that has to start without it,
    /// relative to the module.
    pub without: String,
}

/// A command that proves a module.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// What it proves, such as `test` or `boundaries`.
    pub name: String,
    /// The command and its arguments.
    pub run: Vec<String>,
}
