use sea_orm::DatabaseConnection;
use serenity::all::{CreateAllowedMentions, CreateAttachment, CreateMessage, Http, Message};
use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::sleep;

use crate::coc::fetch;
use crate::coc::game::Game;
use crate::coc::importer::import_game;
use crate::utils::leaderboard::{
    LeaderboardEntry, LeaderboardEntryData, LeaderboardMode, render_leaderboard,
};

#[derive(Clone)]
pub struct Element {
    pub guild_id: i64,
    pub message: Message,
    pub game_id: String,
}

impl Element {
    pub fn new(guild_id: i64, message: Message, game_id: String) -> Self {
        Self {
            guild_id: guild_id,
            message: message,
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

    pub async fn run(&self, http: Arc<Http>) -> ! {
        loop {
            // Take a snapshot of the elements to avoid holding the lock while performing network calls
            let snapshot: Vec<Element> = {
                let lock = self.elements.lock().await;
                lock.clone()
            };

            let mut to_remove: Vec<(i64, String)> = Vec::new();

            for element in snapshot.iter() {
                match fetch::fetch_data(&element.game_id).await {
                    Ok(text) => {
                        match Game::parser(&text) {
                            Ok(game) => {
                                if game.finished() {
                                    // if game is finished then remove it from worker
                                    if game.started() {
                                        // if game is started import it
                                        // if not started then game isn't good
                                        let mode =
                                            match game.mode().unwrap_or("none".into()).as_str() {
                                                "FASTEST" => LeaderboardMode::Fastest,
                                                "SHORTEST" => LeaderboardMode::Shortest,
                                                "REVERSE" => LeaderboardMode::Reverse,
                                                _ => LeaderboardMode::Victories,
                                            };
                                        let mut entries: Vec<LeaderboardEntry> = vec![];
                                        for player in game.players() {
                                            let data =
                                                match game.mode().unwrap_or("none".into()).as_str()
                                                {
                                                    "FASTEST" => LeaderboardEntryData::Fastest(
                                                        player.score().unwrap_or(0) as i64,
                                                        player.duration(),
                                                    ),
                                                    "SHORTEST" => LeaderboardEntryData::Shortest(
                                                        player.score().unwrap_or(0) as i64,
                                                        player.criterion().unwrap_or(99999),
                                                        player.duration(),
                                                    ),
                                                    "REVERSE" => LeaderboardEntryData::Reverse(
                                                        player.score().unwrap_or(0) as i64,
                                                        player.duration(),
                                                    ),
                                                    _ => LeaderboardEntryData::Victory(
                                                        if player.rank() == 1 { 1 } else { 0 },
                                                    ),
                                                };
                                            entries.push(
                                                LeaderboardEntry::new(
                                                    player.rank() as u32,
                                                    player.nickname(),
                                                    player.avatar_id(),
                                                    data,
                                                )
                                                .await,
                                            );
                                        }
                                        if let Err(err) =
                                            import_game(&self.db, element.guild_id, game).await
                                        {
                                            eprintln!("Can not import game into database {}.", err);
                                        } else {
                                            match element
                                                .message
                                                .channel(http.clone())
                                                .await
                                                .map(|channel| channel.guild())
                                                .unwrap_or(None)
                                            {
                                                Some(channel) => {
                                                    match render_leaderboard(mode, entries) {
                                                        Ok(image) => {
                                                            let mut bytes: Vec<u8> = Vec::new();
                                                            let data = if let Err(err) = image
                                                                .write_to(
                                                                    &mut Cursor::new(&mut bytes),
                                                                    image::ImageFormat::Png,
                                                                ) {
                                                                eprintln!(
                                                                    "Could not create image for leaderboard: {err}"
                                                                );
                                                                CreateMessage::new().content(
                                                            "Could not create image for leaderboard.",
                                                        )
                                                            } else {
                                                                CreateMessage::new().add_file(
                                                                    CreateAttachment::bytes(
                                                                        bytes,
                                                                        "image.png",
                                                                    ),
                                                                )
                                                            };
                                                            // Reply to the original message with the image by referencing the original Message
                                                            let data = data
                                                                .reference_message(&element.message)
                                                                .allowed_mentions(
                                                                    CreateAllowedMentions::new()
                                                                        .empty_users(),
                                                                );
                                                            let _ = channel
                                                                .send_message(http.clone(), data)
                                                                .await;
                                                        }
                                                        Err(_) => {}
                                                    }
                                                }
                                                None => {}
                                            }
                                        }
                                    }
                                    to_remove.push((element.guild_id, element.game_id.clone()));
                                }
                            }
                            Err(err) => {
                                eprintln!(
                                    "Worker: failed to parse game data for {}: {}",
                                    element.game_id, err
                                );
                            }
                        }
                    }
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
            sleep(Duration::from_secs(10)).await;
        }
    }
}
