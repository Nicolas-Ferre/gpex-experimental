# Repository guidelines

The project contains a compiler and runner CLI for GPEx, a custom programming language that runs
entirely on the GPU side.

## Repository structure

Here are relevant folders and files:

```text
.
├── .cargo/                      # `cargo xtask` alias
├── README.md
├── .editorconfig
├── .github/actions/             # Reusable composite actions
├── .github/workflows/           # GitHub Actions workflows
├── doc/                         # Repository documentation
│   ├── architecture/            # Module coupling diagrams
│   └── testing.md               # Snapshot tests
├── test_cases/                  # Snapshot test cases
├── tests/                       # Snapshot test harnesses
└── xtask/                       # `cargo xtask` development tasks CLI
```

## Rules

- Some of the `gh` commands are interactive, so use `--json` when possible.
- Run the following configured checks from the repository root and make them pass before
  finishing any change task:
    - `cargo xtask lint`
    - `cargo fmt --check`
    - `cargo clippy --all-targets --locked -- -D warnings`
    - `cargo test --locked`

## Conventions

### Writing

These conventions apply to any documentation, comment or answer:

- Be as concise as possible.
- Be straight to the point.
- Be readable and easily understandable by a human.
- Be clear for anyone that has not checked repository content and code.
- Do not duplicate information.
- Keep sentences short: split a sentence chaining more than two comma-separated clauses (list
  items excepted).
- Add code comments only when strictly required: document the "why" and details the code cannot
  show, never "what" the code is doing. Favor code readability improvements over adding a
  comment. Public interfaces such as libraries are excepted.

### Changes

- Always implement the simplest possible solution, don't over-engineer.
- Follow existing coding style and naming in the repository.
- Apply the Single Responsibility Principle.
- Add or update tests covering every new or changed behavior, including edge cases.
- Update the documentation impacted by the change.

### Git

- Branch names start with the GitHub issue ID of the change, if any (e.g. `77-foo`): the branch
  issue. Otherwise, they do not start with a number.
- A detached HEAD or a branch without an issue ID prefix has no branch issue.
- A branch covers the whole branch issue or a sub-part of it.

### Rust

- Put a module with submodules in `<module>/mod.rs`, not in `<module>.rs` next to a `<module>/`
  folder.
- Organize modules so that dependencies between them are as acyclic as possible.
- Qualify calls to functions of other modules with their parent module.
- Do not qualify type references with their parent module.
- Do not repeat the parent module or type name in a function/method name.
- Prefer slices (`&[T]`) over fixed-size arrays for `const` and `static` lists, unless their length
  matters.
- Use the most restrictive visibility that compiles (private, then `pub(super)`, then `pub(crate)`,
  then `pub`).
- Keep files under 200 lines of code.
- Keep functions under 25 lines of code.
- Do not both modify a `&mut` parameter and return a value in a function, unless the value is a
  `Result<(), E>`.
- Do not return tuples from functions, even nested (e.g. `Vec<(A, B)>`): return a struct with named
  fields instead.
- Keep fallible items as `Result` until they are reported, instead of splitting successes and
  failures into separate collections.
- Separate functions that load data from functions that check it, so loaded data stays reusable.

### Test cases

- Follow `doc/testing.md`.
- Separate case folder name levels with `_`, and words inside a level with `-`.
- Give every variant of a case folder name a suffix (e.g. `architecture_failure_not-folder`, no
  `architecture_failure`).
- Name input files after their role in the test (e.g. `wrong-extension.txt`), not with placeholders
  (e.g. `foo.md`).
- Keep few entries at the case folder root: group related input folders in a parent folder (e.g.
  `src/` for Rust modules), unless the test requires another location.
- Name hidden input entries `dot_<name>`.
- Do not add `action.y[a]ml` or `dependabot.y[a]ml` input files: this repository's own zizmor run
  would collect them.

### EditorConfig

- Merge `.editorconfig` sections with the same values into one brace pattern (e.g. `[*.{a,b}]`),
  when no file's properties change.

### GitHub Actions

- Keep the top-level `name` and `description` of actions and workflows generic: state their
  purpose, not details that change with their content (e.g. "Install linters" instead of
  listing each installed tool).
