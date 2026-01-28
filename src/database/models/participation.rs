use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "participations")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub guild_id: i64,
    pub game_id: i64,
    pub player_id: i64,
    #[sea_orm(belongs_to, from = "game_id", to = "id")]
    pub game: HasOne<super::game::Entity>,
    #[sea_orm(belongs_to, from = "player_id", to = "id")]
    pub player: HasOne<super::player::Entity>,
    pub rank: u16,
    pub score: u16,
    pub duration: i64,
    pub language: Option<String>,
}

impl ActiveModelBehavior for ActiveModel {}
