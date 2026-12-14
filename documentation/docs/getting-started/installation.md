# Installation

!!! note
    The Intelliflo CLI is an unofficial, community project. It is not affiliated with or endorsed by Intelliflo.
    It is not published on crates.io and there are no pre-built binaries; install it with Cargo from source.

## From GitHub with Cargo

```bash
cargo install --git https://github.com/dipankar/intelliflo-cli intelliflo
```

## From a Local Clone

Clone the repository and build:

```bash
git clone https://github.com/dipankar/intelliflo-cli.git
cd intelliflo-cli
cargo install --path crates/intelliflo
```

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

- **Rust 1.75+** - Required to build and install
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

## Next Steps

After installation, proceed to [Configuration](configuration.md) to set up your profiles and credentials.
