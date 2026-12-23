//! Spike port renderer: `ports-email-spike <schema.toml> <out-dir>` writes the
//! rendered port of every language under `<out-dir>/<language>/`.

mod golang;
mod java;
mod python;
mod rust;
mod schema;
mod typescript;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use schema::{Expect, Schema};

/// Error kinds the contract cases expect, in schema order.
pub fn contract_errors(schema: &Schema) -> Vec<String> {
    let used: BTreeSet<&str> = schema
        .contract
        .iter()
        .filter_map(|case| match &case.expect {
            Expect::Error { error, .. } => Some(error.as_str()),
            Expect::Outcome(_) => None,
        })
        .collect();
    schema
        .errors
        .iter()
        .filter(|e| used.contains(e.name.as_str()))
        .map(|e| e.name.clone())
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [schema_path, out] = args.as_slice() else {
        eprintln!("usage: ports-email-spike <schema.toml> <out-dir>");
        std::process::exit(2);
    };
    let schema: Schema =
        toml::from_str(&fs::read_to_string(schema_path).expect("schema file")).expect("schema");
    let languages: [(&str, fn(&Schema) -> Vec<(String, String)>); 5] = [
        ("typescript", typescript::render),
        ("go", golang::render),
        ("rust", rust::render),
        ("java", java::render),
        ("python", python::render),
    ];
    for (language, render) in languages {
        for (path, content) in render(&schema) {
            let target = Path::new(out).join(language).join(path);
            fs::create_dir_all(target.parent().expect("parent")).expect("create directory");
            fs::write(&target, content).expect("write");
            println!("{}", target.display());
        }
    }
}
