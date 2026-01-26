use sea_orm::DatabaseConnection;
use serenity::{
    all::{
        Context, CreateInteractionResponse, CreateInteractionResponseMessage, EventHandler,
        Interaction, Ready,
    },
    async_trait,
};

mod import;

pub struct CommandImporter {
    pub db: DatabaseConnection,
}

#[async_trait]
impl EventHandler for CommandImporter {
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Some(guild_id) = interaction.guild_id() {
            if let Interaction::Command(cmd) = interaction {
                let content = match cmd.data.name.as_str() {
                    "import" => Some(
                        import::run(&self.db, guild_id.get() as i64, &cmd.data.options()).await,
                    ),
                    _ => None,
                };

                if let Some(response) = content {
                    let data = CreateInteractionResponseMessage::new().content(response);
                    let builder = CreateInteractionResponse::Message(data);
                    if let Err(why) = cmd.create_response(&ctx.http, builder).await {
                        println!("Cannot respond to slash command: {why}");
                    }
                };
            };
        };
    }

    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("Importing commands...");
        for guild in ready.guilds {
            if let Some(err) = guild
                .id
                .set_commands(&ctx.http, vec![import::register()])
                .await
                .err()
            {
                eprintln!(
                    "Could not import commands for guild {:?}: {err:?}",
                    guild.id
                );
            }
        }
        println!("Commands imported.");
    }
}
