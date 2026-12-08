use std::sync::{Arc, atomic::Ordering};

use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    application::interaction::{Interaction, application_command::CommandData},
    channel::Attachment,
};

use crate::{
    BotContext, cmd::DEFER_INTER_RESP_EPHEMERAL, prelude::*, require_owner, status::update_status,
};

#[derive(CommandModel, CreateCommand)]
#[command(name = "study", desc = "Study a text file")]
pub struct StudyCommand {
    /// The file to read
    file: Attachment,
}

impl StudyCommand {
    pub async fn handle(inter: Interaction, data: CommandData, ctx: Arc<BotContext>) -> Result {
        let client = ctx.http.interaction(ctx.app_id);

        require_owner!(inter, ctx, client);

        let Self { file } =
            Self::from_interaction(data.into()).context("Failed to parse command data")?;

        client
            .create_response(inter.id, &inter.token, &DEFER_INTER_RESP_EPHEMERAL)
            .await
            .context("Failed to defer")?;

        let text = reqwest::get(file.url)
            .await
            .context("Failed to request attachment")?
            .text()
            .await
            .context("Failed to decode as text")?;

        {
            let mut brain = ctx.brain_handle.write().await;
            brain.ingest(&text);
            ctx.pending_save.store(true, Ordering::Relaxed);
            update_status(&brain, &ctx.shard_sender).context("Failed to update status")?;
        }

        client
            .update_response(&inter.token)
            .content(Some("Learned from file"))
            .await
            .context("Failed to send response")?;

        Ok(())
    }
}
