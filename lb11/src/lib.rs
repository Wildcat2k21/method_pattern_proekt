//! ЛР11. Поведенческие паттерны «Стратегия» и «Шаблонный метод» в игре «Змейка».

pub mod mode;
pub mod strategy;

use snake_core::{Board, Cell, Direction, Rng, Snake, rules};

pub use mode::{Borderless, Classic, GameMode, Play, Report, TimeAttack};
pub use strategy::{Adaptive, Cautious, Greedy, PathFinder, RandomSafe, Strategy};

/// Поле партии — то, что видят стратегии и меняет шаблонный метод.
pub struct Arena {
    pub board: Board,
    pub wrap: bool,
    pub snake: Snake,
    pub food: Vec<Cell>,
    pub tick: u32,
    rng: Rng,
}

impl Arena {
    pub fn new(board: Board, wrap: bool, rng: Rng) -> Self {
        Self { board, wrap, snake: Snake::new(&board, 3, Direction::Right), food: Vec::new(), tick: 0, rng }
    }

    /// Клетка с учётом сквозных краёв.
    pub fn wrap_cell(&self, c: Cell) -> Cell {
        if self.wrap { Cell::new(c.x.rem_euclid(self.board.width), c.y.rem_euclid(self.board.height)) } else { c }
    }

    /// Куда попадёт голова при шаге в направлении `d`.
    pub fn target(&self, d: Direction) -> Cell {
        self.wrap_cell(self.snake.head().step(d))
    }

    pub fn is_free(&self, c: Cell) -> bool {
        rules::check_move(&self.board, self.snake.body(), c).is_ok()
    }

    /// Расстояние с учётом сквозных краёв.
    pub fn distance(&self, a: Cell, b: Cell) -> i32 {
        let (mut dx, mut dy) = ((a.x - b.x).abs(), (a.y - b.y).abs());
        if self.wrap {
            dx = dx.min(self.board.width - dx);
            dy = dy.min(self.board.height - dy);
        }
        dx + dy
    }

    pub fn refill(&mut self, target: usize) {
        while self.food.len() < target {
            let mut taken = self.snake.body().to_vec();
            taken.extend(&self.food);
            match self.rng.pick(&rules::free_cells(&self.board, &taken)) {
                Some(c) => self.food.push(c),
                None => return,
            }
        }
    }

    /// Шаг змейки; `Ok(true)` — съедена еда.
    pub fn advance(&mut self) -> Result<bool, &'static str> {
        let next = self.target(self.snake.dir());
        if !self.is_free(next) {
            return Err(if self.board.contains(next) { "своё тело" } else { "стена" });
        }
        let ate = self.food.iter().position(|&f| f == next).map(|i| self.food.swap_remove(i)).is_some();
        self.snake.advance_to(next, ate);
        self.tick += 1;
        Ok(ate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_strategy_and_seed_give_same_report() {
        assert_eq!(Classic.play(&mut Greedy, 3), Classic.play(&mut Greedy, 3));
    }

    #[test]
    fn hooks_change_the_game_without_touching_template() {
        let r = TimeAttack.play(&mut Cautious, 1);
        assert!(r.ticks <= 300);
        assert!(r.score >= r.length as u32 - 3, "ранняя еда даёт больше очка");
        let wrap = Borderless.play(&mut Greedy, 1);
        assert_ne!(wrap.end, "стена", "в режиме без стен о стену не разбиться");
    }

    #[test]
    fn wrap_distance_goes_around() {
        let a = Arena::new(Board::new(10, 6), true, Rng::seeded(0));
        assert_eq!(a.distance(Cell::new(0, 0), Cell::new(9, 5)), 2);
        let b = Arena::new(Board::new(10, 6), false, Rng::seeded(0));
        assert_eq!(b.distance(Cell::new(0, 0), Cell::new(9, 5)), 14);
    }

    #[test]
    fn smarter_strategies_score_more_on_average() {
        let avg = |s: &mut dyn Strategy| (0..20).map(|seed| Classic.play(s, seed).score).sum::<u32>() / 20;
        let (random, greedy, bfs) = (avg(&mut RandomSafe(Rng::seeded(1))), avg(&mut Greedy), avg(&mut PathFinder));
        assert!(random < greedy && greedy < bfs, "{random} {greedy} {bfs}");
    }
}
