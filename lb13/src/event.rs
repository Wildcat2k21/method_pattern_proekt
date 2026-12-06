//! События и хранилище событий. Хранится не состояние, а полная история изменений.

use std::fmt;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use snake_core::{Cell, Direction};

/// Событие предметной области — факт, который уже произошёл и не меняется.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    GameStarted { player: String, width: i32, height: i32 },
    FoodSpawned { cell: Cell },
    Turned { tick: u32, dir: Direction },
    Moved { tick: u32, head: Cell },
    FoodEaten { tick: u32, cell: Cell },
    GameEnded { tick: u32, reason: String },
}

/// Запись журнала: глобальный номер, партия, событие.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub seq: u64,
    pub game: u32,
    pub event: Event,
}

fn dir_code(d: Direction) -> char {
    match d {
        Direction::Up => 'U',
        Direction::Down => 'D',
        Direction::Left => 'L',
        Direction::Right => 'R',
    }
}

/// Текстовый формат строки журнала: `seq;game;Тип;поле=значение;...`.
impl fmt::Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{};{};", self.seq, self.game)?;
        match &self.event {
            Event::GameStarted { player, width, height } => {
                write!(f, "GameStarted;player={player};w={width};h={height}")
            }
            Event::FoodSpawned { cell } => write!(f, "FoodSpawned;x={};y={}", cell.x, cell.y),
            Event::Turned { tick, dir } => write!(f, "Turned;t={tick};dir={}", dir_code(*dir)),
            Event::Moved { tick, head } => write!(f, "Moved;t={tick};x={};y={}", head.x, head.y),
            Event::FoodEaten { tick, cell } => write!(f, "FoodEaten;t={tick};x={};y={}", cell.x, cell.y),
            Event::GameEnded { tick, reason } => write!(f, "GameEnded;t={tick};reason={reason}"),
        }
    }
}

impl FromStr for Record {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, String> {
        let mut parts = line.split(';');
        let mut next = |what: &str| parts.next().ok_or_else(|| format!("нет поля {what} в «{line}»"));
        let seq = next("seq")?.parse().map_err(|e| format!("seq: {e}"))?;
        let game = next("game")?.parse().map_err(|e| format!("game: {e}"))?;
        let kind = next("тип")?.to_owned();
        let fields: Vec<(&str, &str)> = line.split(';').skip(3).filter_map(|kv| kv.split_once('=')).collect();
        let get =
            |k: &str| fields.iter().find(|(key, _)| *key == k).map(|(_, v)| *v).ok_or(format!("нет {k} в «{line}»"));
        let num = |k: &str| get(k).and_then(|v| v.parse::<i32>().map_err(|e| format!("{k}: {e}")));
        let tick = || num("t").map(|t| t as u32);
        let cell = || Ok::<Cell, String>(Cell::new(num("x")?, num("y")?));
        let event = match kind.as_str() {
            "GameStarted" => Event::GameStarted { player: get("player")?.into(), width: num("w")?, height: num("h")? },
            "FoodSpawned" => Event::FoodSpawned { cell: cell()? },
            "Turned" => {
                let dir = match get("dir")? {
                    "U" => Direction::Up,
                    "D" => Direction::Down,
                    "L" => Direction::Left,
                    "R" => Direction::Right,
                    other => return Err(format!("направление {other}")),
                };
                Event::Turned { tick: tick()?, dir }
            }
            "Moved" => Event::Moved { tick: tick()?, head: cell()? },
            "FoodEaten" => Event::FoodEaten { tick: tick()?, cell: cell()? },
            "GameEnded" => Event::GameEnded { tick: tick()?, reason: get("reason")?.into() },
            other => return Err(format!("неизвестный тип события {other}")),
        };
        Ok(Record { seq, game, event })
    }
}

/// Хранилище событий: только добавление в конец, без изменения и удаления.
/// Каждая запись сразу дописывается в файл журнала.
pub struct EventStore {
    path: PathBuf,
    records: Vec<Record>,
}

impl EventStore {
    /// Новый пустой журнал (файл перезаписывается).
    pub fn create(path: &Path) -> io::Result<Self> {
        fs::write(path, "")?;
        Ok(Self { path: path.to_owned(), records: Vec::new() })
    }

    /// Открывает существующий журнал — так «сервис» поднимается после перезапуска.
    pub fn open(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let records = text.lines().map(str::parse).collect::<Result<Vec<Record>, _>>()?;
        Ok(Self { path: path.to_owned(), records })
    }

    pub fn append(&mut self, game: u32, events: Vec<Event>) -> io::Result<()> {
        let mut file = fs::OpenOptions::new().append(true).open(&self.path)?;
        for event in events {
            let record = Record { seq: self.records.len() as u64 + 1, game, event };
            writeln!(file, "{record}")?;
            self.records.push(record);
        }
        Ok(())
    }

    pub fn all(&self) -> &[Record] {
        &self.records
    }

    /// История одной партии в порядке записи.
    pub fn stream(&self, game: u32) -> impl Iterator<Item = &Event> {
        self.records.iter().filter(move |r| r.game == game).map(|r| &r.event)
    }

    pub fn next_game_id(&self) -> u32 {
        self.records.iter().map(|r| r.game).max().unwrap_or(0) + 1
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}
