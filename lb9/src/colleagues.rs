//! Коллеги посредника: компоненты игры. Ни один из них не хранит ссылок на другие —
//! всё общение идёт через события, которые маршрутизирует [`crate::Director`].

use std::collections::BTreeSet;

use snake_core::{Board, Cell, Collision, Direction, Rng, Snake, rules};

/// Сообщения между коллегами.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    HeadMoved(Cell),
    Crashed(Collision),
    FoodEaten { cell: Cell, points: u32 },
    FoodPlaced(Cell),
    ScoreChanged(u32),
    Grew(usize),
    Achievement(&'static str),
    Sound(&'static str),
}

impl std::fmt::Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HeadMoved(c) => write!(f, "HeadMoved{c}"),
            Self::Crashed(c) => write!(f, "Crashed({c:?})"),
            Self::FoodEaten { cell, points } => write!(f, "FoodEaten{cell} +{points}"),
            Self::FoodPlaced(c) => write!(f, "FoodPlaced{c}"),
            Self::ScoreChanged(s) => write!(f, "ScoreChanged({s})"),
            Self::Grew(n) => write!(f, "Grew({n})"),
            Self::Achievement(a) => write!(f, "Achievement(«{a}»)"),
            Self::Sound(s) => write!(f, "Sound({s})"),
        }
    }
}

/// Змейка: умеет только двигаться и расти.
#[derive(Clone, Debug)]
pub struct SnakeUnit {
    pub snake: Snake,
    pending: u32,
}

impl SnakeUnit {
    pub fn new(board: &Board) -> Self {
        Self { snake: Snake::new(board, 3, Direction::Right), pending: 0 }
    }

    pub fn step(&mut self, board: &Board) -> Event {
        let grow = self.pending > 0;
        let next = self.snake.next_head();
        let blocking = if grow { self.snake.body() } else { &self.snake.body()[..self.snake.len() - 1] };
        if !board.contains(next) {
            return Event::Crashed(Collision::Wall);
        }
        if blocking.contains(&next) {
            return Event::Crashed(Collision::Body);
        }
        self.pending -= u32::from(grow);
        self.snake.advance_to(next, grow);
        Event::HeadMoved(next)
    }

    pub fn grow(&mut self, n: u32) -> Event {
        self.pending += n;
        Event::Grew(self.snake.len() + self.pending as usize)
    }
}

/// Еда: знает свои клетки и генератор, больше ничего.
#[derive(Clone, Debug)]
pub struct FoodUnit {
    pub cells: Vec<(Cell, u32)>,
    rng: Rng,
}

impl FoodUnit {
    pub fn new(seed: u64) -> Self {
        Self { cells: Vec::new(), rng: Rng::seeded(seed) }
    }

    pub fn take(&mut self, cell: Cell) -> Option<Event> {
        let i = self.cells.iter().position(|&(c, _)| c == cell)?;
        let (cell, points) = self.cells.swap_remove(i);
        Some(Event::FoodEaten { cell, points })
    }

    pub fn place(&mut self, board: &Board, occupied: &[Cell]) -> Option<Event> {
        let mut taken = occupied.to_vec();
        taken.extend(self.cells.iter().map(|&(c, _)| c));
        let cell = self.rng.pick(&rules::free_cells(board, &taken))?;
        let points = [1, 1, 1, 2, 3][self.rng.below(5)];
        self.cells.push((cell, points));
        Some(Event::FoodPlaced(cell))
    }
}

#[derive(Clone, Debug, Default)]
pub struct ScoreUnit {
    pub score: u32,
}

impl ScoreUnit {
    pub fn add(&mut self, points: u32) -> Event {
        self.score += points;
        Event::ScoreChanged(self.score)
    }
}

/// Достижения: смотрят на счёт и длину, о змейке и еде не знают.
#[derive(Clone, Debug, Default)]
pub struct AchievementUnit {
    pub unlocked: BTreeSet<&'static str>,
}

impl AchievementUnit {
    const RULES: [(&'static str, u32, usize); 4] =
        [("Первый укус", 1, 0), ("Десятка", 10, 0), ("Длинная", 0, 12), ("Тридцатка", 30, 0)];

    pub fn check(&mut self, score: u32, length: usize) -> Vec<Event> {
        Self::RULES
            .iter()
            .filter(|&&(_, s, l)| score >= s && length >= l)
            .filter(|&&(name, ..)| self.unlocked.insert(name))
            .map(|&(name, ..)| Event::Achievement(name))
            .collect()
    }
}

/// Звук: только проигрывает (в журнал), никого не вызывает.
#[derive(Clone, Debug, Default)]
pub struct SoundUnit {
    pub played: Vec<&'static str>,
}

impl SoundUnit {
    pub fn play(&mut self, name: &'static str) {
        self.played.push(name);
    }
}
