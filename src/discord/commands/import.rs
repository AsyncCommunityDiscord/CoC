use sea_orm::DatabaseConnection;
use serenity::all::{
    CommandOptionType, CreateCommand, CreateCommandOption, ResolvedOption, ResolvedValue,
};

use crate::coc::importer::import_game;
use crate::coc::{fetch, game::Game};
use crate::discord::commands::response::CommandResponse;

pub async fn run<'a>(
    db: &DatabaseConnection,
    guild_id: i64,
    options: &[ResolvedOption<'a>],
) -> Result<CommandResponse, String> {
    // get game_id from options
    if let Some(ResolvedOption {
        value: ResolvedValue::String(game_id),
        ..
    }) = options.first()
    {
        // fetch data from game id
        match fetch::fetch_data(game_id).await {
            // if data then parse to game
            Ok(text) => match Game::parser(&text) {
                Ok(game) if game.finished() && game.started() => {
                    // check if game not already in database
                    match import_game(db, guild_id, game).await {
                        Ok(ok) => Ok(CommandResponse::String(ok)),
                        Err(err) => Err(err),
                    }
                }
                Ok(_) => Err("Impossible d'importer une partie en cours ou non finie.".to_string()),
                Err(err) => {
                    eprintln!("An error occured: {err:?}");
                    Err(format!(
                        "Impossible de récupérer les informations de la partie `{}`.",
                        game_id
                    ))
                }
            },
            Err(err) => Err(err),
        }
    } else {
        Err("Erreur dans les paramètres.".to_string())
    }
}

pub fn register() -> CreateCommand {
    CreateCommand::new("import")
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "identifiant",
                "identifiant de la partie à importer",
            )
            .required(true),
        )
        .description("Commande pour importer une partie dans la base de données")
}
