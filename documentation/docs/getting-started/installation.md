# Installation

There are several ways to install the Intelliflo CLI.

## From Crates.io (Recommended)

The easiest way to install is using Cargo:

```bash
cargo install intelliflo
```

This installs the latest version from [crates.io](https://crates.io/crates/intelliflo).

## From Source

Clone the repository and build:

```bash
git clone https://github.com/intelliflo/intelliflo-cli.git
cd intelliflo-cli
cargo install --path crates/intelliflo
```

## From Pre-built Binaries

Download pre-built binaries from the [GitHub Releases](https://github.com/intelliflo/intelliflo-cli/releases) page.

=== "Linux"

    ```bash
    curl -LO https://github.com/intelliflo/intelliflo-cli/releases/latest/download/intelliflo-linux-x86_64.tar.gz
    tar xzf intelliflo-linux-x86_64.tar.gz
    sudo mv intelliflo /usr/local/bin/
    ```

=== "macOS"

    ```bash
    curl -LO https://github.com/intelliflo/intelliflo-cli/releases/latest/download/intelliflo-darwin-x86_64.tar.gz
    tar xzf intelliflo-darwin-x86_64.tar.gz
    sudo mv intelliflo /usr/local/bin/
    ```

=== "Windows"

    Download `intelliflo-windows-x86_64.zip` and add the extracted directory to your PATH.

## Verify Installation

After installation, verify the CLI is working:

```bash
intelliflo --version
```

You should see output like:

```
intelliflo 0.1.0
```

## Requirements

- **Rust 1.75+** - Required for building from source
- **OpenSSL** - Required on Linux for TLS support

### Linux Dependencies

On Debian/Ubuntu:

```bash
sudo apt-get install pkg-config libssl-dev
```

On Fedora/RHEL:

```bash
sudo dnf install openssl-devel
```

## Shell Completions

Generate shell completions for your shell:

=== "Bash"

    ```bash
    intelliflo completions bash > ~/.local/share/bash-completion/completions/intelliflo
    ```

=== "Zsh"

    ```bash
    intelliflo completions zsh > ~/.zfunc/_intelliflo
    ```

=== "Fish"

    ```bash
    intelliflo completions fish > ~/.config/fish/completions/intelliflo.fish
    ```

## Next Steps

After installation, proceed to [Configuration](configuration.md) to set up your profiles and credentials.
