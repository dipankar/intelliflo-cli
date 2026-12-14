//! Quotes command handler

use crate::cli::{QuotesAction, QuotesCommand};
use crate::commands::fetch_list;
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: QuotesCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        QuotesAction::List { client_id, options } => {
            let page = fetch_list(&options, |params| async move {
                ctx.client.quotes().list(client_id, params).await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
        }
        QuotesAction::Get {
            client_id,
            quote_id,
        } => {
            let quote = ctx.client.quotes().get(client_id, quote_id).await?;
            output.print_data(&quote)?;
        }
        QuotesAction::Create { client_id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let quote = ctx.client.quotes().create(client_id, request).await?;
            output.print_data(&quote)?;
        }
        QuotesAction::SetStatus {
            client_id,
            quote_id,
            status,
        } => {
            let quote = ctx
                .client
                .quotes()
                .set_status(client_id, quote_id, &status)
                .await?;
            output.print_data(&quote)?;
        }
        QuotesAction::Results {
            client_id,
            quote_id,
        } => {
            let result = ctx
                .client
                .quotes()
                .list_results(client_id, quote_id)
                .await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        QuotesAction::Benefits {
            client_id,
            quote_id,
            result_id,
        } => {
            let result = ctx
                .client
                .quotes()
                .get_result_benefits(client_id, quote_id, result_id)
                .await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
    }
    Ok(())
}
