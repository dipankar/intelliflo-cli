//! Service cases command handler

use crate::cli::{ServiceCasesAction, ServiceCasesCommand};
use crate::commands::fetch_list;
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: ServiceCasesCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        ServiceCasesAction::List { client_id, options } => {
            let page = fetch_list(&options, |params| async move {
                ctx.client.servicecases().list(client_id, params).await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
        }
        ServiceCasesAction::Get { client_id, case_id } => {
            let case = ctx.client.servicecases().get(client_id, case_id).await?;
            output.print_data(&case)?;
        }
        ServiceCasesAction::Create { client_id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let case = ctx.client.servicecases().create(client_id, request).await?;
            output.print_data(&case)?;
        }
        ServiceCasesAction::Update {
            client_id,
            case_id,
            data,
        } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let case = ctx
                .client
                .servicecases()
                .update(client_id, case_id, request)
                .await?;
            output.print_data(&case)?;
        }
    }
    Ok(())
}
