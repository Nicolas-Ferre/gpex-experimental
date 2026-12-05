# Development setup

This file describes the recommended development environment setup.

## Tools (macOS)

```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup toolchain install
brew install editorconfig-checker
brew install zizmor
```

CI uses the linter versions installed by `.github/actions/install-linters/`.

## RustRover plugins

- [EditorConfig](https://plugins.jetbrains.com/plugin/7294-editorconfig)
