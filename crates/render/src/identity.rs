use std::path::Path;

use scaffold_answers::{Project, Slug};

use crate::prose;

/// Every way the sample may be written, in lowercase. None may survive.
const PROJECT_TRACES: &[&str] = &[
    "scaffold-sample",
    "scaffold_sample",
    "scaffoldsample",
    "scaffold sample",
    "scaffold.sample",
    "scaffold/sample",
];
const SERVICE_TRACES: &[&str] = &[
    "sample-service",
    "sample_service",
    "sampleservice",
    "sample service",
    "sample.service",
    "sample/service",
];

/// What the sample identity is replaced with.
#[derive(Debug, Clone)]
pub struct Identity {
    /// Spellings that are valid anywhere, longest first.
    everywhere: Vec<(String, String)>,
    /// These and the spellings only people read, longest first.
    in_prose: Vec<(String, String)>,
    /// These and the display name, as it is written inside a JSON string.
    in_json: Vec<(String, String)>,
}

/// A trace of the sample identity that no spelling covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leftover {
    /// The line, counted from 1.
    pub line: usize,
    /// The trace, in lowercase.
    pub trace: &'static str,
}

/// The spellings of a short name: `order-desk`, `order_desk`, `OrderDesk`,
/// `orderDesk`, `ORDER_DESK`, `orderdesk`, `Order Desk`.
struct Spellings {
    kebab: String,
    snake: String,
    pascal: String,
    camel: String,
    upper: String,
    flat: String,
    title: String,
}

impl Spellings {
    fn of(slug: &Slug) -> Self {
        let words: Vec<&str> = slug.words().collect();
        let titled: Vec<String> = words
            .iter()
            .map(|word| {
                let mut letters = word.chars();
                letters.next().map_or_else(String::new, |first| {
                    first.to_ascii_uppercase().to_string() + letters.as_str()
                })
            })
            .collect();
        let pascal = titled.concat();
        let first = words.first().copied().unwrap_or_default();
        Self {
            kebab: words.join("-"),
            snake: words.join("_"),
            camel: first.to_owned() + &titled.get(1..).unwrap_or_default().concat(),
            pascal,
            upper: words.join("_").to_ascii_uppercase(),
            flat: words.concat(),
            title: titled.join(" "),
        }
    }

    fn rows(self, sample: [&str; 6]) -> Vec<(String, String)> {
        let values = [
            self.kebab,
            self.snake,
            self.pascal,
            self.camel,
            self.upper,
            self.flat,
        ];
        sample.into_iter().map(str::to_owned).zip(values).collect()
    }
}

impl Identity {
    /// The identity of `project`, and of `service` for a module that is placed
    /// once per service.
    #[must_use]
    pub fn new(project: &Project, service: Option<&Slug>) -> Self {
        let mut everywhere = Spellings::of(&project.slug).rows([
            "scaffold-sample",
            "scaffold_sample",
            "ScaffoldSample",
            "scaffoldSample",
            "SCAFFOLD_SAMPLE",
            "scaffoldsample",
        ]);
        let mut in_prose = vec![
            ("Scaffold Sample".to_owned(), project.name.clone()),
            (
                "2001 Scaffold Sample Authors".to_owned(),
                format!("{} {}", project.year, project.copyright_holder),
            ),
        ];
        if let Some(service) = service {
            let spellings = Spellings::of(service);
            in_prose.push(("Sample Service".to_owned(), spellings.title.clone()));
            everywhere.extend(spellings.rows([
                "sample-service",
                "sample_service",
                "SampleService",
                "sampleService",
                "SAMPLE_SERVICE",
                "sampleservice",
            ]));
        }
        in_prose.extend(everywhere.iter().cloned());
        let mut in_json = everywhere.clone();
        in_json.push(("Scaffold Sample".to_owned(), inside_json(&project.name)));
        let longest_first =
            |a: &(String, String), b: &(String, String)| (b.0.len(), &a.0).cmp(&(a.0.len(), &b.0));
        everywhere.sort_by(longest_first);
        in_prose.sort_by(longest_first);
        in_json.sort_by(longest_first);
        Self {
            everywhere,
            in_prose,
            in_json,
        }
    }

    /// Rewrites the content of the file at `path`.
    ///
    /// # Errors
    ///
    /// Returns every trace of the sample that no spelling covers. The copyright
    /// line is covered only in prose, the display name also in JSON: only there
    /// is one way to write any text without changing what surrounds it.
    pub fn text(&self, path: &str, text: &str) -> Result<String, Vec<Leftover>> {
        let prose = prose::start(path, text).unwrap_or(text.len());
        let (parsed, prose) = text.split_at(prose);
        let mut output = Output::default();
        let is_json = Path::new(path).extension().is_some_and(|e| e == "json");
        let in_parsed = if is_json {
            &self.in_json
        } else {
            &self.everywhere
        };
        output.rewrite(parsed, in_parsed);
        output.rewrite(prose, &self.in_prose);
        Self::finish(output)
    }

    /// Rewrites a path.
    ///
    /// # Errors
    ///
    /// Returns the traces of the sample that no spelling covers.
    pub fn path(&self, path: &str) -> Result<String, Vec<Leftover>> {
        let mut output = Output::default();
        output.rewrite(path, &self.everywhere);
        Self::finish(output)
    }

    fn finish(output: Output) -> Result<String, Vec<Leftover>> {
        // A paragraph can break its lines inside the name.
        let (text, lines) = in_one_line(&output.untouched);
        let mut leftovers: Vec<Leftover> = PROJECT_TRACES
            .iter()
            .chain(SERVICE_TRACES)
            .flat_map(|trace| {
                text.match_indices(trace).map(|(start, _)| Leftover {
                    line: lines[start],
                    trace,
                })
            })
            .collect();
        leftovers.sort_by_key(|leftover| leftover.line);
        if leftovers.is_empty() {
            Ok(output.text)
        } else {
            Err(leftovers)
        }
    }
}

/// The text as it is written between the quotes of a JSON string.
fn inside_json(text: &str) -> String {
    let mut written = String::new();
    for c in text.chars() {
        match c {
            '"' | '\\' => written.extend(['\\', c]),
            // A name has no control characters; none may pass if that changes.
            c if c.is_control() => {}
            c => written.push(c),
        }
    }
    written
}

/// The text in lowercase with every gap as one space, and for each byte of it
/// the line it came from.
fn in_one_line(text: &str) -> (String, Vec<usize>) {
    let mut line = 1;
    let (mut output, mut lines) = (String::new(), Vec::new());
    for c in text.chars() {
        if !c.is_whitespace() {
            output.push(c.to_ascii_lowercase());
        } else if !output.ends_with(' ') {
            output.push(' ');
        }
        lines.resize(output.len(), line);
        line += usize::from(c == '\n');
    }
    (output, lines)
}

#[derive(Default)]
struct Output {
    text: String,
    /// The source with every replaced spelling blanked out.
    untouched: String,
}

impl Output {
    fn rewrite(&mut self, source: &str, table: &[(String, String)]) {
        let mut rest = source;
        while let Some(next) = rest.chars().next() {
            if let Some((sample, value)) = table.iter().find(|(s, _)| rest.starts_with(s)) {
                self.text.push_str(value);
                self.untouched.push('\0');
                rest = &rest[sample.len()..];
            } else {
                self.text.push(next);
                self.untouched.push(next);
                rest = &rest[next.len_utf8()..];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(name: &str, slug: &str) -> Project {
        Project {
            name: name.to_owned(),
            slug: Slug::new(slug).expect("valid"),
            copyright_holder: "Acme".to_owned(),
            year: 2026,
        }
    }

    #[test]
    fn replaces_every_spelling_longest_first() {
        let identity = Identity::new(&project("Order Desk", "order-desk"), None);
        let source = "scaffold-sample scaffold_sample ScaffoldSample scaffoldSample SCAFFOLD_SAMPLE scaffoldsample";
        assert_eq!(
            identity.text("a.ts", source),
            Ok("order-desk order_desk OrderDesk orderDesk ORDER_DESK orderdesk".to_owned())
        );
        assert_eq!(
            identity.text("LICENSE", "Copyright (c) 2001 Scaffold Sample Authors"),
            Ok("Copyright (c) 2026 Acme".to_owned())
        );
        assert_eq!(
            identity.path("src/scaffold_sample/ScaffoldSample.java"),
            Ok("src/order_desk/OrderDesk.java".to_owned())
        );
    }

    /// Scenario: composition: Leftover spelling
    #[test]
    fn a_spelling_no_table_covers_is_reported_with_its_line() {
        let identity = Identity::new(&project("Order Desk", "order-desk"), None);
        assert_eq!(
            identity.text("a.ts", "one\nconst x = \"Scaffold-Sample\";\n"),
            Err(vec![Leftover {
                line: 2,
                trace: "scaffold-sample"
            }])
        );
    }

    /// Scenario: composition: Display name in a JSON file
    #[test]
    fn the_display_name_is_escaped_in_json() {
        let identity = Identity::new(&project("Say \"hi\" \\o/", "say-hi"), None);
        assert_eq!(
            identity.text("product.json", "{ \"name\": \"Scaffold Sample\" }"),
            Ok(r#"{ "name": "Say \"hi\" \\o/" }"#.to_owned())
        );
    }

    /// Scenario: composition: Display name in a structured file
    #[test]
    fn the_display_name_is_refused_where_a_program_reads_it() {
        let identity = Identity::new(&project("Say \"hi\": now", "say-hi"), None);
        let line = |line| {
            Err(vec![Leftover {
                line,
                trace: "scaffold sample",
            }])
        };
        assert_eq!(
            identity.text("compose.yaml", "\nx: Scaffold Sample"),
            line(2)
        );
        assert_eq!(
            identity.text("SKILL.md", "---\nname: Scaffold Sample\n---\n"),
            line(2)
        );
        assert_eq!(
            identity.text("SKILL.md", "---\nname: a\n---\nScaffold Sample\n"),
            Ok("---\nname: a\n---\nSay \"hi\": now\n".to_owned())
        );
    }

    /// Scenario: composition: Project named like the sample
    #[test]
    fn a_name_that_contains_the_sample_is_written_as_given() {
        let identity = Identity::new(&project("My Scaffold Sample", "my-scaffold-sample"), None);
        assert_eq!(
            identity.text("README.md", "# Scaffold Sample\n\nscaffold-sample\n"),
            Ok("# My Scaffold Sample\n\nmy-scaffold-sample\n".to_owned())
        );
    }

    #[test]
    fn the_service_name_needs_a_service_it_can_stand_for() {
        let project = project("Order Desk", "order-desk");
        let api = Slug::new("public-api").expect("valid");
        let source = "sample-service SampleService sample_service";
        assert_eq!(
            Identity::new(&project, Some(&api)).text("a.go", source),
            Ok("public-api PublicApi public_api".to_owned())
        );
        let refused = Identity::new(&project, None).text("a.go", source);
        assert_eq!(
            refused.map_err(|found| found[0].trace),
            Err("sample-service")
        );
    }

    /// A paragraph that is filled again can put the name on two lines.
    #[test]
    fn a_name_broken_over_two_lines_is_found() {
        let identity = Identity::new(&project("Order Desk", "order-desk"), None);
        assert_eq!(
            identity.text("README.md", "One\ntwo Scaffold\n  Sample.\n"),
            Err(vec![Leftover {
                line: 2,
                trace: "scaffold sample"
            }])
        );
    }
}
