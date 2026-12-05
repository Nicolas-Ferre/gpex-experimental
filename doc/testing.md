# Testing

Snapshot tests compare a run output with expected files stored in the repository.

| Path                         | Content                                                     |
|------------------------------|-------------------------------------------------------------|
| `test_cases/<suite>/<case>/` | One test, named `<suite>/<case>` (e.g. `lints/all_success`) |
| `tests/<suite>/`             | Suite harness                                               |
| `tests/common/`              | Shared utilities                                            |

| Action               | Command                                                |
|----------------------|--------------------------------------------------------|
| Run all tests        | `cargo test --locked`                                  |
| Run one case         | `cargo test --test lints -- <name>`                    |
| Update expected file | Delete it, run `cargo test`, review the recreated file |

## `lints` suite

The harness runs `scripts/lint.sh` in a temporary git repository:

| Commit                 | Content                                                             |
|------------------------|---------------------------------------------------------------------|
| Base, on `origin/main` | `scripts/lint.sh`, `.editorconfig`, `tests/lints/base-workflow.yml` |
| HEAD                   | Case input files, overwriting base files                            |

### Case folder name

Format: `<step>_<situation>[_<variant>]`.

- `<step>`: `git-diff`, `editorconfig`, `zizmor` or `all`.
- Words inside a level: separated by `-`.

### Case folder content

| Entry                                 | Content         |
|---------------------------------------|-----------------|
| `expected.log`                        | Expected output |
| `case.json`                           | Optional config |
| Others (except top-level `expected*`) | Input files     |

`expected.log`:

- Interleaved stdout and stderr of `lint.sh`.
- Then an empty line and `exit code: <code>`.
- Base commit SHA replaced by `<BASE_SHA>`.
- Created with the linter versions of `.github/actions/install-linters/` (CI).

`case.json` optional fields:

| Field                  | Content                                   | Example                |
|------------------------|-------------------------------------------|------------------------|
| `env`                  | Extra environment variables for `lint.sh` | `{"BASE_REF": "HEAD"}` |
| `unavailable_commands` | Host commands hidden from `lint.sh`       | `["zizmor"]`           |

Reserved `env` variables: `PATH`, `HOME`, `LC_ALL`, `NO_COLOR`, `GIT_CONFIG_NOSYSTEM`,
`ZIZMOR_OFFLINE`.

### Input files

| Entry                                      | Behavior                                   |
|--------------------------------------------|--------------------------------------------|
| Top-level `dot_<name>`                     | Renamed to `.<name>`                       |
| `.DS_Store`                                | Skipped                                    |
| Ignored by a `dot_gitignore` input         | Untracked                                  |
| Other hidden entries                       | Forbidden                                  |
| Top-level `dot_git`, `dot_.<name>`, `dot_` | Forbidden                                  |
| `action.y[a]ml`, `dependabot.y[a]ml`       | Forbidden (collected by repository zizmor) |
