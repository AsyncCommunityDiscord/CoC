use image::DynamicImage;
use serenity::all::CreateEmbed;

pub enum CommandResponse {
    String(String),
    Embed(CreateEmbed),
    Image(DynamicImage),
}
