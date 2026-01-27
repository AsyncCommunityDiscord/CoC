use sea_orm::DatabaseConnection;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::sleep;

use crate::coc::fetch;
use crate::coc::game::Game;
use crate::coc::importer::import_game;

#[derive(Clone)]
pub struct Element {
    pub guild_id: i64,
    pub game_id: String,
}

impl Element {
    pub fn new(guild_id: i64, game_id: String) -> Self {
        Self {
            guild_id: guild_id,
            game_id: game_id,
        }
    }
}

pub struct Worker {
    pub db: DatabaseConnection,
    pub elements: Mutex<Vec<Element>>,
}

impl Worker {
    pub fn new(db: DatabaseConnection) -> Self {
        Self {
            db: db,
            elements: Mutex::new(vec![]),
        }
    }

    pub async fn run(&self) -> ! {
        loop {
            // Take a snapshot of the elements to avoid holding the lock while performing network calls
            let snapshot: Vec<Element> = {
                let lock = self.elements.lock().await;
                lock.clone()
            };

            let mut to_remove: Vec<(i64, String)> = Vec::new();

            for element in snapshot.iter() {
                println!(
                    "Worker: checking game {} for guild {}",
                    element.game_id, element.guild_id
                );
                match fetch::fetch_data(&element.game_id).await {
                    Ok(text) => match Game::parser(&text) {
                        Ok(game) => {
                            if game.finished() {
                                // if game is finished then remove it from worker
                                if game.started() {
                                    // if game is started import it
                                    // if not started then game isn't good
                                    if let Err(err) =
                                        import_game(&self.db, element.guild_id, game).await
                                    {
                                        eprintln!("Can not import game into database {}.", err);
                                    }
                                }
                                println!(
                                    "Worker: game {} finished; removing from watch list",
                                    element.game_id
                                );
                                to_remove.push((element.guild_id, element.game_id.clone()));
                            } else {
                                println!("Worker: game {} still running", element.game_id);
                            }
                        }
                        Err(err) => {
                            eprintln!(
                                "Worker: failed to parse game data for {}: {}",
                                element.game_id, err
                            );
                        }
                    },
                    Err(err) => {
                        eprintln!(
                            "Worker: failed to fetch game data for {}: {}",
                            element.game_id, err
                        );
                    }
                }
            }

            if !to_remove.is_empty() {
                let mut lock = self.elements.lock().await;
                lock.retain(|e| {
                    !to_remove
                        .iter()
                        .any(|(g_id, game_id)| e.guild_id == *g_id && e.game_id == *game_id)
                });
                println!(
                    "Worker: removed {} finished games from watch list",
                    to_remove.len()
                );
            }

            // Sleep a bit before next iteration
            sleep(Duration::from_secs(30)).await;
        }
    }
}
