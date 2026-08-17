//! Advisers command handler

use crate::cli::{AdvisersAction, AdvisersCommand};
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};
use intelliflo_api::pagination::ListParams;

pub async fn execute(
    cmd: AdvisersCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        AdvisersAction::List(opts) => {
            let params = ListParams::new().top(opts.top).skip(opts.skip);
            let params = if let Some(f) = opts.filter {
                params.filter(f)
            } else {
                params
            };
            let params = if let Some(o) = opts.order_by {
                params.order_by(o)
            } else {
                params
            };

            let result = ctx.client.advisers().list(params).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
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
