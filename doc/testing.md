# Testing

Snapshot tests compare a run output with expected files stored in the repository.

## Layout

| Path                         | Content                                                          |
|------------------------------|------------------------------------------------------------------|
| `test_cases/<suite>/<case>/` | One test, named `<suite>/<case>` (e.g. `xtask_lint/all_success`) |
| `tests/<suite>/`             | Suite harness                                                    |
| `tests/common/`              | Snapshot test runner and helpers shared by suite harnesses       |

Case folder names: levels separated by `_`, words inside a level separated by `-`.

## Commands

| Action               | Command                                                                 |
|----------------------|-------------------------------------------------------------------------|
| Run all tests        | `cargo test --locked`                                                   |
| Run one case         | `cargo test --locked --test <suite> -- --exact <suite>/<case>`          |
| Update expected file | Delete it and run `cargo test --locked`, then review the recreated file |

## `xtask_lint` suite

The harness runs the xtask binary with `lint` in a temporary git repository.
Its base commit, on `origin/main` by default, holds the repository files needed by the lints.
Its HEAD commit adds the case input files.

### Case folder name

Format: `<step>_<situation>[_<variant>]` (e.g. `git-diff_failure_base-ref-head`).

- `<step>`: checked lint step (e.g. `git-diff`), or `all`.

### Case folder content

| Entry          | Content                                                                                                            |
|----------------|--------------------------------------------------------------------------------------------------------------------|
| `expected.log` | stdout and stderr, then `exit code: <n>`. Created with the CI linter versions (`.github/actions/install-linters/`) |
| `case.json`    | Optional config                                                                                                    |
| Others         | Input files                                                                                                        |

### `case.json`

All fields are optional.

| Field                     | Content                                                                                                                | Example                |
|---------------------------|------------------------------------------------------------------------------------------------------------------------|------------------------|
| `ambiguous_origin_main`   | Whether to add a local `origin/main` branch on the `origin/main` commit, making `origin/main` ambiguous                | `true`                 |
| `current_dir`             | Folder to run the lints from, relative to the repository root (worktree root with `worktree`), without `..`            | `"subfolder"`          |
| `env`                     | Extra environment variables for the lints                                                                              | `{"BASE_REF": "HEAD"}` |
| `non_executable_commands` | Commands added first in `PATH` as non-executable files (hide host ones with `unavailable_commands`)                    | `["zizmor"]`           |
| `origin_main`             | `origin/main` ref: `base` (base commit, default), `none` (not created) or `unrelated` (commit without common ancestor) | `"none"`               |
| `unavailable_commands`    | Host commands hidden from the lints                                                                                    | `["zizmor"]`           |
| `worktree`                | Whether to run the lints from a linked worktree of the repository                                                      | `true`                 |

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

### Case folder content

| Entry          | Content                                  |
|----------------|------------------------------------------|
| `expected.log` | stdout and stderr, then `exit code: <n>` |
| `case.json`    | Config                                   |

### `case.json`

| Field  | Content                                  | Example             |
|--------|------------------------------------------|---------------------|
| `args` | Required xtask arguments (`[]` for none) | `["lint", "extra"]` |
