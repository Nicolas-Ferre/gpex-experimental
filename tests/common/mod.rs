use std::collections::BTreeMap;
use std::env;
use std::fmt::Display;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use libtest_mimic::{Arguments, Failed, Trial};
use similar::TextDiff;

const CASES_PARENT_FOLDER: &str = "test_cases";
const EXPECTED_FILE_PREFIX: &str = "expected";

/// Runs one test per case folder of `test_cases/<folder>/`.
///
/// The current directory is set to the repository root before running the tests.
/// `run` receives the case folder path relative to the repository root.
/// It returns the actual content of each expected file, keyed by its top-level `expected*` name.
/// A missing expected file is created with its actual content, and fails the test.
pub fn run_snapshot_tests(
    folder: &str,
    run: impl Fn(&Path) -> Result<BTreeMap<String, String>, Failed> + Send + Sync + 'static,
) -> ExitCode {
    let args = Arguments::from_args();
    let root = env!("CARGO_MANIFEST_DIR");
    if let Err(error) = env::set_current_dir(root) {
        eprintln!("{root}: {error}");
        return ExitCode::FAILURE;
    }
    let cases_folder = Path::new(CASES_PARENT_FOLDER).join(folder);
    let names = match case_folder_names(&cases_folder) {
        Ok(names) => names,
        Err(error) => {
            eprintln!("{}: {error}", cases_folder.display());
            return ExitCode::FAILURE;
        }
    };
    let run = Arc::new(run);
    let trials = names
        .into_iter()
        .map(|name| {
            let case_folder = cases_folder.join(&name);
            let run = Arc::clone(&run);
            Trial::test(format!("{folder}/{name}"), move || {
                check_case(&case_folder, &*run)
            })
        })
        .collect();
    libtest_mimic::run(&args, trials).exit_code()
}

/// Whether `name`, relative to a case folder, is a top-level expected file.
pub fn is_expected_file(name: &str) -> bool {
    name.starts_with(EXPECTED_FILE_PREFIX) && !name.contains('/')
}

/// Returns a function prefixing an error with `path`.
pub fn path_error<E: Display>(path: &Path) -> impl Fn(E) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

fn case_folder_names(cases_folder: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(cases_folder)? {
        let entry = entry?;
        let name = entry.file_name();
        if entry.file_type()?.is_dir() && !name.as_encoded_bytes().starts_with(b".") {
            let name = name.into_string().map_err(|name| {
                io::Error::other(format!("invalid case folder name {}", name.display()))
            })?;
            names.push(name);
        }
    }
    names.sort();
    if names.is_empty() {
        return Err(io::Error::other("no test case found"));
    }
    Ok(names)
}

fn check_case(
    case_folder: &Path,
    run: &impl Fn(&Path) -> Result<BTreeMap<String, String>, Failed>,
) -> Result<(), Failed> {
    let folder = case_folder.display();
    let actual_contents = run(case_folder)
        .map_err(|e| format!("{folder}: {}", e.message().unwrap_or("run failed")))?;
    if let Some(name) = actual_contents.keys().find(|name| !is_expected_file(name)) {
        return Err(format!("{folder}: invalid expected file name `{name}`").into());
    }
    let errors: Vec<_> = actual_contents
        .iter()
        .filter_map(|(name, actual)| check_expected_file(&case_folder.join(name), actual).err())
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n\n").into())
    }
}

fn check_expected_file(path: &Path, actual: &str) -> Result<(), String> {
    let path_display = path.display();
    match fs::read_to_string(path) {
        Ok(expected) if expected == actual => Ok(()),
        Ok(expected) => {
            let diff = TextDiff::from_lines(&expected, actual)
                .unified_diff()
                .header("expected", "actual")
                .to_string();
            Err(format!("{path_display}:\n{}", diff.trim_end_matches('\n')))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            fs::write(path, actual).map_err(path_error(path))?;
            Err(format!("{path_display}: created, review it"))
        }
        Err(error) => Err(format!("{path_display}: {error}")),
    }
}
