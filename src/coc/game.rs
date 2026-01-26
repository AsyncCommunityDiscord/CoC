use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(unused)]
pub struct Player {
    codingamer_id: i32,
    codingamer_nickname: String,
    codingamer_handle: String,
    codingamer_avatar_id: u64,
    score: u16,
    duration: u64,
    status: String,
    test_session_status: String,
    language_id: String,
    rank: u16,
    position: u16,
    solution_shared: bool,
    test_session_handle: String,
    submission_id: u64,
}

impl Player {
    pub fn player_id(&self) -> i32 {
        self.codingamer_id
    }

    pub fn nickname(&self) -> String {
        self.codingamer_nickname.clone()
    }

    pub fn score(&self) -> u16 {
        self.score
    }

    pub fn rank(&self) -> u16 {
        self.rank
    }

    pub fn language(&self) -> String {
        self.language_id.clone()
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(unused)]
pub struct Game {
    nb_players_min: i32,
    nb_players_max: i32,
    public_handle: String,
    clash_duration_type_id: String,
    mode: String,
    start_timestamp: u64,
    ms_before_start: i32,
    ms_before_end: i32,
    finished: bool,
    started: bool,
    players: Vec<Player>,
    programming_languages: Vec<String>,
    modes: Vec<String>,
    #[serde(rename = "type")]
    game_type: String,
}

impl Game {
    pub fn game_id(&self) -> String {
        self.public_handle.clone()
    }

    pub fn mode(&self) -> String {
        self.mode.clone()
    }

    pub fn timestamp(&self) -> u64 {
        self.start_timestamp
    }

    pub fn players(self) -> Vec<Player> {
        let mut players = vec![];
        for player in self.players {
            players.push(player);
        }
        players
    }
}
