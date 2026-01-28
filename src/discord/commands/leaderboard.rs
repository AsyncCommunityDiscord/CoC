use sea_orm::prelude::Expr;
use sea_orm::{
    DatabaseConnection, EntityTrait, FromQueryResult, QueryOrder, QuerySelect, prelude::Decimal,
};
use serenity::all::{
    CommandOptionType, CreateCommand, CreateCommandOption, ResolvedOption, ResolvedValue,
};

use crate::database::models::participation::Entity as ParticipationEntity;
use crate::database::models::{player, player::Entity as PlayerEntity};

use crate::{
    coc::fetch,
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
    let mut sort_value = "victories";
    if let Some(ResolvedOption {
        value: ResolvedValue::String(user_input),
        ..
    }) = options.first()
    {
        sort_value = *user_input;
    }
    match sort_value {
        "victories" => {
            let victories_expr =
                Expr::cust("SUM(CASE WHEN \"participations\".\"rank\" = 1 THEN 1 ELSE 0 END)");
            let query = ParticipationEntity::find()
                .inner_join(PlayerEntity)
                .select_only()
                .column_as(player::Column::Id, "id")
                .column_as(player::Column::LastKnownNickname, "nickname")
                .column_as(player::Column::LastKnownAvatar, "avatar")
                .column_as(victories_expr.clone(), "victories")
                .group_by(player::Column::Id)
                .order_by_desc(victories_expr)
                .limit(10);
            match query.into_model::<PlayerData>().all(db).await {
                Err(err) => Err(err.to_string()),
                Ok(players) => {
                    let mut entries: Vec<LeaderboardEntry> = vec![];
                    let mut rank = 1;
                    for player in players {
                        let mut entry = LeaderboardEntry::new(
                            rank,
                            player.nickname.to_string(),
                            player.victories,
                            Decimal::new(1, 1),
                        );
                        if let Some(avatar) = player.avatar {
                            entry.avatar = fetch::fetch_avatar(avatar).await;
                        }
                        entries.push(entry);
                        rank += 1;
                    }
                    let image = render_leaderboard(entries);
                    Ok(CommandResponse::Image(image.unwrap()))
                }
            }
        }
        _ => Err("Unsupported value.".to_string()),
    }
}

pub fn register() -> CreateCommand {
    CreateCommand::new("leaderboard")
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "name",
                "name of the player to inspect",
            )
            .add_string_choice("Victories (default)", "victories")
            .add_string_choice("Score", "score")
            .add_string_choice("Rank", "rank")
            .add_string_choice("Duration (only on 100%)", "duration"),
        )
        .description("Command to check profile of a user")
}
