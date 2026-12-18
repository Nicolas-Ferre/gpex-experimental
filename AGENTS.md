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
│   ├── conventions/             # Repository conventions
│   └── testing.md               # Snapshot tests
├── test_cases/                  # Snapshot test cases
├── tests/                       # Snapshot test harnesses
└── xtask/                       # `cargo xtask` development tasks CLI
```

## Writing style

Any documentation, comment or answer you write must follow these rules:

- Be as concise as possible.
- Be straight to the point.
- Be readable and easily understandable by a human.
- Be clear for anyone that has not checked repository content and code.
- Do not duplicate information.
- Keep sentences short: split a sentence chaining more than two comma-separated clauses (list
  items excepted).

## Misc

- Follow `doc/testing.md` and `doc/conventions/test-cases.md` for snapshot tests.
- Some of the `gh` commands are interactive, so use `--json` when possible.
- Run the following configured checks from the repository root before finishing any change task:
    - `cargo xtask lint`
    - `cargo fmt --check`
    - `cargo clippy --all-targets --locked -- -D warnings`
    - `cargo test --locked`
