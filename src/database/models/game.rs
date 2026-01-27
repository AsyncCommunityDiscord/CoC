use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "games")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub coding_handle: String,
    pub guild_id: i64,
    pub mode: String,
    pub date: DateTime,
    #[sea_orm(has_many)]
    pub participations: HasMany<super::participation::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
