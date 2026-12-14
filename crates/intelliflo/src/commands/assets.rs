//! Assets command handler

use crate::cli::{AssetsAction, AssetsCommand};
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};
use intelliflo_api::pagination::ListParams;

pub async fn execute(
    cmd: AssetsCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        AssetsAction::List { client_id, options } => {
            let params = ListParams::new().top(options.top).skip(options.skip);
            let params = if let Some(f) = options.filter {
                params.filter(f)
            } else {
                params
            };
            let params = if let Some(o) = options.order_by {
                params.order_by(o)
            } else {
                params
            };

            let result = ctx.client.assets().list(client_id, params).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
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
