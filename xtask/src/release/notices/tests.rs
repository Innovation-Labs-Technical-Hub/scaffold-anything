use super::*;
use crate::release::archive::{self, TARGETS};

/// What each archive has to hold, by the system it is for.
fn expected(target: &str) -> &'static [&'static str] {
    if target.contains("linux") {
        &[
            "RUST_STANDARD_LIBRARY.html",
            "RUST_STANDARD_LIBRARY_LICENSES.txt",
            "MUSL_COPYRIGHT.txt",
            "LIBUNWIND_LICENSE.txt",
        ]
    } else if target.contains("windows") {
        &[
            "RUST_STANDARD_LIBRARY.html",
            "RUST_STANDARD_LIBRARY_LICENSES.txt",
            "MICROSOFT_RUNTIME_TERMS.txt",
        ]
    } else {
        &[
            "RUST_STANDARD_LIBRARY.html",
            "RUST_STANDARD_LIBRARY_LICENSES.txt",
        ]
    }
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// An archive for `target` as a release packs it, with the toolchain that is
/// pinned here.
struct Packed {
    work: tempfile::TempDir,
    directory: String,
    file: String,
}

impl Packed {
    fn new(target: &str) -> Self {
        let work = tempfile::tempdir().expect("a directory");
        let (directory, file) = archive::name(target, "1.0.0");
        let command = work.path().join("scaffold");
        fs::write(&command, "a command").expect("written");
        let repository = repository();
        let toolchain = toolchain(&repository).expect("a toolchain");
        let staged = work.path().join(&directory);
        archive::stage(
            &repository,
            &toolchain,
            target,
            &command,
            "licenses",
            &staged,
        )
        .expect("staged");
        Self {
            work,
            directory,
            file,
        }
    }

    fn pack(&self, target: &str) -> Result<(), String> {
        let to = self.work.path().join(&self.file);
        archive::pack(self.work.path(), &self.directory, &to, target)
    }
}

/// Scenario: release: Notices of the toolchain in an archive
#[test]
fn every_archive_holds_the_notices_of_what_its_toolchain_links() {
    for target in TARGETS {
        let packed = Packed::new(target);
        packed.pack(target).expect(target);
        let staged = packed.work.path().join(&packed.directory);
        for name in expected(target) {
            let held = fs::read_to_string(staged.join(name)).expect(name);
            let said = match *name {
                "RUST_STANDARD_LIBRARY.html" => "Copyright notices for The Rust Standard Library",
                "RUST_STANDARD_LIBRARY_LICENSES.txt" => "UNICODE LICENSE V3",
                "MUSL_COPYRIGHT.txt" => "musl as a whole is licensed",
                "MICROSOFT_RUNTIME_TERMS.txt" => "Terms for the Microsoft code in this program",
                _ => "The libunwind library is dual licensed",
            };
            assert!(held.contains(said), "{target}: no `{said}` in {name}");
        }
        if !target.contains("linux") {
            assert!(!staged.join("MUSL_COPYRIGHT.txt").exists(), "{target}");
        }
    }
}

/// Scenario: release: Terms for the Microsoft code
#[test]
fn only_the_windows_archives_hold_the_terms_for_the_microsoft_code() {
    let license = fs::read_to_string(repository().join("LICENSE")).expect("a license");
    let copyright = license
        .lines()
        .find(|line| line.starts_with("Copyright"))
        .expect("a copyright line");
    for target in TARGETS {
        let packed = Packed::new(target);
        let staged = packed.work.path().join(&packed.directory);
        let terms = fs::read_to_string(staged.join("MICROSOFT_RUNTIME_TERMS.txt"));
        if !target.contains("windows") {
            assert!(terms.is_err(), "{target}");
            continue;
        }
        let terms = terms.expect(target);
        let terms = terms.split_whitespace().collect::<Vec<_>>().join(" ");
        for said in [
            copyright,
            "Microsoft C runtime",
            "you agree",
            "require those who receive it to agree to these terms",
            "Microsoft operating system",
            "as is",
        ] {
            assert!(terms.contains(said), "{target}: no `{said}`");
        }
    }
}

/// Scenario: release: Archive without a notice
#[test]
fn packing_fails_when_one_notice_is_missing() {
    for target in TARGETS {
        for name in expected(target) {
            let packed = Packed::new(target);
            let staged = packed.work.path().join(&packed.directory);
            fs::remove_file(staged.join(name)).expect(name);
            let refused = packed.pack(target).expect_err(name);
            assert!(refused.contains(name), "{refused}");
            assert!(refused.contains(target), "{refused}");
        }
    }
}

/// The copies of this repository are those of one toolchain.
#[test]
fn a_new_toolchain_asks_for_its_notices_again() {
    let pinned = fs::read_to_string(repository().join("rust-toolchain.toml")).expect("pinned");
    assert!(
        pinned.contains("channel = \"1.100.1\""),
        "read which musl and libunwind the new toolchain links and replace the copies in \
         xtask/notices, read which licenses its own notices (COPYRIGHT-library.html) name \
         for in-tree files and list them in LICENSES of notices.rs, then change this version"
    );
}
