//! Intelliflo CLI - Agent-focused CRM command line interface
//!
//! This CLI is designed to be called by AI agents/LLMs with comprehensive
//! help documentation and JSON output support.
//!
//! Contract: results go to stdout; logs and errors go to stderr. Errors are a
//! single-line JSON object in JSON mode. Exit codes: 0 ok, 1 general/API
//! error, 2 usage, 3 auth/config, 4 not found, 5 rate limited, 6 network.

mod cli;
mod commands;
mod context;
mod error;
mod output;

use clap::{CommandFactory, Parser};
use cli::Cli;
use context::{Context, GlobalOptions};
use error::CliError;
use intelliflo_api::ApiError;
use output::OutputFormat;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => return usage_error(e),
    };

    init_tracing(cli.verbose);
    let format = resolve_format(cli.format);
    let output = output::create_output(format);

    match run(cli, &*output).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(CliError::Api(ApiError::DryRun(request))) => {
            // Dry run is a successful outcome: show what would have been sent.
            let result = output.print(&serde_json::json!({
                "dry_run": true,
                "request": request,
            }));
            match result {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => fail(&*output, CliError::Output(e)),
            }
        }
        Err(e) => fail(&*output, e),
    }
}

fn fail(output: &dyn output::Output, e: CliError) -> ExitCode {
    output.print_error(&e.to_json());
    ExitCode::from(e.exit_code() as u8)
}

/// Handle a clap parse failure: help/version go to stdout with exit 0;
/// real usage errors become a JSON error (or clap's text in table mode) with
/// exit code 2.
fn usage_error(e: clap::Error) -> ExitCode {
    use clap::error::ErrorKind;
    match e.kind() {
        ErrorKind::DisplayHelp
        | ErrorKind::DisplayVersion
        | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
            let _ = e.print();
            return if e.kind() == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand {
                ExitCode::from(intelliflo_api::exit_code::USAGE as u8)
            } else {
                ExitCode::SUCCESS
            };
        }
        _ => {}
    }
    if wants_table_from_args() {
        let _ = e.print();
    } else {
        let message = e
            .render()
            .to_string()
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("invalid arguments")
            .trim_start_matches("error: ")
            .to_string();
        let err = CliError::Usage(message);
        output::create_output(OutputFormat::Json).print_error(&err.to_json());
    }
    ExitCode::from(intelliflo_api::exit_code::USAGE as u8)
}

/// Best-effort format detection when argument parsing failed.
fn wants_table_from_args() -> bool {
    let args: Vec<String> = std::env::args().collect();
    let from_args = args
        .windows(2)
        .any(|w| w[0] == "--format" && w[1] == "table")
        || args.iter().any(|a| a == "--format=table");
    from_args || std::env::var("INTELLIFLO_FORMAT").is_ok_and(|v| v.eq_ignore_ascii_case("table"))
}

/// `--format` / `INTELLIFLO_FORMAT`, else `default_format` from config, else JSON.
fn resolve_format(flag: Option<OutputFormat>) -> OutputFormat {
    use clap::ValueEnum;
    flag.or_else(|| {
        let config = intelliflo_config::Config::load().ok()?;
        OutputFormat::from_str(config.default_format.as_deref()?, true).ok()
    })
    .unwrap_or_default()
}

fn init_tracing(verbose: bool) {
    // RUST_LOG wins; otherwise warnings, or debug for our crates with --verbose.
    let default = if verbose {
        "warn,intelliflo=debug,intelliflo_api=debug,intelliflo_config=debug"
    } else {
        "warn"
    };
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(default));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_target(false)
        .init();
}

async fn run(cli: Cli, output: &dyn output::Output) -> Result<(), CliError> {
    let globals = GlobalOptions {
        profile: cli.profile.clone(),
        region: cli.region.as_ref().map(|r| r.to_lowercase()),
        dry_run: cli.dry_run,
        timeout_secs: cli.timeout,
        max_retries: cli.max_retries,
    };

    // Commands that don't need an API client
    match cli.command {
        cli::Commands::Config(cmd) => {
            return commands::config::execute(cmd, &globals, output).await;
        }
        cli::Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            clap_complete::generate(shell, &mut cmd, "intelliflo", &mut std::io::stdout());
            return Ok(());
        }
        _ => {}
    }

    let ctx = Context::new(&globals).await?;

    match cli.command {
        cli::Commands::Clients(cmd) => commands::clients::execute(cmd, &ctx, output).await,
        cli::Commands::Leads(cmd) => commands::leads::execute(cmd, &ctx, output).await,
        cli::Commands::Advisers(cmd) => commands::advisers::execute(cmd, &ctx, output).await,
        cli::Commands::Plans(cmd) => commands::plans::execute(cmd, &ctx, output).await,
        cli::Commands::Assets(cmd) => commands::assets::execute(cmd, &ctx, output).await,
        cli::Commands::Funds(cmd) => commands::funds::execute(cmd, &ctx, output).await,
        cli::Commands::Opportunities(cmd) => {
            commands::opportunities::execute(cmd, &ctx, output).await
        }
        cli::Commands::ServiceCases(cmd) => {
            commands::servicecases::execute(cmd, &ctx, output).await
        }
        cli::Commands::Quotes(cmd) => commands::quotes::execute(cmd, &ctx, output).await,
        cli::Commands::Documents(cmd) => commands::documents::execute(cmd, &ctx, output).await,
        cli::Commands::Fees(cmd) => commands::fees::execute(cmd, &ctx, output).await,
        cli::Commands::Webhooks(cmd) => commands::webhooks::execute(cmd, &ctx, output).await,
        cli::Commands::Tenants(cmd) => commands::tenants::execute(cmd, &ctx, output).await,
        cli::Commands::Config(_) | cli::Commands::Completions { .. } => unreachable!(),
    }
}
