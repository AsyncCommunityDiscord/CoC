use serenity::{
    all::{Context, EventHandler, Message},
    async_trait,
};
use std::sync::Arc;

use crate::worker::{Element, Worker};

pub struct AutoImportGame {
    pub base_url: String,
    pub worker: Arc<Worker>,
}

impl AutoImportGame {
    pub fn new(base_url: String, worker: Arc<Worker>) -> Self {
        Self { base_url, worker }
    }
}

#[async_trait]
impl EventHandler for AutoImportGame {
    async fn message(&self, _ctx: Context, message: Message) {
        if let Some(guild_id) = message.guild_id {
            let content = message.content.clone();
            // check if content start with base url
            if let Some(game_id) = content.strip_prefix(&self.base_url) {
                let mut lock = self.worker.elements.lock().await;
                lock.push(Element::new(
                    guild_id.get() as i64,
                    message,
                    game_id.to_string(),
                ));
                drop(lock);
                println!("{} in {}", game_id, guild_id);
            }
        };
    }
}
