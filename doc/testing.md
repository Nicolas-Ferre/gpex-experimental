# Testing

Snapshot tests compare a run output with expected files stored in the repository.

## Layout

| Path                         | Content                                                     |
|------------------------------|-------------------------------------------------------------|
| `test_cases/<suite>/<case>/` | One test, named `<suite>/<case>` (e.g. `lints/all_success`) |
| `tests/<suite>/`             | Suite harness                                               |
| `tests/common/`              | Snapshot test runner and helpers shared by suite harnesses  |

## Commands

| Action               | Command                                                                 |
|----------------------|-------------------------------------------------------------------------|
| Run all tests        | `cargo test --locked`                                                   |
| Run one case         | `cargo test --locked --test <suite> -- --exact <suite>/<case>`          |
| Update expected file | Delete it and run `cargo test --locked`, then review the recreated file |

## `lints` suite

The harness runs `scripts/lint.sh` in a temporary git repository.
Its base commit, on `origin/main`, holds the repository files needed by `lint.sh`.
Its HEAD commit adds the case input files.

### Case folder name

Format: `<step>_<situation>[_<variant>]` (e.g. `git-diff_failure_base-ref-head`).

- `<step>`: checked `lint.sh` step (e.g. `git-diff`), or `all`.
- Levels: separated by `_`. Words inside a level: separated by `-`.

### Case folder content

| Entry          | Content                                                                                                                                       |
|----------------|-----------------------------------------------------------------------------------------------------------------------------------------------|
| `expected.log` | stdout and stderr (base SHA as `<BASE_SHA>`), then `exit code: <n>`. Created with the CI linter versions (`.github/actions/install-linters/`) |
| `case.json`    | Optional config                                                                                                                               |
| Others         | Input files                                                                                                                                   |

### `case.json`

All fields are optional.

| Field                  | Content                                   | Example                |
|------------------------|-------------------------------------------|------------------------|
| `env`                  | Extra environment variables for `lint.sh` | `{"BASE_REF": "HEAD"}` |
| `unavailable_commands` | Host commands hidden from `lint.sh`       | `["zizmor"]`           |

### Input files

- Name hidden entries `dot_<name>` at top level: they are renamed to `.<name>`.
- Do not add `action.y[a]ml` or `dependabot.y[a]ml` files: this repository's own zizmor run
  would collect them.

## `xtask` suite

The harness runs the xtask binary in an empty temporary folder, with an empty `PATH`.

### Case folder name

Format: `<subcommand>_<situation>` (e.g. `lint_failure`).

- `<subcommand>`: given xtask subcommand, `none` when absent, or `unknown` when not an xtask
  subcommand.
- Levels: separated by `_`. Words inside a level: separated by `-`.

### Case folder content

| Entry          | Content                                                                                                 |
|----------------|---------------------------------------------------------------------------------------------------------|
| `expected.log` | stdout and stderr, then `exit code: <n>`                                                                |
| `case.json`    | Config, with only a required `args` field: xtask arguments (e.g. `["lint", "extra"]`, or `[]` for none) |
