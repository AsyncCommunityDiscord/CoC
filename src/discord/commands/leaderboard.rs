use sea_orm::{DatabaseConnection, prelude::Decimal};
use serenity::all::{
    CommandOptionType, CreateCommand, CreateCommandOption, ResolvedOption, ResolvedValue,
};

use crate::{coc::fetch, discord::commands::response::CommandResponse, utils::leaderboard};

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
            let mut entry =
                leaderboard::LeaderboardEntry::new(1, "test".to_string(), 3, Decimal::new(1, 1));
            entry.avatar = fetch::fetch_avatar(89742243094626).await;
            let image = leaderboard::render_leaderboard(vec![entry]);
            Ok(CommandResponse::Image(image.unwrap()))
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
