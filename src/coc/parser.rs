use chrono::{TimeZone, Utc};
use sea_orm::ActiveValue::Set;

use crate::{
    coc::game::{Game, Player},
    database::models::game::ActiveModel as GameModel,
    database::models::player::ActiveModel as PlayerModel,
};

impl Player {
    pub fn as_entity(&self, guild_id: i64) -> PlayerModel {
        PlayerModel {
            coding_id: Set(self.player_id()),
            guild_id: Set(guild_id),
            discord_id: Set(None),
            last_known_nickname: Set(self.nickname()),
            ..Default::default()
        }
    }
}

impl Game {
    pub fn parser(json: &str) -> Result<Self, String> {
        if let Ok(game) = serde_json::from_str(json) {
            Ok(game)
        } else {
            Err("Json was not well formated".to_string())
        }
    }

    pub fn as_entity(&self, guild_id: i64) -> GameModel {
        GameModel {
            coding_handle: Set(self.game_id()),
            guild_id: Set(guild_id),
            mode: Set(self.mode()),
            date: Set(Utc
                .timestamp_micros(self.timestamp() as i64)
                .unwrap()
                .naive_local()),
            ..Default::default()
        }
    }
}
