//! Leads command handler

use crate::cli::{LeadsAction, LeadsCommand};
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};
use intelliflo_api::pagination::ListParams;

pub async fn execute(
    cmd: LeadsCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        LeadsAction::List(opts) => {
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

            let result = ctx.client.leads().list(params).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        LeadsAction::Get { id } => {
            let lead = ctx.client.leads().get(id).await?;
            output.print_data(&lead)?;
        }
        LeadsAction::Exists { id } => {
            let exists = ctx.client.leads().exists(id).await?;
            output.print_exists(exists);
        }
        LeadsAction::Create(opts) => {
            let data = read_input_data(&opts)?;
            let request = serde_json::from_value(data)?;
            let lead = ctx.client.leads().create(request).await?;
            output.print_data(&lead)?;
        }
        LeadsAction::Update { id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let lead = ctx.client.leads().update(id, request).await?;
            output.print_data(&lead)?;
        }
        LeadsAction::Delete { id, force: _ } => {
            ctx.client.leads().delete(id).await?;
            output.print_success(&format!("Lead {} deleted successfully", id));
        }
        LeadsAction::Opportunities { lead_id } => {
            let result = ctx.client.leads().list_opportunities(lead_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
    }
    Ok(())
}
