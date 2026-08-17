//! Tenants command handler

use crate::cli::{TenantsAction, TenantsCommand};
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: TenantsCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        TenantsAction::Current => {
            let tenant = ctx.client.tenants().get_current().await?;
            output.print_data(&tenant)?;
        }
        TenantsAction::Get { id } => {
            let tenant = ctx.client.tenants().get(id).await?;
            output.print_data(&tenant)?;
        }
    }
    Ok(())
}
