//! Funds command handler

use crate::cli::{FundsAction, FundsCommand};
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};
use intelliflo_api::pagination::ListParams;

pub async fn execute(
    cmd: FundsCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        FundsAction::List(opts) => {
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

            let result = ctx.client.funds().list(params).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        FundsAction::Get { id } => {
            let fund = ctx.client.funds().get(id).await?;
            output.print_data(&fund)?;
        }
        FundsAction::Create(opts) => {
            let data = read_input_data(&opts)?;
            let request = serde_json::from_value(data)?;
            let fund = ctx.client.funds().create(request).await?;
            output.print_data(&fund)?;
        }
        FundsAction::Update { id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let fund = ctx.client.funds().update(id, request).await?;
            output.print_data(&fund)?;
        }
        FundsAction::Sectors => {
            let result = ctx.client.funds().list_sectors().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        FundsAction::Providers => {
            let result = ctx.client.funds().list_providers().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        FundsAction::ProductProviders(opts) => {
            let params = ListParams::new().top(opts.top).skip(opts.skip);
            let result = ctx.client.funds().list_product_providers(params).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
    }
    Ok(())
}
