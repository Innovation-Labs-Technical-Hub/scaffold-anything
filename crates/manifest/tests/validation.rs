//! Modules are refused with the file and the reason before they are used.

use scaffold_manifest::{Library, SourceFile};

fn file(path: &str, text: &str) -> SourceFile {
    SourceFile {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }
}

fn manifest(id: &str, kind: &str, rest: &str) -> SourceFile {
    file(
        &format!("{}/module.toml", id.replace('.', "/")),
        &format!("[module]\nid = \"{id}\"\nkind = \"{kind}\"\nsummary = \"m\"\n{rest}"),
    )
}

fn problems(files: &[SourceFile]) -> Vec<String> {
    match Library::from_files(files) {
        Ok(_) => Vec::new(),
        Err(problems) => problems.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn reads_every_part_of_a_module() {
    let library = Library::from_files(&[
        manifest(
            "base",
            "base",
            "[placement]\nexecutable = [\"run.sh\"]\n[[contribute]]\nfile = \".gitignore\"\nformat = \"lines\"\nfragment = \"contrib/gitignore\"\n",
        ),
        file("base/files/run.sh", "echo\n"),
        file("base/contrib/gitignore", "dist\n"),
        file(
            "base/principles/a.md",
            "**Rule.** R\n\n**Why.** W\n\n**Checked by.** C\n",
        ),
        file("base/skills/one/SKILL.md", "---\nname: one\n---\n"),
        file("base/THIRD_PARTY.md", "## Part\n\nText\n"),
    ])
    .expect("valid");
    let base = library.get("base").expect("read");
    assert!(base.files["run.sh"].executable);
    assert_eq!(
        base.project_files.keys().collect::<Vec<_>>(),
        [".agents/skills/one/SKILL.md", ".principles/a.md"]
    );
    assert_eq!(
        base.shared.iter().map(|s| &s.file).collect::<Vec<_>>(),
        ["THIRD_PARTY_NOTICES.md", ".gitignore"]
    );
}

/// Scenario: generation-safety: Manifest asks for a hook
#[test]
fn a_manifest_with_a_hook_or_script_field_is_refused() {
    for field in [
        "[hooks]\npost = \"npm install\"\n",
        "[module.scripts]\nafter = \"sh run.sh\"\n",
        "[[contribute]]\nfile = \"a\"\nformat = \"lines\"\nfragment = \"contrib/a\"\npatch = \"s/a/b/\"\n",
    ] {
        let found = problems(&[manifest("base", "base", field)]);
        assert_eq!(found.len(), 1, "{field}");
        assert!(found[0].starts_with("base/module.toml: "), "{}", found[0]);
        assert!(found[0].contains("unknown field"), "{}", found[0]);
    }
}

/// Scenario: composition: Placeholder in a module file
#[test]
fn a_template_placeholder_is_refused_with_its_line() {
    let found = problems(&[
        manifest("base", "base", ""),
        file(
            "base/files/package.json",
            "{\n  \"name\": \"{{ slug }}\"\n}\n",
        ),
        file("base/files/ci.yml", "run: ${{ github.sha }}\n"),
        file("base/files/App.vue", "<p>{{ text }}</p>\n"),
    ]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("base/files/package.json:2: "));
}

/// Scenario: composition: Required module missing
#[test]
fn a_required_module_that_does_not_exist_is_refused_with_both_names() {
    let found = problems(&[manifest(
        "stack.api",
        "stack",
        "[requires]\nmodules = [\"platform.backend\"]\n",
    )]);
    assert_eq!(
        found,
        ["stack/api/module.toml: `stack.api` requires `platform.backend`, which does not exist"]
    );
}

#[test]
fn a_module_may_not_require_one_that_is_composed_after_it() {
    let found = problems(&[
        manifest("a", "platform", "[requires]\nmodules = [\"b\"]\n"),
        manifest("b", "feature", ""),
    ]);
    assert_eq!(
        found,
        ["a/module.toml: `a` requires `b`, which is composed after it"]
    );
}

#[test]
fn every_problem_is_reported_at_once() {
    let found = problems(&[
        file("stray.txt", ""),
        manifest("base", "base", "[placement]\nroot = \"../out\"\n"),
        file("base/notes.txt", ""),
        file("base/contrib/unused", ""),
        file("base/principles/a.md", "**Rule.** only\n"),
        manifest("x", "stack", ""),
    ]);
    assert_eq!(found.len(), 5, "{found:#?}");
}

#[test]
fn the_id_must_match_the_directory() {
    let found = problems(&[file(
        "license/mit/module.toml",
        "[module]\nid = \"license.apache\"\nkind = \"license\"\nsummary = \"m\"\n",
    )]);
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("must be `license.mit`"));
}
