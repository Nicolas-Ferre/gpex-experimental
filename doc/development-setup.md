# Development setup

## Tools

Run the commands of your OS, then those of `All OS`, from the repository root.

### macOS

```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- --default-toolchain none
. "$HOME/.cargo/env"
rustup toolchain install
brew install editorconfig-checker
```

### Linux (Debian, Ubuntu)

```shell
sudo apt-get update
sudo apt-get install -y build-essential curl
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- --default-toolchain none
. "$HOME/.cargo/env"
rustup toolchain install
curl --proto '=https' --tlsv1.2 -sSfL https://github.com/editorconfig-checker/editorconfig-checker/releases/download/v4.0.2/editorconfig-checker-linux-amd64.tar.gz | sudo tar -C /usr/local/bin -xz editorconfig-checker
```

### Windows

`cargo test` requires Developer Mode or admin rights: `xtask_lint` tests hide linters with
symlinks.

In PowerShell:

```powershell
winget install --exact --id Microsoft.VisualStudio.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install --exact --id Rustlang.Rustup
winget install --exact --id GoLang.Go
```

Then, in a new PowerShell window:

```powershell
rustup toolchain install
go install github.com/editorconfig-checker/editorconfig-checker/v4/cmd/editorconfig-checker@latest
```

### All OS

```shell
cargo install --locked zizmor
```

CI uses the linter versions installed by `.github/actions/install-linters/`.

## RustRover plugins

- [EditorConfig](https://plugins.jetbrains.com/plugin/7294-editorconfig)
