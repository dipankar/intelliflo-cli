//! Fees command handler

use crate::cli::{FeesAction, FeesCommand};
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};
use intelliflo_api::pagination::ListParams;

pub async fn execute(cmd: FeesCommand, ctx: &Context, output: &dyn Output) -> Result<(), CliError> {
    match cmd.action {
        FeesAction::ListClient { client_id, options } => {
            let params = ListParams::new().top(options.top).skip(options.skip);
            let params = if let Some(f) = options.filter {
                params.filter(f)
            } else {
                params
            };

            let result = ctx.client.fees().list_for_client(client_id, params).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        FeesAction::GetClient { client_id, fee_id } => {
            let fee = ctx.client.fees().get_for_client(client_id, fee_id).await?;
            output.print_data(&fee)?;
        }
        FeesAction::CreateClient { client_id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let fee = ctx
                .client
                .fees()
                .create_for_client(client_id, request)
                .await?;
            output.print_data(&fee)?;
        }
        FeesAction::UpdateClient {
            client_id,
            fee_id,
            data,
        } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let fee = ctx
                .client
                .fees()
                .update_for_client(client_id, fee_id, request)
                .await?;
            output.print_data(&fee)?;
        }
        FeesAction::ListPlan { client_id, plan_id } => {
            let result = ctx.client.fees().list_for_plan(client_id, plan_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        FeesAction::LinkPlan {
            client_id,
            plan_id,
            fee_id,
        } => {
            let fee = ctx
                .client
                .fees()
                .link_to_plan(client_id, plan_id, fee_id)
                .await?;
            output.print_data(&fee)?;
        }
        FeesAction::UnlinkPlan {
            client_id,
            plan_id,
            fee_id,
        } => {
            ctx.client
                .fees()
                .unlink_from_plan(client_id, plan_id, fee_id)
                .await?;
            output.print_success("Fee unlinked from plan successfully");
        }
    }
    Ok(())
}
