//! Service cases command handler

use crate::cli::{ServiceCasesAction, ServiceCasesCommand};
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};
use intelliflo_api::pagination::ListParams;

pub async fn execute(
    cmd: ServiceCasesCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        ServiceCasesAction::List { client_id, options } => {
            let params = ListParams::new().top(options.top).skip(options.skip);
            let params = if let Some(f) = options.filter {
                params.filter(f)
            } else {
                params
            };

            let result = ctx.client.servicecases().list(client_id, params).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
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
