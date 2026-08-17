//! Intelliflo CLI - Agent-focused CRM command line interface
//!
//! This CLI is designed to be called by AI agents/LLMs with comprehensive
//! help documentation and JSON output support.

mod cli;
mod commands;
mod context;
mod error;
mod output;

use clap::Parser;
use cli::Cli;
use context::Context;
use error::CliError;
use output::OutputFormat;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::WARN.into()),
        )
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();

    match run(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let output = output::create_output(OutputFormat::Json);
            output.print_error(&e.to_json());
            ExitCode::from(e.exit_code() as u8)
        }
    }
}

async fn run(cli: Cli) -> Result<(), CliError> {
    let output_format = cli.format;
    let output = output::create_output(output_format);

    // Handle config command separately (doesn't need API client)
    if let cli::Commands::Config(cmd) = cli.command {
        return commands::config::execute(cmd, &*output).await;
    }

    // Build context with API client
    let ctx = Context::new(
        cli.profile.as_deref(),
        cli.region.as_deref(),
        cli.format,
    )
    .await?;

    match cli.command {
        cli::Commands::Clients(cmd) => commands::clients::execute(cmd, &ctx, &*output).await,
        cli::Commands::Leads(cmd) => commands::leads::execute(cmd, &ctx, &*output).await,
        cli::Commands::Advisers(cmd) => commands::advisers::execute(cmd, &ctx, &*output).await,
        cli::Commands::Plans(cmd) => commands::plans::execute(cmd, &ctx, &*output).await,
        cli::Commands::Assets(cmd) => commands::assets::execute(cmd, &ctx, &*output).await,
        cli::Commands::Funds(cmd) => commands::funds::execute(cmd, &ctx, &*output).await,
        cli::Commands::Opportunities(cmd) => {
            commands::opportunities::execute(cmd, &ctx, &*output).await
        }
        cli::Commands::ServiceCases(cmd) => {
            commands::servicecases::execute(cmd, &ctx, &*output).await
        }
        cli::Commands::Quotes(cmd) => commands::quotes::execute(cmd, &ctx, &*output).await,
        cli::Commands::Documents(cmd) => commands::documents::execute(cmd, &ctx, &*output).await,
        cli::Commands::Fees(cmd) => commands::fees::execute(cmd, &ctx, &*output).await,
        cli::Commands::Webhooks(cmd) => commands::webhooks::execute(cmd, &ctx, &*output).await,
        cli::Commands::Tenants(cmd) => commands::tenants::execute(cmd, &ctx, &*output).await,
        cli::Commands::Config(_) => unreachable!(),
    }
}
