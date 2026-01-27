use serenity::all::CreateEmbed;

pub enum CommandResponse {
    String(String),
    Embed(CreateEmbed),
}
