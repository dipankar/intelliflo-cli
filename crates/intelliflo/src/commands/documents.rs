//! Documents command handler

use crate::cli::{DocumentsAction, DocumentsCommand};
use crate::commands::fetch_list;
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: DocumentsCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        DocumentsAction::List { client_id, options } => {
            let page = fetch_list(&options, |params| async move {
                ctx.client.documents().list(client_id, params).await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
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
