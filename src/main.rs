use std::process::exit;

use serenity::{Client, all::GatewayIntents};

mod coc;
mod database;
mod discord;

#[tokio::main]
async fn main() {
    println!("Reading env variables...");
    let token = std::env::var("COC__DISCORD_TOKEN").expect("A discord bot token was expected");
    let database_url = std::env::var("COC__DATABASE_URL").expect("A database URL was expected");

    println!("Testing database...");
    if let Some(mut db) = database::init_connection(&database_url).await {
        if !database::test_connection(&db).await {
            eprintln!("Database connection could not pass tests.");
            exit(3);
        }
        db = database::init_connection(&database_url).await.unwrap();

        println!("Populate tables...");
        if let Err(err) = database::create_tables(&db).await {
            eprintln!("Could not create tables: {err:?}");
            exit(4);
        }

        println!("Creating bot...");
        let connection = db.clone();
        let mut client = Client::builder(&token, GatewayIntents::non_privileged())
            .event_handler(discord::commands::CommandImporter { db: connection })
            .await
            .expect("Could not create bot");

        println!("Starting bot...");
        if let Err(err) = client.start().await {
            eprintln!("Could not start client: {err:?}");
            exit(2);
        }
    } else {
        exit(1);
    }
}
