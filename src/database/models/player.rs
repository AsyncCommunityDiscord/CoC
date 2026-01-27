use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "players")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub coding_id: i32,
    pub discord_id: Option<i64>,
    pub guild_id: i64,
    pub last_known_nickname: String,
    #[sea_orm(has_many)]
    pub participations: HasMany<super::participation::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
