use std::fs::read_to_string;
use std::io::Error;
use std::time::Duration;

use sea_orm::DatabaseConnection;
use serenity::all::{CreateCommand, Permissions};
use tokio::time::sleep;

use crate::coc::importer::import_game;
use crate::coc::{fetch, game::Game};
use crate::discord::commands::response::CommandResponse;

fn read_lines(filename: &str) -> Result<Vec<String>, Error> {
    let mut result = Vec::new();

    for line in read_to_string(filename)?.lines() {
        result.push(line.to_string())
    }

    Ok(result)
}

pub async fn run<'a>(db: &DatabaseConnection, guild_id: i64) -> Result<CommandResponse, String> {
    // get game_id from options
    if let Ok(lines) = read_lines("static/import") {
        for game_id in lines {
            // fetch data from game id
            let _ = match fetch::fetch_data(&game_id).await {
                // if data then parse to game
                Ok(text) => match Game::parser(&text) {
                    Ok(game) if game.finished() && game.started() => {
                        // check if game not already in database
                        match import_game(db, guild_id, game).await {
                            Ok(ok) => Ok(CommandResponse::String(ok)),
                            Err(err) => Err(err),
                        }
                    }
                    Ok(_) => Err(
                        "Can not import this game as it's not started or not finished".to_string(),
                    ),
                    Err(err) => {
                        eprintln!("An error occured: {err:?}");
                        Err(format!(
                            "Could not retrieve information from game id `{}`.",
                            game_id
                        ))
                    }
                },
                Err(err) => Err(err),
            };
            sleep(Duration::from_millis(50)).await;
        }
        Ok(CommandResponse::String("a".to_string()))
    } else {
        Err("Could not read file".to_string())
    }
}

pub fn register() -> CreateCommand {
    CreateCommand::new("bulk")
        .default_member_permissions(Permissions::ADD_REACTIONS)
        .description("Command to import games in database")
}
