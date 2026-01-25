use sea_orm::{ConnectionTrait, Database, DatabaseConnection, DbErr, Schema};

mod game;
mod participation;
mod player;

pub async fn init_connection(url: &str) -> Option<DatabaseConnection> {
    match Database::connect(url).await {
        Ok(db) => Some(db),
        Err(err) => {
            eprintln!("Cannot connect to database: {err:?}");
            None
        }
    }
}

pub async fn test_connection(connection: &DatabaseConnection) -> bool {
    let ping_success = connection.ping().await.is_ok();
    let close_success = connection.clone().close().await.is_ok();
    let ping_failed = match connection.ping().await {
        Err(_) => true,
        _ => false,
    };
    ping_success && close_success && ping_failed
}

pub async fn create_tables(connection: &DatabaseConnection) -> Result<(), DbErr> {
    let backend = connection.get_database_backend();
    let schema = Schema::new(backend);
    let sql_requests = [
        backend.build(
            &schema
                .create_table_from_entity(game::Entity)
                .if_not_exists()
                .to_owned(),
        ),
        backend.build(
            &schema
                .create_table_from_entity(player::Entity)
                .if_not_exists()
                .to_owned(),
        ),
        backend.build(
            &schema
                .create_table_from_entity(participation::Entity)
                .if_not_exists()
                .to_owned(),
        ),
    ];
    for request in sql_requests {
        if let Err(err) = connection.execute_raw(request).await {
            return Err(err);
        }
    }
    Ok(())
}
