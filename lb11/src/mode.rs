//! Паттерн «Шаблонный метод»: скелет партии один, режимы переопределяют шаги-хуки.

use snake_core::{Board, Rng};

use crate::Arena;
use crate::strategy::Strategy;

/// Итог партии.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub score: u32,
    pub ticks: u32,
    pub length: usize,
    pub end: &'static str,
}

/// Шаги алгоритма, которые различаются у режимов (примитивные операции и хуки).
pub trait GameMode {
    fn name(&self) -> &'static str;
    /// Поле и сквозные ли края — обязательные шаги.
    fn board(&self) -> Board;
    fn wrap(&self) -> bool;
    /// Хуки со значениями по умолчанию.
    fn food_on_field(&self) -> usize {
        1
    }
    fn time_limit(&self) -> u32 {
        2000
    }
    /// Очки за еду, съеденную на ходу `tick`.
    fn points(&self, _tick: u32) -> u32 {
        1
    }
    /// Дополнительное условие окончания (кроме столкновения и лимита времени).
    fn finished(&self, _arena: &Arena) -> Option<&'static str> {
        None
    }
}

/// Шаблонный метод. Объявлен в отдельном трейте с обобщённой реализацией для
/// всех `GameMode`: режим не может его переопределить (конфликт реализаций),
/// то есть метод «финальный», как того требует паттерн.
pub trait Play {
    fn play(&self, strategy: &mut dyn Strategy, seed: u64) -> Report;
}

impl<M: GameMode + ?Sized> Play for M {
    fn play(&self, strategy: &mut dyn Strategy, seed: u64) -> Report {
        // 1. Подготовка — по шагам режима.
        let mut arena = Arena::new(self.board(), self.wrap(), Rng::seeded(seed));
        arena.refill(self.food_on_field());
        let mut score = 0;
        // 2. Игровой цикл — общий для всех режимов.
        let end = loop {
            if arena.tick >= self.time_limit() {
                break "время вышло";
            }
            if let Some(reason) = self.finished(&arena) {
                break reason;
            }
            let dir = strategy.choose(&arena);
            arena.snake.turn(dir);
            match arena.advance() {
                Err(reason) => break reason,
                Ok(true) => {
                    score += self.points(arena.tick);
                    arena.refill(self.food_on_field());
                }
                Ok(false) => {}
            }
        };
        // 3. Итог.
        Report { score, ticks: arena.tick, length: arena.snake.len(), end }
    }
}

// ---- Конкретные режимы ----

/// Классика: стены, одна еда, до столкновения.
pub struct Classic;

impl GameMode for Classic {
    fn name(&self) -> &'static str {
        "classic"
    }
    fn board(&self) -> Board {
        Board::new(16, 10)
    }
    fn wrap(&self) -> bool {
        false
    }
}

/// Без стен: края сквозные, еды три.
pub struct Borderless;

impl GameMode for Borderless {
    fn name(&self) -> &'static str {
        "borderless"
    }
    fn board(&self) -> Board {
        Board::new(16, 10)
    }
    fn wrap(&self) -> bool {
        true
    }
    fn food_on_field(&self) -> usize {
        3
    }
}

/// На время: 300 ходов, пять еды; ранняя еда дороже, длина 40 — досрочная победа.
pub struct TimeAttack;

impl GameMode for TimeAttack {
    fn name(&self) -> &'static str {
        "time-attack"
    }
    fn board(&self) -> Board {
        Board::new(16, 10)
    }
    fn wrap(&self) -> bool {
        false
    }
    fn food_on_field(&self) -> usize {
        5
    }
    fn time_limit(&self) -> u32 {
        300
    }
    fn points(&self, tick: u32) -> u32 {
        1 + (300 - tick.min(300)) / 100
    }
    fn finished(&self, arena: &Arena) -> Option<&'static str> {
        (arena.snake.len() >= 40).then_some("длина 40")
    }
}
