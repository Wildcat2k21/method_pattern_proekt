//! Проекции (модели чтения): сворачивают поток событий в удобные для запросов
//! представления. Их можно удалить и построить заново из журнала в любой момент.

use std::collections::{BTreeMap, HashMap};

use snake_core::{Board, Cell, TextCanvas};

use crate::event::{Event, Record};

pub trait Projection {
    fn apply(&mut self, record: &Record);

    fn rebuild(records: &[Record]) -> Self
    where
        Self: Default + Sized,
    {
        let mut p = Self::default();
        for r in records {
            p.apply(r);
        }
        p
    }
}

/// Таблица лидеров: лучший счёт каждого игрока.
#[derive(Default)]
pub struct Leaderboard {
    players: HashMap<u32, String>,
    current: HashMap<u32, u32>,
    pub best: BTreeMap<String, u32>,
}

impl Projection for Leaderboard {
    fn apply(&mut self, r: &Record) {
        match &r.event {
            Event::GameStarted { player, .. } => {
                self.players.insert(r.game, player.clone());
                self.best.entry(player.clone()).or_insert(0);
            }
            Event::FoodEaten { .. } => *self.current.entry(r.game).or_default() += 1,
            Event::GameEnded { .. } => {
                let score = self.current.get(&r.game).copied().unwrap_or(0);
                if let Some(p) = self.players.get(&r.game) {
                    let best = self.best.entry(p.clone()).or_default();
                    *best = (*best).max(score);
                }
            }
            _ => {}
        }
    }
}

impl Leaderboard {
    pub fn top(&self) -> Vec<(&str, u32)> {
        let mut v: Vec<(&str, u32)> = self.best.iter().map(|(p, s)| (p.as_str(), *s)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        v
    }
}

/// Статистика игроков.
#[derive(Default, Debug)]
pub struct PlayerStats {
    players: HashMap<u32, String>,
    pub by_player: BTreeMap<String, Stat>,
}

#[derive(Default, Debug, Clone)]
pub struct Stat {
    pub games: u32,
    pub moves: u32,
    pub turns: u32,
    pub food: u32,
    pub deaths: BTreeMap<String, u32>,
}

impl Projection for PlayerStats {
    fn apply(&mut self, r: &Record) {
        if let Event::GameStarted { player, .. } = &r.event {
            self.players.insert(r.game, player.clone());
        }
        let Some(player) = self.players.get(&r.game) else { return };
        let s = self.by_player.entry(player.clone()).or_default();
        match &r.event {
            Event::GameStarted { .. } => s.games += 1,
            Event::Moved { .. } => s.moves += 1,
            Event::Turned { .. } => s.turns += 1,
            Event::FoodEaten { .. } => s.food += 1,
            Event::GameEnded { reason, .. } => *s.deaths.entry(reason.clone()).or_default() += 1,
            Event::FoodSpawned { .. } => {}
        }
    }
}

/// Тепловая карта: где съедали еду и где заканчивались партии. Добавлена
/// после того, как партии уже сыграны, — и всё равно строится по всей истории.
#[derive(Default)]
pub struct Heatmap {
    board: Option<Board>,
    last_head: HashMap<u32, Cell>,
    pub eaten: HashMap<Cell, u32>,
    pub deaths: HashMap<Cell, u32>,
}

impl Projection for Heatmap {
    fn apply(&mut self, r: &Record) {
        match &r.event {
            Event::GameStarted { width, height, .. } => self.board = Some(Board::new(*width, *height)),
            Event::Moved { head, .. } => {
                self.last_head.insert(r.game, *head);
            }
            Event::FoodEaten { cell, .. } => *self.eaten.entry(*cell).or_default() += 1,
            Event::GameEnded { .. } => {
                if let Some(&c) = self.last_head.get(&r.game) {
                    *self.deaths.entry(c).or_default() += 1;
                }
            }
            _ => {}
        }
    }
}

impl Heatmap {
    /// Карта: `X` — место гибели, цифра — сколько раз здесь ели (9+ → `#`).
    pub fn render(&self) -> Option<TextCanvas> {
        let mut c = TextCanvas::new(self.board?);
        for (&cell, &n) in &self.eaten {
            c.put(cell, if n > 9 { '#' } else { char::from_digit(n, 10).unwrap_or('?') });
        }
        for &cell in self.deaths.keys() {
            c.put(cell, 'X');
        }
        Some(c)
    }
}
