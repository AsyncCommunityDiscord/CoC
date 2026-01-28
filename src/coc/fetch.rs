use image::DynamicImage;
use reqwest::Client;

pub async fn fetch_data(handle: &str) -> Result<String, String> {
    let api_url: String = std::env::var("COC__API_GAME_INFO_URL").expect("An API URL was expected");
    match Client::new()
        .post(api_url)
        .header("Content-Type", "application/json;charset=utf-8")
        .body(format!("[\"{handle}\"]"))
        .send()
        .await
    {
        Err(err) => Err(err.to_string()),
        Ok(data) => match data.text().await {
            Err(err) => Err(err.to_string()),
            Ok(text) => Ok(text),
        },
    }
}

pub async fn fetch_avatar(id: i64) -> Option<DynamicImage> {
    let api_url: String = std::env::var("COC__API_AVATAR_URL").expect("An API URL was expected");
    match Client::new()
        .get(api_url.replace("{}", &id.to_string()))
        .send()
        .await
    {
        Err(err) => {
            eprintln!("Error while fetching avatar: {err}");
            None
        }
        Ok(data) => match data.bytes().await {
            Err(err) => {
                eprintln!("Error while getting data from avatar: {err}");
                None
            }
            Ok(bytes) => match image::load_from_memory(&bytes) {
                Ok(image) => Some(image),
                Err(err) => {
                    eprintln!("Generating avatar from memory: {err}");
                    None
                }
            },
        },
    }
}
