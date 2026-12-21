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

## Rules

- Read and follow `doc/conventions/writing.md` before any documentation, comment or answer, and
  all `doc/conventions/` files before any change.
- Some of the `gh` commands are interactive, so use `--json` when possible.
- Run the following configured checks from the repository root and make them pass before
  finishing any change task:
    - `cargo xtask lint`
    - `cargo fmt --check`
    - `cargo clippy --all-targets --locked -- -D warnings`
    - `cargo test --locked`
