//! Webhooks command handler

use crate::cli::{WebhooksAction, WebhooksCommand};
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: WebhooksCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        WebhooksAction::List => {
            let result = ctx.client.webhooks().list().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        WebhooksAction::Get { id } => {
            let webhook = ctx.client.webhooks().get(id).await?;
            output.print_data(&webhook)?;
        }
        WebhooksAction::Create(opts) => {
            let data = read_input_data(&opts)?;
            let request = serde_json::from_value(data)?;
            let webhook = ctx.client.webhooks().create(request).await?;
            output.print_data(&webhook)?;
        }
        WebhooksAction::Delete { id } => {
            ctx.client.webhooks().delete(id).await?;
            output.print_success(&format!("Webhook {} deleted successfully", id));
        }
    }
    Ok(())
}
