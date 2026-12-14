//! Clients command handler

use crate::cli::{ClientSubResourceAction, ClientsAction, ClientsCommand};
use crate::commands::read_input_data;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};
use intelliflo_api::pagination::ListParams;

pub async fn execute(
    cmd: ClientsCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        ClientsAction::List(opts) => {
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

            let result = ctx.client.clients().list(params).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        ClientsAction::Get { id } => {
            let client = ctx.client.clients().get(id).await?;
            output.print_data(&client)?;
        }
        ClientsAction::Exists { id } => {
            let exists = ctx.client.clients().exists(id).await?;
            output.print_exists(exists);
        }
        ClientsAction::Create(opts) => {
            let data = read_input_data(&opts)?;
            let request = serde_json::from_value(data)?;
            let client = ctx.client.clients().create(request).await?;
            output.print_data(&client)?;
        }
        ClientsAction::Update { id, data, patch } => {
            let input = read_input_data(&data)?;
            let client = if patch {
                ctx.client.clients().patch(id, input).await?
            } else {
                let request = serde_json::from_value(input)?;
                ctx.client.clients().update(id, request).await?
            };
            output.print_data(&client)?;
        }
        ClientsAction::Delete { id, force: _ } => {
            ctx.client.clients().delete(id).await?;
            output.print_success(&format!("Client {} deleted successfully", id));
        }
        ClientsAction::Segments => {
            let result = ctx.client.clients().list_segments().await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        ClientsAction::Addresses(cmd) => {
            handle_addresses(cmd.action, ctx, output).await?;
        }
        ClientsAction::Contacts(cmd) => {
            handle_contacts(cmd.action, ctx, output).await?;
        }
        ClientsAction::Dependants(cmd) => {
            handle_dependants(cmd.action, ctx, output).await?;
        }
        ClientsAction::Employments(cmd) => {
            handle_employments(cmd.action, ctx, output).await?;
        }
        ClientsAction::Incomes(cmd) => {
            handle_incomes(cmd.action, ctx, output).await?;
        }
        ClientsAction::Expenditures(cmd) => {
            handle_expenditures(cmd.action, ctx, output).await?;
        }
        ClientsAction::Vulnerabilities(cmd) => {
            handle_vulnerabilities(cmd.action, ctx, output).await?;
        }
        ClientsAction::MarketingPreferences(cmd) => {
            handle_marketing_preferences(cmd.action, ctx, output).await?;
        }
        ClientsAction::Relationships(cmd) => {
            handle_relationships(cmd.action, ctx, output).await?;
        }
    }
    Ok(())
}

async fn handle_addresses(
    action: ClientSubResourceAction,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        ClientSubResourceAction::List { client_id } => {
            let result = ctx.client.clients().list_addresses(client_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        ClientSubResourceAction::Get { client_id, id } => {
            let address = ctx.client.clients().get_address(client_id, id).await?;
            output.print_data(&address)?;
        }
        ClientSubResourceAction::Create { client_id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let address = ctx
                .client
                .clients()
                .create_address(client_id, request)
                .await?;
            output.print_data(&address)?;
        }
        ClientSubResourceAction::Update {
            client_id,
            id,
            data,
        } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let address = ctx
                .client
                .clients()
                .update_address(client_id, id, request)
                .await?;
            output.print_data(&address)?;
        }
        ClientSubResourceAction::Delete { client_id, id } => {
            ctx.client.clients().delete_address(client_id, id).await?;
            output.print_success("Address deleted successfully");
        }
    }
    Ok(())
}

async fn handle_contacts(
    action: ClientSubResourceAction,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        ClientSubResourceAction::List { client_id } => {
            let result = ctx.client.clients().list_contacts(client_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        ClientSubResourceAction::Create { client_id, data } => {
            let input = read_input_data(&data)?;
            let request = serde_json::from_value(input)?;
            let contact = ctx
                .client
                .clients()
                .create_contact(client_id, request)
                .await?;
            output.print_data(&contact)?;
        }
        _ => {
            return Err(CliError::InvalidInput(
                "This action is not supported for contacts".to_string(),
            ));
        }
    }
    Ok(())
}

async fn handle_dependants(
    action: ClientSubResourceAction,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        ClientSubResourceAction::List { client_id } => {
            let result = ctx.client.clients().list_dependants(client_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        _ => {
            return Err(CliError::InvalidInput(
                "This action is not yet implemented for dependants".to_string(),
            ));
        }
    }
    Ok(())
}

async fn handle_employments(
    action: ClientSubResourceAction,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        ClientSubResourceAction::List { client_id } => {
            let result = ctx.client.clients().list_employments(client_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        _ => {
            return Err(CliError::InvalidInput(
                "This action is not yet implemented for employments".to_string(),
            ));
        }
    }
    Ok(())
}

async fn handle_incomes(
    action: ClientSubResourceAction,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        ClientSubResourceAction::List { client_id } => {
            let result = ctx.client.clients().list_incomes(client_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        _ => {
            return Err(CliError::InvalidInput(
                "This action is not yet implemented for incomes".to_string(),
            ));
        }
    }
    Ok(())
}

async fn handle_expenditures(
    action: ClientSubResourceAction,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        ClientSubResourceAction::List { client_id } => {
            let result = ctx.client.clients().list_expenditures(client_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        _ => {
            return Err(CliError::InvalidInput(
                "This action is not yet implemented for expenditures".to_string(),
            ));
        }
    }
    Ok(())
}

async fn handle_vulnerabilities(
    action: ClientSubResourceAction,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        ClientSubResourceAction::List { client_id } => {
            let result = ctx.client.clients().list_vulnerabilities(client_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        _ => {
            return Err(CliError::InvalidInput(
                "This action is not yet implemented for vulnerabilities".to_string(),
            ));
        }
    }
    Ok(())
}

async fn handle_marketing_preferences(
    action: ClientSubResourceAction,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        ClientSubResourceAction::List { client_id } => {
            let result = ctx
                .client
                .clients()
                .list_marketing_preferences(client_id)
                .await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        _ => {
            return Err(CliError::InvalidInput(
                "This action is not yet implemented for marketing preferences".to_string(),
            ));
        }
    }
    Ok(())
}

async fn handle_relationships(
    action: ClientSubResourceAction,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        ClientSubResourceAction::List { client_id } => {
            let result = ctx.client.clients().list_relationships(client_id).await?;
            output.print_data_list(&result.items, result.count, result.has_more())?;
        }
        _ => {
            return Err(CliError::InvalidInput(
                "This action is not yet implemented for relationships".to_string(),
            ));
        }
    }
    Ok(())
}
