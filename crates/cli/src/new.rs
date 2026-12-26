use std::fs;
use std::mem::discriminant;
use std::path::{Path, PathBuf};

use scaffold_answers::{Answers, Given};
use scaffold_compose::Engine;
use scaffold_plan::{ANSWERS_FILE, Change, Plan, PlanError, Project, State, Target, restore};
use scaffold_prompt::Terminal;
use scaffold_tree::written;

use crate::args::New;
use crate::outcome::{Failure, Outcome};
use crate::report;
use crate::stop::{self, Stop};
use crate::texts::{fill, text};
use crate::wizard::{Decision, Wizard, hints};
use crate::{project, report::line};

/// Creates a project, or writes an existing one again from its answers.
pub(crate) fn run(engine: &Engine, args: &New) -> Result<Outcome, Failure> {
    let is_interactive = !args.default && args.answers.is_none();
    if is_interactive && !Terminal::is_usable() {
        return Err(Failure::Usage(text("error.no_terminal")));
    }
    if let Some(directory) = &args.directory {
        // Before the answers are read: they can be a file of the project that
        // a killed run moved away.
        open(directory, args.dry_run)?;
    }
    let given = match &args.answers {
        Some(file) => read_answers(file)?,
        None => Given::default(),
    };
    // Only from here on: a signal ends the reading of answers at once.
    let stop = Stop::listen();
    let run = Run {
        engine,
        only_show: args.dry_run,
        stop: &stop,
    };
    let directory = match (&args.directory, &given.slug, &given.name) {
        (Some(directory), _, _) => Some(directory.clone()),
        (None, Some(slug), _) => Some(PathBuf::from(slug.as_str())),
        (None, None, Some(name)) => {
            let answers = project::complete(
                engine,
                Given {
                    name: Some(name.clone()),
                    ..Given::default()
                },
                Path::new(""),
            )?;
            Some(PathBuf::from(answers.project.slug.as_str()))
        }
        (None, None, None) => None,
    };
    let target = directory
        .map(|path| open(&path, args.dry_run))
        .transpose()?;
    if let Some(target) = &target
        && let State::Project(project) = target.state()
    {
        return run.again(target, project, &given, is_interactive);
    }
    if is_interactive {
        return run.ask(target);
    }
    let Some(target) = target else {
        return Err(if args.default {
            Failure::Usage(text("error.no_directory"))
        } else {
            Failure::Failed(text("error.no_name"))
        });
    };
    let answers = project::complete(engine, given, target.path())?;
    let plan = run.plan(&target, &answers)?;
    run.create(&answers, &plan)
}

fn read_answers(file: &Path) -> Result<Given, Failure> {
    let shown = written(file);
    let source = fs::read_to_string(file).map_err(|error| {
        let reason = error.to_string();
        Failure::Failed(fill(
            "error.answers_read",
            &[("file", &shown), ("reason", &reason)],
        ))
    })?;
    parse(&source, &shown)
}

fn parse(source: &str, file: &str) -> Result<Given, Failure> {
    Given::parse(source).map_err(|error| {
        let reason = error.to_string();
        Failure::Failed(fill(
            "error.answers",
            &[("file", file), ("reason", &reason)],
        ))
    })
}

/// Looks at the target. What an earlier run left half done is undone first.
fn open(path: &Path, only_show: bool) -> Result<Target, Failure> {
    let target = Target::inspect(path)?;
    if !matches!(target.state(), State::Unfinished) {
        return Ok(target);
    }
    let shown = written(target.path());
    if only_show {
        return Err(Failure::Failed(fill(
            "error.unfinished",
            &[("path", &shown)],
        )));
    }
    let kept = restore(&target)?;
    report::restored(&shown, &kept);
    Ok(Target::inspect(path)?)
}

/// Looks at the target of a new project again. While the questions were open
/// somebody may have put something there.
fn look_again(target: &Target) -> Result<Target, Failure> {
    let now = Target::inspect(target.path())?;
    if discriminant(now.state()) == discriminant(target.state()) {
        return Ok(now);
    }
    let path = target.path().to_path_buf();
    Err(PlanError::ChangedMeanwhile { path }.into())
}

struct Run<'a> {
    engine: &'a Engine,
    /// Whether to show what would happen and do nothing.
    only_show: bool,
    stop: &'a Stop,
}

impl Run<'_> {
    fn plan(&self, target: &Target, answers: &Answers) -> Result<Plan, Failure> {
        let tree = self.engine.generate(answers).map_err(|error| {
            Failure::Failed(fill("error.generate", &[("reason", &error.to_string())]))
        })?;
        Ok(Plan::new(target, &tree)?)
    }

    fn write(&self, plan: &Plan) -> Result<(), Failure> {
        Ok(plan.apply(&|| !self.stop.is_requested())?)
    }

    /// A new project from complete answers, without a question.
    fn create(&self, answers: &Answers, plan: &Plan) -> Result<Outcome, Failure> {
        if !self.engine.questions().offers_a_stack() {
            line(&text("review.baseline"));
            line("");
        }
        report::answers(self.engine, answers, plan)?;
        report::plan(plan, self.only_show);
        report::lock_files_left_out(self.engine, plan);
        self.finish_new(answers, plan)
    }

    fn finish_new(&self, answers: &Answers, plan: &Plan) -> Result<Outcome, Failure> {
        if self.only_show {
            line(&text("plan.dry_run"));
            return Ok(Outcome::Done);
        }
        self.write(plan)?;
        let path = written(plan.target().path());
        let name = &answers.project.name;
        line(&fill("done.created", &[("name", name), ("path", &path)]));
        report::lock_files_to_make(self.engine, plan);
        line(&text("done.next"));
        Ok(Outcome::Done)
    }

    /// A new project from questions in the terminal.
    fn ask(&self, target: Option<Target>) -> Result<Outcome, Failure> {
        if !self.engine.questions().offers_a_stack() {
            report::note(&text("review.baseline"));
            report::note("");
        }
        let stop = || self.stop.is_requested();
        let mut terminal = Terminal::new(hints(), &stop, stop::abandon);
        let mut wizard = Wizard::new(self.engine, &mut terminal, target);
        loop {
            let (target, answers) = wizard.fill()?;
            let target = look_again(&target)?;
            let plan = self.plan(&target, &answers)?;
            report::note("");
            report::answers(self.engine, &answers, &plan)?;
            report::plan(&plan, self.only_show);
            report::lock_files_left_out(self.engine, &plan);
            if self.only_show {
                return self.finish_new(&answers, &plan);
            }
            match wizard.confirm()? {
                Decision::Write => {
                    let plan = self.plan(&look_again(&target)?, &answers)?;
                    return self.finish_new(&answers, &plan);
                }
                Decision::Back => {}
            }
        }
    }

    /// Writes an existing project again from the answers stored in it.
    fn again(
        &self,
        target: &Target,
        project: &Project,
        given: &Given,
        is_interactive: bool,
    ) -> Result<Outcome, Failure> {
        let path = written(target.path());
        let file = written(&target.path().join(ANSWERS_FILE));
        let stored = parse(&project.answers, &file)?;
        if !project::has_own_answers(project, &stored) {
            return Err(Failure::Failed(fill(
                "error.edited_answers",
                &[("file", &file)],
            )));
        }
        let differing = project::differences(given, &stored);
        if !differing.is_empty() {
            let keys = differing.join(", ");
            return Err(Failure::Failed(fill(
                "error.other_answers",
                &[("path", &path), ("keys", &keys)],
            )));
        }
        let answers = project::complete(self.engine, stored, target.path())?;
        let plan = self.plan(target, &answers)?;
        report::plan(&plan, self.only_show);
        let entries = plan.entries().iter();
        let conflicts = entries.filter(|e| e.change == Change::Conflict).count();
        if self.only_show {
            line(&text("plan.dry_run"));
            return Ok(Outcome::Done);
        }
        if plan.is_empty() {
            self.write(&plan)?; // It may still have to clean up.
            line(&fill("done.nothing", &[("path", &path)]));
        } else {
            if is_interactive {
                let stop = || self.stop.is_requested();
                Wizard::new(
                    self.engine,
                    &mut Terminal::new(hints(), &stop, stop::abandon),
                    None,
                )
                .confirm_change()?;
            }
            self.write(&plan)?;
            line(&fill("done.updated", &[("path", &path)]));
        }
        if conflicts > 0 {
            let count = conflicts.to_string();
            line(&fill("done.conflicts", &[("count", &count)]));
            return Ok(Outcome::KeptChanges);
        }
        Ok(Outcome::Done)
    }
}
