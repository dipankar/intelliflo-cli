//! Opportunities command handler

use crate::cli::{OpportunitiesAction, OpportunitiesCommand};
use crate::commands::fetch_list;
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: OpportunitiesCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        OpportunitiesAction::ListClient { client_id, options } => {
            let page = fetch_list(&options, |params| async move {
                ctx.client
                    .opportunities()
                    .list_for_client(client_id, params)
                    .await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
        }
        OpportunitiesAction::ListLead { lead_id, options } => {
            let page = fetch_list(&options, |params| async move {
                ctx.client
                    .opportunities()
                    .list_for_lead(lead_id, params)
                    .await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
        }
        OpportunitiesAction::GetClient {
            client_id,
            opportunity_id,
        } => {
            let opportunity = ctx
                .client
                .opportunities()
                .get_for_client(client_id, opportunity_id)
                .await?;
            output.print_data(&opportunity)?;
        }
        OpportunitiesAction::CreateClient { client_id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let opportunity = ctx
                .client
                .opportunities()
                .create_for_client(client_id, request)
                .await?;
            output.print_data(&opportunity)?;
        }
        OpportunitiesAction::Types => {
            let result = ctx.client.opportunities().list_types().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        OpportunitiesAction::Statuses => {
            let result = ctx.client.opportunities().list_statuses().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        OpportunitiesAction::Campaigns => {
            let result = ctx.client.opportunities().list_campaigns().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        OpportunitiesAction::CampaignTypes => {
            let result = ctx.client.opportunities().list_campaign_types().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        OpportunitiesAction::CampaignChannels => {
            let result = ctx.client.opportunities().list_campaign_channels().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        OpportunitiesAction::Propositions => {
            let result = ctx.client.opportunities().list_propositions().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
    }
    Ok(())
}
