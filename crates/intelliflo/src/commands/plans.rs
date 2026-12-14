//! Plans command handler

use crate::cli::{PlansAction, PlansCommand};
use crate::commands::fetch_list;
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: PlansCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        PlansAction::List { client_id, options } => {
            let page = fetch_list(&options, |params| async move {
                ctx.client.plans().list_for_client(client_id, params).await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
        }
        PlansAction::Get { client_id, plan_id } => {
            let plan = ctx
                .client
                .plans()
                .get_for_client(client_id, plan_id)
                .await?;
            output.print_data(&plan)?;
        }
        PlansAction::Exists { client_id, plan_id } => {
            let exists = ctx
                .client
                .plans()
                .exists_for_client(client_id, plan_id)
                .await?;
            output.print_exists(exists);
        }
        PlansAction::Create { client_id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let plan = ctx.client.plans().create(client_id, request).await?;
            output.print_data(&plan)?;
        }
        PlansAction::Update {
            client_id,
            plan_id,
            data,
            patch,
        } => {
            let input = read_input_data(&data)?;
            let plan = if patch {
                ctx.client.plans().patch(client_id, plan_id, input).await?
            } else {
                let request = serde_json::from_value(input)?;
                ctx.client
                    .plans()
                    .update(client_id, plan_id, request)
                    .await?
            };
            output.print_data(&plan)?;
        }
        PlansAction::Delete {
            client_id,
            plan_id,
            force: _,
        } => {
            ctx.client.plans().delete(client_id, plan_id).await?;
            output.print_success(&format!("Plan {} deleted successfully", plan_id));
        }
        PlansAction::Holdings { client_id, plan_id } => {
            let result = ctx.client.plans().list_holdings(client_id, plan_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        PlansAction::Contributions { client_id, plan_id } => {
            let result = ctx
                .client
                .plans()
                .list_contributions(client_id, plan_id)
                .await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        PlansAction::Withdrawals { client_id, plan_id } => {
            let result = ctx
                .client
                .plans()
                .list_withdrawals(client_id, plan_id)
                .await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        PlansAction::Valuations { client_id, plan_id } => {
            let result = ctx
                .client
                .plans()
                .list_valuations(client_id, plan_id)
                .await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        PlansAction::Beneficiaries { client_id, plan_id } => {
            let result = ctx
                .client
                .plans()
                .list_beneficiaries(client_id, plan_id)
                .await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        PlansAction::Charges { client_id, plan_id } => {
            let result = ctx.client.plans().list_charges(client_id, plan_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        PlansAction::Transactions { client_id, plan_id } => {
            let result = ctx
                .client
                .plans()
                .list_transactions(client_id, plan_id)
                .await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        PlansAction::Fees { client_id, plan_id } => {
            let result = ctx.client.plans().list_fees(client_id, plan_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
    }
    Ok(())
}
