# Testing

Snapshot tests compare a run output with expected files stored in the repository.

## Layout

| Path                         | Content                                                     |
|------------------------------|-------------------------------------------------------------|
| `test_cases/<suite>/<case>/` | One test, named `<suite>/<case>` (e.g. `lints/all_success`) |
| `tests/<suite>/`             | Suite harness                                               |
| `tests/common/`              | Shared utilities                                            |

## Commands

| Action               | Command                                                |
|----------------------|--------------------------------------------------------|
| Run all tests        | `cargo test --locked`                                  |
| Run one case         | `cargo test --test <suite> -- <case>`                  |
| Update expected file | Delete it, run `cargo test`, review the recreated file |

## `lints` suite

The harness runs `scripts/lint.sh` in a temporary git repository.

### Repository

| Commit                 | Content                                                   |
|------------------------|-----------------------------------------------------------|
| Base, on `origin/main` | Repository files needed by `lint.sh` (see `tests/lints/`) |
| HEAD                   | Case input files, overwriting base files                  |

### Case folder name

Format: `<step>_<situation>[_<variant>]`.

- `<step>`: checked `lint.sh` step (e.g. `git-diff`), or `all`.
- Words inside a level: separated by `-`.

### Case folder content

| Entry                                 | Content         |
|---------------------------------------|-----------------|
| `expected.log`                        | Expected output |
| `case.json`                           | Optional config |
| Others (except top-level `expected*`) | Input files     |

### `expected.log`

- Interleaved stdout and stderr of `lint.sh`.
- Then an empty line and `exit code: <code>`.
- Base commit SHA replaced by `<BASE_SHA>`.
- Created with the linter versions of `.github/actions/install-linters/` (CI).

### `case.json`

All fields are optional.

| Field                  | Content                                   | Example                |
|------------------------|-------------------------------------------|------------------------|
| `env`                  | Extra environment variables for `lint.sh` | `{"BASE_REF": "HEAD"}` |
| `unavailable_commands` | Host commands hidden from `lint.sh`       | `["zizmor"]`           |

Variables already set by the harness are reserved: the test fails if `env` sets one.

### Input files

| Entry                                      | Behavior                                   |
|--------------------------------------------|--------------------------------------------|
| Top-level `dot_<name>`                     | Renamed to `.<name>`                       |
| `.DS_Store`                                | Skipped                                    |
| Ignored by a `dot_gitignore` input         | Untracked                                  |
| Other hidden entries                       | Forbidden                                  |
| Top-level `dot_git`, `dot_.<name>`, `dot_` | Forbidden                                  |
| `action.y[a]ml`, `dependabot.y[a]ml`       | Forbidden (collected by repository zizmor) |
