use crate::commands::common::autocomplete::packs::autocomplete_packs;
use crate::commands::common::components::text_reply::text_reply;
use crate::commands::common::components::yes_no_buttons::generate_yes_no_buttons;
use crate::commands::common::error::command_error::CommandError;
use crate::commands::common::macros::ok_or_respond_with_error;
use crate::Context;
use anyhow::{anyhow, Error};
use poise::CreateReply;

#[poise::command(
    slash_command,
    rename = "deploy_repo",
    global_cooldown = 240,
    guild_only,
    reuse_response
)]
/// Deploys the specified repo to the server
pub async fn deploy_repo(
    ctx: Context<'_>,
    #[autocomplete = "autocomplete_packs"] repo: String,
) -> Result<(), Error> {
    ok_or_respond_with_error!(ctx, do_deploy_repo(ctx, repo).await);

    Ok(())
}

async fn do_deploy_repo(ctx: Context<'_>, repo: String) -> Result<(), CommandError> {
    ctx.defer().await?;

    let handle = if ctx
        .data()
        .server_info
        .get_active_player_count()
        .map(|c| c != 0)
        .unwrap_or_default()
    {
        let reply = CreateReply::default()
            .content("The server is currently not empty. Are you sure you want to deploy?")
            .components(generate_yes_no_buttons())
            .ephemeral(true);

        let handle = ctx.send(reply).await?;

        let interaction = handle
            .message()
            .await?
            .await_component_interaction(ctx)
            .await
            .ok_or(anyhow!("No interaction received"))?;

        if interaction.data.custom_id == "no" {
            handle.edit(ctx, text_reply("Cancelled deploy")).await?;
            return Ok(());
        }

        handle
            .edit(ctx, text_reply("As you wish. Deploying..."))
            .await?;

        handle
    } else {
        ctx.send(text_reply("Server is empty. Deploying..."))
            .await?
    };

    match ctx.data().ssh_client.deploy_repo(repo).await {
        Ok(_) => {
            handle
                .edit(ctx, text_reply("Deployed successfully"))
                .await?;
        }
        Err(e) => {
            handle.edit(ctx, text_reply("Failed to deploy")).await?;
            return Err(anyhow!("Failed to deploy: {}", e).into());
        }
    }

    Ok(())
}
