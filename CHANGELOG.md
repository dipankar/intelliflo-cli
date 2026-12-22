# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

No version has been tagged yet. The current state of the project:

### Added

- `intelliflo` command-line tool with 14 command groups: `advisers`, `assets`, `clients`, `config`, `documents`, `fees`, `funds`, `leads`, `opportunities`, `plans`, `quotes`, `servicecases`, `tenants` and `webhooks`.
- JSON output by default, human-readable tables on request, structured errors and distinct exit codes.
- UK and US API regions, and named profiles for different environments and tenants.
- OAuth2 client-credentials authentication with automatic token refresh.
- OData filtering and paging (`--filter`, `--order-by`, `--top`, `--skip`), plus `--all` and `--limit` to follow pages.
- Timeouts and retries with backoff on 429/502/503/504 and connection errors, honouring `Retry-After`.
- `--dry-run` previews of create, update and delete requests, with secrets redacted.
- Shell completions via `intelliflo completions <shell>`.
- Standalone `intelliflo-api` client crate and `intelliflo-config` configuration crate.

[Unreleased]: https://github.com/dipankar/intelliflo-cli/commits/main
