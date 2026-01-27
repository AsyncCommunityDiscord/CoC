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
            last_known_avatar: Set(self.avatar_id()),
            ..Default::default()
        }
    }
}

impl Game {
    pub fn parser(json: &str) -> Result<Self, String> {
        match serde_json::from_str(json) {
            Ok(game) => Ok(game),
            Err(err) => Err(err.to_string()),
        }
    }

    pub fn as_entity(&self, guild_id: i64) -> GameModel {
        GameModel {
            coding_handle: Set(self.game_id()),
            guild_id: Set(guild_id),
            mode: Set(self.mode().unwrap()),
            date: Set(Utc
                .timestamp_micros(self.timestamp() as i64 * 1000)
                .unwrap()
                .naive_local()),
            ..Default::default()
        }
    }
}
