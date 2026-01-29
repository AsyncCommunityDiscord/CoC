use sea_orm::prelude::Expr;
use sea_orm::{ColumnTrait, QueryFilter};
use sea_orm::{DatabaseConnection, EntityTrait, FromQueryResult, QueryOrder, QuerySelect};
use serenity::all::{
    CommandOptionType, CreateCommand, CreateCommandOption, ResolvedOption, ResolvedValue,
};

use crate::database::models::participation::Entity as ParticipationEntity;
use crate::database::models::{game, game::Entity as GameEntity};
use crate::database::models::{player, player::Entity as PlayerEntity};

use crate::utils::leaderboard::LeaderboardMode;
use crate::{
    discord::commands::response::CommandResponse,
    utils::leaderboard::{LeaderboardEntry, render_leaderboard},
};

#[derive(FromQueryResult)]
struct PlayerData {
    #[allow(unused)]
    id: i64,
    nickname: String,
    avatar: Option<i64>,
    victories: i64,
}

pub async fn run<'a>(
    #[allow(unused)] db: &DatabaseConnection,
    #[allow(unused)] guild_id: i64,
    options: &[ResolvedOption<'a>],
) -> Result<CommandResponse, String> {
    let mut mode_value = "all";
    if let Some(ResolvedOption {
        value: ResolvedValue::String(user_input),
        ..
    }) = options.first()
    {
        mode_value = *user_input;
    }
    let victories_expr =
        Expr::cust("SUM(CASE WHEN \"participations\".\"rank\" = 1 THEN 1 ELSE 0 END)");
    let mut query = ParticipationEntity::find()
        .inner_join(PlayerEntity)
        .inner_join(GameEntity)
        .select_only()
        .column_as(player::Column::Id, "id")
        .column_as(player::Column::LastKnownNickname, "nickname")
        .column_as(player::Column::LastKnownAvatar, "avatar")
        .column_as(victories_expr.clone(), "victories");
    if mode_value != "all" {
        query = query.filter(game::Column::Mode.eq(mode_value));
    }
    query = query
        .group_by(player::Column::Id)
        .order_by_desc(victories_expr)
        .limit(10);
    match query.into_model::<PlayerData>().all(db).await {
        Err(err) => Err(err.to_string()),
        Ok(players) => {
            let mut entries: Vec<LeaderboardEntry> = vec![];
            let mut rank = 1;
            for player in players {
                let entry = LeaderboardEntry::victories(
                    rank,
                    player.nickname.to_string(),
                    player.avatar,
                    player.victories,
                )
                .await;
                entries.push(entry);
                rank += 1;
            }
            match render_leaderboard(LeaderboardMode::Victories, entries) {
                Ok(image) => Ok(CommandResponse::Image(image)),
                Err(err) => Err(err.to_string()),
            }
        }
    }
}

pub fn register() -> CreateCommand {
    CreateCommand::new("leaderboard")
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "mode",
                "mode used for leaderboard",
            )
            .add_string_choice("All (default)", "all")
            .add_string_choice("Fastest", "FASTEST")
            .add_string_choice("Shortest", "SHORTEST")
            .add_string_choice("Reverse", "REVERSE"),
        )
        .description("Command to get the leaderboard")
}
