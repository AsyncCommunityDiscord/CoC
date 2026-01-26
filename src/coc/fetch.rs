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
