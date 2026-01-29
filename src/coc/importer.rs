use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};

use crate::coc::game::Game;
use crate::coc::game::Player;
use crate::database::models::{game, game::Entity as GameEntity};
use crate::database::models::{
    participation::ActiveModel as ParticipationModel, participation::Entity as ParticipationEntity,
};
use crate::database::models::{
    player, player::ActiveModel as ActivePlayerModel, player::Entity as PlayerEntity,
};

pub async fn import_game(
    db: &DatabaseConnection,
    guild_id: i64,
    game: Game,
) -> Result<String, String> {
    match GameEntity::find()
        .filter(game::Column::CodingHandle.contains(game.game_id()))
        .one(db)
        .await
    {
        // if no error then check result
        Ok(result) => match result {
            None => {
                // game not in database generate entity
                let game_entity = game.as_entity(guild_id);
                // insert in database
                match GameEntity::insert(game_entity)
                    .exec_with_returning(db)
                    .await
                {
                    Ok(game_model) => {
                        let game_id = game_model.id;
                        // retrieve players
                        let game_players = game.players();
                        // normal exit string
                        let mut exit_status = Ok(format!(
                            "Game `{}` imported into database with {} players.",
                            game_model.coding_handle,
                            game_players.len()
                        )
                        .to_string());
                        // for each player import it to database
                        for player in game_players {
                            match import_player(db, game_id, guild_id, player).await {
                                Ok(_) => {}
                                Err(err) => {
                                    // break loop on error
                                    exit_status = Err(err);
                                    break;
                                }
                            }
                        }
                        // return exit string
                        exit_status
                    }
                    Err(err) => Err(err.to_string()),
                }
            }
            Some(_) => Ok("Already in database".to_string()),
        },
        Err(err) => Err(err.to_string()),
    }
}

pub async fn import_player(
    db: &DatabaseConnection,
    game_id: i64,
    guild_id: i64,
    player: &Player,
) -> Result<(), String> {
    // Get existing model
    match PlayerEntity::find()
        .filter(player::Column::CodingId.eq(player.player_id()))
        .one(db)
        .await
    {
        Err(err) => Err(err.to_string()),
        Ok(option) => {
            // check if model exists
            let model = match option {
                Some(model) => {
                    // change model to activemodel
                    let mut model: ActivePlayerModel = model.into();
                    // update last known nickname
                    model.last_known_nickname = Set(player.nickname());
                    // update database
                    match PlayerEntity::update(model.clone()).exec(db).await {
                        Ok(_) => Ok(model),
                        Err(err) => Err(err),
                    }
                }
                None => {
                    // transform player into database entity
                    let player_entity = player.as_entity(guild_id);
                    // insert in database
                    match PlayerEntity::insert(player_entity)
                        .exec_with_returning(db)
                        .await
                    {
                        Err(err) => Err(err),
                        Ok(model) => {
                            // transform returned model into activemodel
                            let model: ActivePlayerModel = model.into();
                            Ok(model)
                        }
                    }
                }
            };

            match model {
                Err(err) => Err(err.to_string()),
                Ok(model) => {
                    // get participation model
                    let participation_model = ParticipationModel {
                        guild_id: Set(guild_id),
                        game_id: Set(game_id),
                        player_id: Set(model.id.unwrap()),
                        rank: Set(player.rank()),
                        score: Set(player.score().unwrap_or(0)),
                        language: Set(player.language()),
                        duration: Set(player.duration()),
                        ..Default::default()
                    };
                    // insert it in database
                    match ParticipationEntity::insert(participation_model)
                        .exec(db)
                        .await
                    {
                        // all is good
                        Ok(_) => Ok(()),
                        Err(err) => Err(err.to_string()),
                    }
                }
            }
        }
    }
}
