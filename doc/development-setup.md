# Development setup

## Tools (macOS)

Run from the repository root:

```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- --default-toolchain none
. "$HOME/.cargo/env"
rustup toolchain install
brew install editorconfig-checker
brew install zizmor
```

CI uses the linter versions installed by `.github/actions/install-linters/`.

## RustRover plugins

- [EditorConfig](https://plugins.jetbrains.com/plugin/7294-editorconfig)
