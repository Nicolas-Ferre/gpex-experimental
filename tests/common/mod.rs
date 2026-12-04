use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use libtest_mimic::{Arguments, Failed, Trial};
use similar::TextDiff;

const CASES_PARENT_FOLDER: &str = "test_cases";
const EXPECTED_FILE_PREFIX: &str = "expected";

/// Runs one test per case folder of `test_cases/<folder>/`.
///
/// `run` receives the case folder path relative to the repository root.
/// It returns the actual content of each expected file, by expected file name.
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

fn case_folder_names(cases_folder: &Path) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(cases_folder).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let is_dir = entry.file_type().map_err(|e| e.to_string())?.is_dir();
        if is_dir && !name.as_encoded_bytes().starts_with(b".") {
            let name = name
                .into_string()
                .map_err(|name| format!("invalid case folder name {}", name.to_string_lossy()))?;
            names.push(name);
        }
    }
    names.sort();
    if names.is_empty() {
        return Err("no test case found".into());
    }
    Ok(names)
}

fn check_case(
    case_folder: &Path,
    run: &impl Fn(&Path) -> Result<BTreeMap<String, String>, Failed>,
) -> Result<(), Failed> {
    let actual_contents = run(case_folder)?;
    if let Some(name) = actual_contents.keys().find(|name| !is_expected_file(name)) {
        let folder = case_folder.display();
        return Err(format!("{folder}: invalid expected file name `{name}`").into());
    }
    let errors: Vec<_> = actual_contents
        .iter()
        .filter_map(|(name, actual)| check_expected_file(&case_folder.join(name), actual))
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n").into())
    }
}

fn is_expected_file(name: &str) -> bool {
    name.starts_with(EXPECTED_FILE_PREFIX) && !name.contains('/')
}

fn check_expected_file(path: &Path, actual: &str) -> Option<String> {
    let path_display = path.display();
    match fs::read_to_string(path) {
        Ok(expected) if expected == actual => None,
        Ok(expected) => {
            let diff = TextDiff::from_lines(&expected, actual)
                .unified_diff()
                .header("expected", "actual")
                .to_string();
            Some(format!("{path_display}:\n{}", diff.trim_end()))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Some(match fs::write(path, actual) {
            Ok(()) => format!("{path_display}: created, review it"),
            Err(error) => format!("{path_display}: {error}"),
        }),
        Err(error) => Some(format!("{path_display}: {error}")),
    }
}
