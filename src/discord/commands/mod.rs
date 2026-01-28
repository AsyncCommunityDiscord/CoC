use std::io::Cursor;

use sea_orm::DatabaseConnection;
use serenity::{
    all::{
        Context, CreateAttachment, CreateInteractionResponse, CreateInteractionResponseMessage,
        EventHandler, Interaction, Ready,
    },
    async_trait,
};

use crate::discord::commands::response::CommandResponse;

mod bulk;
mod import;
mod leaderboard;
mod profile;
mod response;

pub struct CommandImporter {
    pub db: DatabaseConnection,
}

#[async_trait]
impl EventHandler for CommandImporter {
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Some(guild_id) = interaction.guild_id() {
            if let Interaction::Autocomplete(cmd) = interaction {
                let content = match cmd.data.name.as_str() {
                    "profile" => Some(
                        profile::autocomplete(
                            &self.db,
                            guild_id.get() as i64,
                            cmd.data.autocomplete(),
                        )
                        .await,
                    ),
                    _ => None,
                };
                if let Some(response) = content {
                    if let Err(why) = cmd
                        .create_response(
                            &ctx.http,
                            CreateInteractionResponse::Autocomplete(response),
                        )
                        .await
                    {
                        println!("Cannot respond to slash command: {why}");
                    }
                }
            } else if let Interaction::Command(cmd) = interaction {
                let content = match cmd.data.name.as_str() {
                    "bulk" => Some(bulk::run(&self.db, guild_id.get() as i64).await),
                    "import" => Some(
                        import::run(&self.db, guild_id.get() as i64, &cmd.data.options()).await,
                    ),
                    "leaderboard" => Some(
                        leaderboard::run(&self.db, guild_id.get() as i64, &cmd.data.options())
                            .await,
                    ),
                    "profile" => Some(
                        profile::run(&self.db, guild_id.get() as i64, &cmd.data.options()).await,
                    ),
                    _ => None,
                };

                if let Some(response) = content {
                    match response {
                        Ok(result) => {
                            let data = match result {
                                CommandResponse::String(message) => {
                                    CreateInteractionResponseMessage::new().content(message)
                                }
                                CommandResponse::Embed(embed) => {
                                    CreateInteractionResponseMessage::new().embed(embed)
                                }
                                CommandResponse::Image(image) => {
                                    let mut bytes: Vec<u8> = Vec::new();
                                    if let Err(err) = image.write_to(
                                        &mut Cursor::new(&mut bytes),
                                        image::ImageFormat::Png,
                                    ) {
                                        eprintln!("Could not create image for leaderboard: {err}");
                                        CreateInteractionResponseMessage::new()
                                            .content("Could not create image for leaderboard.")
                                    } else {
                                        CreateInteractionResponseMessage::new()
                                            .add_file(CreateAttachment::bytes(bytes, "image.png"))
                                    }
                                }
                                #[allow(unused)]
                                _ => {
                                    eprintln!("Unsupported response!");
                                    CreateInteractionResponseMessage::new()
                                        .content("Unsupported response")
                                }
                            };
                            let builder = CreateInteractionResponse::Message(data);
                            if let Err(why) = cmd.create_response(&ctx.http, builder).await {
                                println!("Cannot respond to slash command: {why}");
                            }
                        }
                        Err(err) => {
                            eprintln!("Command trigger error: {}", err);
                            let data = CreateInteractionResponseMessage::new().content(err);
                            let builder = CreateInteractionResponse::Message(data);
                            if let Err(why) = cmd.create_response(&ctx.http, builder).await {
                                println!("Cannot respond to slash command: {why}");
                            }
                        }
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
                .set_commands(
                    &ctx.http,
                    vec![
                        bulk::register(),
                        import::register(),
                        leaderboard::register(),
                        profile::register(),
                    ],
                )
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
