use std::process::exit;
use std::sync::Arc;

use serenity::{Client, all::GatewayIntents};

use crate::worker::Worker;

mod coc;
mod database;
mod discord;
mod utils;
mod worker;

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

        let new_game_url = std::env::var("COC__NEW_GAME_URL").expect("A new game URL was expected");

        // Use an Arc so the worker can be shared between the bot event handler and the background task
        let worker = Arc::new(Worker::new(db.clone()));

        println!("Creating bot...");
        let mut client = Client::builder(
            &token,
            GatewayIntents::GUILD_MESSAGES.union(GatewayIntents::MESSAGE_CONTENT),
        )
        .event_handler(discord::commands::CommandImporter { db: db.clone() })
        .event_handler(discord::listeners::import::AutoImportGame::new(
            new_game_url,
            worker.clone(),
        ))
        .await
        .expect("Could not create bot");

        // spawn the worker background task, cloning the Arc into the task
        {
            let worker_handle = worker.clone();
            let client_ref = client.http.clone();
            tokio::spawn(async move {
                worker_handle.run(client_ref).await;
            });
        }

        println!("Starting bot...");
        if let Err(err) = client.start().await {
            eprintln!("Could not start client: {err:?}");
            exit(2);
        }
    } else {
        exit(1);
    }
}
