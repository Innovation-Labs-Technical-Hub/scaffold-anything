use std::fmt;

use serde::Deserialize;

/// Where a question stands in the tree. The order is the order of asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    /// Identity of the project.
    Project,
    /// Whether a backend as a service is used, and which.
    Baas,
    /// Which platforms are built.
    Platforms,
    /// The stack of each platform.
    Stack,
    /// Choices that cut across stacks.
    CrossCutting,
    /// Where and how it runs.
    Infrastructure,
}

/// How a question is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QuestionKind {
    /// Exactly one option. The default is the option ranked first.
    One,
    /// Any number of options, none included.
    Several,
    /// Names the user types, such as those of the services.
    Names,
}

/// One question of the tree.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// Its id, which is also its key in an answers file.
    pub id: String,
    /// Where it stands in the tree.
    pub stage: Stage,
    /// How it is answered.
    pub kind: QuestionKind,
    /// A question of kind `names`: this one is asked once for each name.
    pub each: Option<String>,
    /// Conditions on earlier answers. All must hold for it to be asked.
    #[serde(default)]
    pub when: Vec<Condition>,
    /// The default of a question of kind `several` or `names`.
    #[serde(default)]
    pub default: Vec<String>,
    /// For a question of kind `names`: only the default is tested, so it is
    /// the answer and nobody is asked.
    #[serde(default)]
    pub fixed: bool,
}

impl Question {
    /// The key of this question for one service, or for the project.
    #[must_use]
    pub fn key(&self, service: Option<&str>) -> String {
        match (service, self.id.rsplit_once('.')) {
            (Some(service), Some((group, name))) => format!("{group}.{service}.{name}"),
            _ => self.id.clone(),
        }
    }
}

/// `question=value`, or `question=one|other`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Condition {
    /// The earlier question.
    pub question: String,
    /// The values that satisfy it.
    pub values: Vec<String>,
}

impl TryFrom<String> for Condition {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let (question, values) = text
            .split_once('=')
            .ok_or_else(|| format!("`{text}` is not `question=value`"))?;
        Ok(Self {
            question: question.to_owned(),
            values: values.split('|').map(str::to_owned).collect(),
        })
    }
}

/// One option of a question.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogOption {
    /// The question it answers.
    pub question: String,
    /// Its value in an answers file.
    pub value: String,
    /// Its place in the list; 1 is the default.
    pub rank: u32,
    /// The modules it brings in.
    #[serde(default)]
    pub modules: Vec<String>,
    /// Values of the same question this one is of no use without.
    #[serde(default)]
    pub needs: Vec<String>,
    /// Why it is tested and not offered yet: what still has to prove it.
    pub held_back: Option<String>,
}

impl fmt::Display for CatalogOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}={}", self.question, self.value)
    }
}
