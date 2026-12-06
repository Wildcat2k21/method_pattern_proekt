//! ЛР9. Поведенческие паттерны «Посредник» и «Снимок» в игре «Змейка».

pub mod colleagues;
pub mod director;

use std::collections::{HashSet, VecDeque};

use snake_core::{Cell, Direction, rules};

pub use colleagues::Event;
pub use director::{Director, Memento};

/// Хранитель (Caretaker): кольцевой буфер контрольных точек.
pub struct Checkpoints {
    slots: VecDeque<Memento>,
    capacity: usize,
}

impl Checkpoints {
    pub fn new(capacity: usize) -> Self {
        Self { slots: VecDeque::new(), capacity: capacity.max(1) }
    }

    /// Сохраняет снимок; самый старый вытесняется при переполнении.
    pub fn push(&mut self, m: Memento) -> Option<Memento> {
        let evicted = (self.slots.len() == self.capacity).then(|| self.slots.pop_front()).flatten();
        self.slots.push_back(m);
        evicted
    }

    pub fn latest(&self) -> Option<&Memento> {
        self.slots.back()
    }

    pub fn labels(&self) -> Vec<String> {
        self.slots.iter().map(Memento::label).collect()
    }
}

/// Игрок-бот. `careful = false` — жадно к ближайшей еде; `true` — ещё и
/// отказывается от шагов, после которых змейке не хватает места.
pub fn choose(game: &Director, careful: bool) -> Option<Direction> {
    let board = game.board();
    let body = game.body();
    let head = body[0];
    let food: Vec<Cell> = game.food().collect();
    let room = |d: Direction| {
        let start = head.step(d);
        let mut seen = HashSet::from([start]);
        let mut queue = VecDeque::from([start]);
        while let Some(c) = queue.pop_front() {
            for n in Direction::ALL.map(|d| c.step(d)) {
                if board.contains(n) && !body[..body.len() - 1].contains(&n) && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        seen.len()
    };
    let safe: Vec<Direction> = Direction::ALL
        .into_iter()
        .filter(|&d| d != game.heading().opposite() && rules::check_move(&board, body, head.step(d)).is_ok())
        .filter(|&d| !careful || room(d) > body.len())
        .collect();
    let dist = |d: Direction| {
        let c = head.step(d);
        food.iter().map(|f| (f.x - c.x).abs() + (f.y - c.y).abs()).min().unwrap_or(0)
    };
    safe.into_iter().min_by_key(|&d| dist(d))
}

#[cfg(test)]
mod tests {
    use snake_core::Board;

    use super::*;

    fn run(game: &mut Director, ticks: u32, careful: bool) {
        for _ in 0..ticks {
            if let Some(d) = choose(game, careful) {
                game.turn(d);
            }
            game.tick();
            if game.is_over() {
                break;
            }
        }
    }

    #[test]
    fn eating_fans_out_through_mediator() {
        let mut game = Director::new(Board::new(12, 8), 3, 3);
        while game.score() == 0 {
            if let Some(d) = choose(&game, true) {
                game.turn(d);
            }
            game.tick();
        }
        let tick = format!("ход {:>3}:", game.tick_no());
        let routes: Vec<&String> = game.routes.iter().filter(|r| r.starts_with(&tick)).collect();
        let kinds: Vec<&str> =
            routes.iter().map(|r| r.split(": ").nth(1).unwrap().split(['(', ' ']).next().unwrap()).collect();
        assert_eq!(kinds, ["HeadMoved", "FoodEaten", "ScoreChanged", "Grew", "FoodPlaced", "Achievement"]);
        assert_eq!(game.sounds(), ["хрум", "фанфары"]);
        assert_eq!(game.food().count(), 3, "еда пополнена");
    }

    #[test]
    fn restore_returns_exact_state_and_replay_is_identical() {
        let mut game = Director::new(Board::new(14, 9), 5, 3);
        run(&mut game, 25, true);
        let m = game.save();
        run(&mut game, 30, true);
        let after = (game.tick_no(), game.score(), game.body().to_vec());
        game.restore(&m);
        assert_eq!(game.tick_no(), m.tick());
        run(&mut game, 30, true);
        assert_eq!((game.tick_no(), game.score(), game.body().to_vec()), after);
    }

    #[test]
    fn caretaker_evicts_oldest() {
        let game = Director::new(Board::new(10, 6), 1, 1);
        let mut cp = Checkpoints::new(2);
        assert!(cp.push(game.save()).is_none());
        assert!(cp.push(game.save()).is_none());
        assert!(cp.push(game.save()).is_some());
        assert_eq!(cp.labels().len(), 2);
    }
}
