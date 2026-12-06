//! Сущности предметной области и их преобразователи в строки таблиц.

use crate::repository::{Entity, Id, Mapper};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub id: Id,
    pub name: String,
    pub favorite_board: (i32, i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameResult {
    pub id: Id,
    pub player_id: Id,
    pub score: u32,
    pub length: usize,
    pub ticks: u32,
    pub end: String,
}

impl Entity for Player {
    fn id(&self) -> Id {
        self.id
    }
    fn set_id(&mut self, id: Id) {
        self.id = id;
    }
}

impl Entity for GameResult {
    fn id(&self) -> Id {
        self.id
    }
    fn set_id(&mut self, id: Id) {
        self.id = id;
    }
}

fn num<T: std::str::FromStr>(cols: &[&str], i: usize, what: &str) -> Result<T, String> {
    cols.get(i).ok_or(format!("нет колонки {what}"))?.parse().map_err(|_| format!("{what}: не число «{}»", cols[i]))
}

pub struct PlayerMapper;

impl Mapper<Player> for PlayerMapper {
    fn header(&self) -> &'static str {
        "id\tname\tboard"
    }
    fn to_row(&self, p: &Player) -> Vec<String> {
        vec![p.id.to_string(), p.name.clone(), format!("{}x{}", p.favorite_board.0, p.favorite_board.1)]
    }
    fn read_row(&self, cols: &[&str]) -> Result<Player, String> {
        let (w, h) = cols.get(2).and_then(|b| b.split_once('x')).ok_or("board: ожидалось ШxВ")?;
        Ok(Player {
            id: num(cols, 0, "id")?,
            name: cols.get(1).ok_or("нет колонки name")?.to_string(),
            favorite_board: (w.parse().map_err(|_| "board: ширина")?, h.parse().map_err(|_| "board: высота")?),
        })
    }
}

pub struct ResultMapper;

impl Mapper<GameResult> for ResultMapper {
    fn header(&self) -> &'static str {
        "id\tplayer_id\tscore\tlength\tticks\tend"
    }
    fn to_row(&self, r: &GameResult) -> Vec<String> {
        vec![
            r.id.to_string(),
            r.player_id.to_string(),
            r.score.to_string(),
            r.length.to_string(),
            r.ticks.to_string(),
            r.end.clone(),
        ]
    }
    fn read_row(&self, cols: &[&str]) -> Result<GameResult, String> {
        Ok(GameResult {
            id: num(cols, 0, "id")?,
            player_id: num(cols, 1, "player_id")?,
            score: num(cols, 2, "score")?,
            length: num(cols, 3, "length")?,
            ticks: num(cols, 4, "ticks")?,
            end: cols.get(5).ok_or("нет колонки end")?.to_string(),
        })
    }
}
