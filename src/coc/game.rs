use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(unused)]
pub struct Player {
    codingamer_id: i64,
    codingamer_nickname: String,
    codingamer_handle: String,
    codingamer_avatar_id: Option<i64>,
    score: Option<u16>,
    duration: i64,
    status: String,
    test_session_status: Option<String>,
    language_id: Option<String>,
    criterion: Option<i64>,
    rank: u16,
    position: u16,
    solution_shared: Option<bool>,
    test_session_handle: Option<String>,
    submission_id: Option<u64>,
}

impl Player {
    pub fn player_id(&self) -> i64 {
        self.codingamer_id
    }

    pub fn nickname(&self) -> String {
        self.codingamer_nickname.clone()
    }

    pub fn avatar_id(&self) -> Option<i64> {
        self.codingamer_avatar_id
    }

    pub fn score(&self) -> Option<u16> {
        self.score
    }

    pub fn criterion(&self) -> Option<i64> {
        self.criterion
    }

    pub fn rank(&self) -> u16 {
        self.rank
    }

    pub fn duration(&self) -> i64 {
        self.duration
    }

    pub fn language(&self) -> Option<String> {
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
    mode: Option<String>,
    start_timestamp: u64,
    ms_before_start: i64,
    ms_before_end: Option<i64>,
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

    pub fn mode(&self) -> Option<String> {
        self.mode.clone()
    }

    pub fn timestamp(&self) -> u64 {
        self.start_timestamp
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    pub fn started(&self) -> bool {
        self.started
    }

    pub fn players(&self) -> Vec<&Player> {
        let mut players = vec![];
        for player in &self.players {
            players.push(player);
        }
        players
    }
}
