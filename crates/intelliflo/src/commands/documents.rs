//! Documents command handler

use crate::cli::{DocumentsAction, DocumentsCommand};
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};
use intelliflo_api::pagination::ListParams;

pub async fn execute(
    cmd: DocumentsCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        DocumentsAction::List { client_id, options } => {
            let params = ListParams::new().top(options.top).skip(options.skip);
            let params = if let Some(f) = options.filter {
                params.filter(f)
            } else {
                params
            };

            let result = ctx.client.documents().list(client_id, params).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        DocumentsAction::Get {
            client_id,
            document_id,
        } => {
            let document = ctx.client.documents().get(client_id, document_id).await?;
            output.print_data(&document)?;
        }
        DocumentsAction::Update {
            client_id,
            document_id,
            data,
        } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let document = ctx
                .client
                .documents()
                .update(client_id, document_id, request)
                .await?;
            output.print_data(&document)?;
        }
        DocumentsAction::Folders => {
            let result = ctx.client.documents().list_folders().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
    }
    Ok(())
}
