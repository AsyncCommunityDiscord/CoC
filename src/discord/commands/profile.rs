use sea_orm::prelude::Decimal;
use sea_orm::sea_query::Expr;
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, ExprTrait, FromQueryResult, QueryFilter,
    QuerySelect,
};
use serenity::all::{
    CommandOptionType, CreateCommand, CreateCommandOption, CreateEmbed, ResolvedOption,
    ResolvedValue,
};

use crate::database::models::{participation, participation::Entity as ParticipationEntity};
use crate::database::models::{player, player::Entity as PlayerEntity};

use crate::discord::commands::response::CommandResponse;
use crate::utils::humanize;

#[derive(Debug, FromQueryResult)]
struct ProfileData {
    games: i64,
    rank: Decimal,
    score: Decimal,
    duration: Decimal,
    victories: i64,
}

pub async fn run<'a>(
    db: &DatabaseConnection,
    guild_id: i64,
    options: &[ResolvedOption<'a>],
) -> Result<CommandResponse, String> {
    // get game_id from options
    if let Some(ResolvedOption {
        value: ResolvedValue::String(profile_name),
        ..
    }) = options.first()
    {
        match PlayerEntity::find()
            .filter(
                player::Column::GuildId
                    .eq(guild_id)
                    .and(player::Column::LastKnownNickname.eq(*profile_name)),
            )
            .one(db)
            .await
        {
            Ok(result) => match result {
                Some(player) => {
                    let victories_expr = Expr::cust(
                        "SUM(CASE WHEN \"participations\".\"rank\" = 1 THEN 1 ELSE 0 END)",
                    );
                    let query = ParticipationEntity::find()
                        .select_only()
                        .column_as(participation::Column::Id.count(), "games")
                        .column_as(participation::Column::Rank.avg(), "rank")
                        .column_as(participation::Column::Score.avg(), "score")
                        .column_as(participation::Column::Duration.avg(), "duration")
                        .column_as(victories_expr, "victories")
                        .filter(participation::Column::PlayerId.eq(player.id))
                        .group_by(participation::Column::PlayerId);
                    match query.into_model::<ProfileData>().one(db).await {
                        Ok(result) => match result {
                            Some(participation) => {
                                let embed = CreateEmbed::new()
                                    .title(format!("{}'s profile", player.last_known_nickname))
                                    .thumbnail(format!("https://static.codingame.com/servlet/fileservlet?id={}&format=profile_avatar", player.last_known_avatar.unwrap_or(0)))
                                    .field("Games", participation.games.to_string(), true)
                                    .field(
                                        "Victories",
                                        participation.victories.to_string(),
                                        true,
                                    )
                                    .field(
                                        "Average rank",
                                        participation.rank.ceil().to_string(),
                                        false,
                                    )
                                    .field(
                                        "Average score",
                                        participation.score.round().to_string(),
                                        true,
                                    )
                                    .field(
                                        "Average duration",
                                        humanize::duration(participation.duration),
                                        true,
                                    );
                                Ok(CommandResponse::Embed(embed))
                            }
                            None => Err("Can not get player's participations".to_string()),
                        },
                        Err(err) => Err(err.to_string()),
                    }
                }
                None => Err("No player has this name.".to_string()),
            },
            Err(err) => Err(err.to_string()),
        }
    } else {
        Err("Wrong input.".to_string())
    }
}

pub fn register() -> CreateCommand {
    CreateCommand::new("profile")
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "name",
                "name of the player to inspect",
            )
            .required(true),
        )
        .description("Command to check profile of a user")
}
