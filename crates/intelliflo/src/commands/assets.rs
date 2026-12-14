//! Assets command handler

use crate::cli::{AssetsAction, AssetsCommand};
use crate::commands::fetch_list;
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: AssetsCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        AssetsAction::List { client_id, options } => {
            let page = fetch_list(&options, |params| async move {
                ctx.client.assets().list(client_id, params).await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
        }
        AssetsAction::Get {
            client_id,
            asset_id,
        } => {
            let asset = ctx.client.assets().get(client_id, asset_id).await?;
            output.print_data(&asset)?;
        }
        AssetsAction::Create { client_id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let asset = ctx.client.assets().create(client_id, request).await?;
            output.print_data(&asset)?;
        }
        AssetsAction::Update {
            client_id,
            asset_id,
            data,
        } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let asset = ctx
                .client
                .assets()
                .update(client_id, asset_id, request)
                .await?;
            output.print_data(&asset)?;
        }
        AssetsAction::Delete {
            client_id,
            asset_id,
        } => {
            ctx.client.assets().delete(client_id, asset_id).await?;
            output.print_success(&format!("Asset {} deleted successfully", asset_id));
        }
        AssetsAction::Valuations {
            client_id,
            asset_id,
        } => {
            let result = ctx
                .client
                .assets()
                .list_valuations(client_id, asset_id)
                .await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
    }
    Ok(())
}
