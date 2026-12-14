//! Funds command handler

use crate::cli::{FundsAction, FundsCommand};
use crate::commands::fetch_list;
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: FundsCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        FundsAction::List(opts) => {
            let page = fetch_list(&opts, |params| async move {
                ctx.client.funds().list(params).await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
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
            let page = fetch_list(&opts, |params| async move {
                ctx.client.funds().list_product_providers(params).await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
        }
    }
    Ok(())
}
