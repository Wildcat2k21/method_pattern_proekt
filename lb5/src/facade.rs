//! Паттерн «Фасад»: простой интерфейс к набору подсистем игры.

use std::path::PathBuf;

use snake_core::{Board, Cell, Collision, Direction, Snake, SpeedRules, rules};

use crate::subsystems::{FoodField, HighScoreStore, Renderer, Scoreboard};

/// Что произошло за ход — всё, что нужно знать клиенту.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TickReport {
    Moved,
    Ate { food: &'static str, points: u32 },
    Crashed(Collision),
    AlreadyOver,
}

/// Итог партии.
#[derive(Debug)]
pub struct Summary {
    pub score: u32,
    pub ticks: u32,
    pub length: usize,
    pub previous_best: u32,
    pub new_record: bool,
}

/// Фасад: клиент создаёт игру, поворачивает, делает ходы, получает кадр и итог.
/// Как устроены поле еды, счёт, рекорд, скорость и отрисовка, клиент не знает.
pub struct SnakeGame {
    board: Board,
    snake: Snake,
    food: FoodField,
    score: Scoreboard,
    store: HighScoreStore,
    speed: SpeedRules,
    food_target: usize,
    pending_growth: u32,
    ticks: u32,
    over: bool,
}

impl SnakeGame {
    pub fn new(width: i32, height: i32, food_on_field: usize, best_file: PathBuf, seed: u64) -> Self {
        let board = Board::new(width, height);
        let snake = Snake::new(&board, 3, Direction::Right);
        let mut food = FoodField::new(seed);
        food.refill(&board, snake.body(), food_on_field, 0);
        Self {
            board,
            snake,
            food,
            score: Scoreboard::default(),
            store: HighScoreStore::new(best_file),
            speed: SpeedRules::default(),
            food_target: food_on_field,
            pending_growth: 0,
            ticks: 0,
            over: false,
        }
    }

    pub fn turn(&mut self, dir: Direction) -> bool {
        self.snake.turn(dir)
    }

    pub fn tick(&mut self) -> TickReport {
        if self.over {
            return TickReport::AlreadyOver;
        }
        let next = self.snake.next_head();
        if let Err(c) = self.check(next) {
            self.over = true;
            return TickReport::Crashed(c);
        }
        let eaten = self.food.take(next);
        // Рост откладывается: змейка удлиняется на 1 сегмент за ход, пока счётчик не обнулится.
        self.pending_growth += eaten.as_ref().map_or(0, |f| f.kind.growth);
        let grow = self.pending_growth > 0;
        self.pending_growth -= u32::from(grow);
        self.snake.advance_to(next, grow);
        self.ticks += 1;
        match eaten {
            Some(item) => {
                self.score.record(&item);
                self.food.refill(&self.board, self.snake.body(), self.food_target, self.ticks);
                TickReport::Ate { food: item.kind.name, points: item.kind.points }
            }
            None => TickReport::Moved,
        }
    }

    pub fn is_over(&self) -> bool {
        self.over
    }

    pub fn score(&self) -> u32 {
        self.score.score
    }

    pub fn head(&self) -> Cell {
        self.snake.head()
    }

    pub fn heading(&self) -> Direction {
        self.snake.dir()
    }

    pub fn nearest_food(&self) -> Option<Cell> {
        self.food.nearest(self.snake.head())
    }

    /// Безопасен ли ход в направлении `dir` прямо сейчас.
    pub fn is_safe(&self, dir: Direction) -> bool {
        dir != self.snake.dir().opposite() && self.check(self.snake.head().step(dir)).is_ok()
    }

    /// `check_move` разрешает въезд в клетку хвоста, но при отложенном росте хвост стоит на месте.
    fn check(&self, next: Cell) -> Result<(), Collision> {
        if self.pending_growth > 0 && self.snake.body().last() == Some(&next) {
            return Err(Collision::Body);
        }
        rules::check_move(&self.board, self.snake.body(), next)
    }

    pub fn frame(&self) -> String {
        let hud = format!(
            "Счёт {:>3}  Длина {:>2}  Ход {:>3}  Уровень скорости {} ({} мс)",
            self.score.score,
            self.snake.len(),
            self.ticks,
            self.speed.level(self.score.score),
            self.speed.interval(self.score.score).as_millis()
        );
        Renderer::frame(self.board, &self.snake, self.food.items(), &hud)
    }

    pub fn eaten(&self) -> impl Iterator<Item = (&&'static str, &u32)> {
        self.score.eaten.iter()
    }

    pub fn food_field(&self) -> &FoodField {
        &self.food
    }

    /// Завершает партию: сравнивает с рекордом и сохраняет новый.
    pub fn finish(&mut self) -> std::io::Result<Summary> {
        self.over = true;
        let previous_best = self.store.load();
        let new_record = self.score.score > previous_best;
        if new_record {
            self.store.save(self.score.score)?;
        }
        Ok(Summary { score: self.score.score, ticks: self.ticks, length: self.snake.len(), previous_best, new_record })
    }
}
