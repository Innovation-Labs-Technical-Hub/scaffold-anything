//! Which jobs of the workflow that proves the apps count for a release: those
//! that prove something the tool offers. A job proves the platforms whose
//! `apps/` directory it works in; one that names none proves what the jobs that
//! need it prove. A job of which neither says anything counts.

use std::collections::{BTreeMap, BTreeSet};

/// The job of `platforms.yml` that only names the jobs that got no runner. It
/// waits for every other one and proves nothing, so waiting for one says nothing
/// about what that one proves.
pub const REPORT: &str = "runners";

/// The keys of the jobs of `workflow` that do not count, because all they prove
/// is held back in the catalog's `options`.
pub fn not_counted(workflow: &str, options: &str) -> Result<BTreeSet<String>, String> {
    let held = held_back(options)?;
    let mut jobs = jobs(workflow);
    jobs.remove(REPORT);
    // Whether a job proves only what is held back, as far as it is known.
    let mut only_held: BTreeMap<&str, bool> = jobs
        .iter()
        .filter_map(|(key, lines)| {
            let apps = apps(lines);
            let all = apps.iter().all(|app| held.contains(*app));
            (!apps.is_empty()).then_some((key.as_str(), all))
        })
        .collect();
    // Then what the others are needed for, until nothing more is learned.
    loop {
        let learned = jobs
            .keys()
            .filter(|key| !only_held.contains_key(key.as_str()))
            .find_map(|key| {
                let of_those_that_need_it: Option<Vec<bool>> = jobs
                    .iter()
                    .filter(|(_, lines)| needs(lines).any(|needed| needed == key))
                    .map(|(other, _)| only_held.get(other.as_str()).copied())
                    .collect();
                let known = of_those_that_need_it?;
                let all = !known.is_empty() && known.iter().all(|held| *held);
                Some((key.as_str(), all))
            });
        let Some((key, all)) = learned else { break };
        only_held.insert(key, all);
    }
    Ok(only_held
        .into_iter()
        .filter(|(_, all)| *all)
        .map(|(key, _)| key.to_owned())
        .collect())
}

/// The platforms the catalog holds back.
fn held_back(options: &str) -> Result<BTreeSet<String>, String> {
    let catalog: toml::Table =
        toml::from_str(options).map_err(|error| format!("catalog/options.toml: {error}"))?;
    let options = catalog
        .get("option")
        .and_then(toml::Value::as_array)
        .ok_or("catalog/options.toml has no options")?;
    Ok(options
        .iter()
        .filter(|option| {
            option.get("question").and_then(toml::Value::as_str) == Some("platforms")
                && option.get("held_back").is_some()
        })
        .filter_map(|option| option.get("value")?.as_str().map(str::to_owned))
        .collect())
}

/// The names of the `apps/` directories a job works in.
fn apps(lines: &str) -> BTreeSet<&str> {
    lines
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .flat_map(|line| line.split("apps/").skip(1))
        .filter_map(|rest| {
            rest.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
                .next()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

/// The jobs a job waits for.
fn needs(lines: &str) -> impl Iterator<Item = &str> {
    lines
        .lines()
        .filter_map(|line| line.strip_prefix("    needs: "))
        .flat_map(|named| named.trim_matches(['[', ']']).split(','))
        .map(str::trim)
}

/// The jobs of a workflow by their key, each with its lines.
pub fn jobs(workflow: &str) -> BTreeMap<String, String> {
    let mut jobs: BTreeMap<String, String> = BTreeMap::new();
    let mut job = None;
    for line in workflow.lines().skip_while(|line| *line != "jobs:").skip(1) {
        let key = line.strip_prefix("  ").and_then(|l| l.strip_suffix(':'));
        match key {
            Some(key) if !key.starts_with([' ', '#']) => job = Some(key.to_owned()),
            _ => {
                if let Some(job) = &job {
                    let lines = jobs.entry(job.clone()).or_default();
                    lines.push_str(line);
                    lines.push('\n');
                }
            }
        }
    }
    jobs
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELD: &str = "\
[[option]]
question = \"platforms\"
value = \"web\"

[[option]]
question = \"platforms\"
value = \"mobile\"
held_back = \"not proven\"
";

    fn without(workflow: &str) -> Vec<String> {
        let jobs = not_counted(workflow, HELD).expect("a catalog");
        jobs.into_iter().collect()
    }

    /// Scenario: release: Held-back app that failed
    #[test]
    fn a_job_of_a_held_back_app_and_what_only_it_needs_do_not_count() {
        let workflow = "\
jobs:
  source:
    runs-on: a
  project:
    needs: source
  android:
    needs: [project]
    steps:
      - run: bun run --cwd apps/mobile e2e
";
        assert_eq!(without(workflow), ["android", "project", "source"]);
    }

    /// Scenario: release: Held-back app that failed
    #[test]
    fn the_report_that_waits_for_every_job_changes_nothing_about_them() {
        let workflow = "\
jobs:
  project:
    runs-on: a
  android:
    needs: project
    steps:
      - run: bun run --cwd apps/mobile e2e
  runners:
    needs: [project, android]
";
        assert_eq!(without(workflow), ["android", "project"]);
    }

    /// What cannot be told to prove only held-back options counts.
    #[test]
    fn a_job_that_cannot_be_told_apart_counts() {
        let workflow = "\
jobs:
  alone:
    steps:
      - run: make check
  both:
    needs: shared
    steps:
      - run: bun run --cwd apps/mobile e2e
      - run: bun run --cwd apps/web e2e
  unknown:
    steps:
      - run: make -C apps/watch
  shared:
    runs-on: a
  held:
    needs: shared
    steps:
      # Not apps/web, which a comment only names.
      - run: make -C apps/mobile
";
        assert_eq!(without(workflow), ["held"]);
    }

    /// Scenario: release: Option that becomes offered
    #[test]
    fn every_job_that_proves_an_app_counts_as_the_catalog_is() {
        let workflow = include_str!("../../../.github/workflows/platforms.yml");
        let options = include_str!("../../../catalog/options.toml");
        assert_eq!(not_counted(workflow, options), Ok(BTreeSet::new()));
    }

    /// Scenario: release: Option that becomes offered
    #[test]
    fn every_held_back_app_of_the_catalog_has_jobs_that_come_back_with_it() {
        let workflow = include_str!("../../../.github/workflows/platforms.yml");
        let options = include_str!("../../../catalog/options.toml");
        let held = options.matches("\nheld_back = ").count();
        let apps: BTreeSet<&str> = jobs(workflow)
            .values()
            .flat_map(|lines| {
                ["mobile", "desktop"]
                    .into_iter()
                    .filter(|app| lines.contains(&format!("apps/{app}")))
            })
            .collect();
        assert_eq!(apps, BTreeSet::from(["desktop", "mobile"]));
        // Nothing is offered that no job proves, and nothing stays unclear.
        assert!(held <= apps.len(), "a held-back option has no job");
        for (key, lines) in jobs(workflow).into_iter().filter(|(k, _)| k != REPORT) {
            let needed = jobs(workflow)
                .values()
                .any(|other| other.contains(&format!("needs: {key}\n")));
            assert!(needed || lines.contains("apps/"), "{key} proves what?");
        }
    }
}
