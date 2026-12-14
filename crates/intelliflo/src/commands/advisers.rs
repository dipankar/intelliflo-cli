//! Advisers command handler

use crate::cli::{AdvisersAction, AdvisersCommand};
use crate::commands::fetch_list;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: AdvisersCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        AdvisersAction::List(opts) => {
            let page = fetch_list(&opts, |params| async move {
                ctx.client.advisers().list(params).await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
        }
        AdvisersAction::Get { id } => {
            let adviser = ctx.client.advisers().get(id).await?;
            output.print_data(&adviser)?;
        }
        AdvisersAction::Exists { id } => {
            let exists = ctx.client.advisers().exists(id).await?;
            output.print_exists(exists);
        }
    }
    Ok(())
}
