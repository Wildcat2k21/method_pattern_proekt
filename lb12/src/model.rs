//! Модель (Model): состояние и правила игры. Ничего не знает ни о вводе, ни о выводе:
//! принимает операции и сообщает, что изменилось.

use snake_core::{Board, Cell, Collision, Direction, Rng, Snake, SpeedRules, rules};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    Paused,
    Over,
}

/// Изменение модели — то, на что реагируют представления.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Moved,
    Turned(Direction),
    Ate { score: u32 },
    NewBest(u32),
    Crashed(Collision),
    Paused,
    Resumed,
    Restarted,
}

pub struct GameModel {
    board: Board,
    snake: Snake,
    food: Option<Cell>,
    score: u32,
    best: u32,
    status: Status,
    tick: u32,
    games: u32,
    speed: SpeedRules,
    rng: Rng,
}

impl GameModel {
    pub fn new(board: Board, seed: u64) -> Self {
        let mut m = Self {
            board,
            snake: Snake::new(&board, 3, Direction::Right),
            food: None,
            score: 0,
            best: 0,
            status: Status::Running,
            tick: 0,
            games: 1,
            speed: SpeedRules::default(),
            rng: Rng::seeded(seed),
        };
        m.spawn_food();
        m
    }

    fn spawn_food(&mut self) {
        self.food = self.rng.pick(&rules::free_cells(&self.board, self.snake.body()));
    }

    // ---- Операции (их вызывает контроллер) ----

    pub fn turn(&mut self, dir: Direction) -> Option<Change> {
        (self.status == Status::Running && self.snake.turn(dir)).then_some(Change::Turned(dir))
    }

    pub fn toggle_pause(&mut self) -> Option<Change> {
        match self.status {
            Status::Running => {
                self.status = Status::Paused;
                Some(Change::Paused)
            }
            Status::Paused => {
                self.status = Status::Running;
                Some(Change::Resumed)
            }
            Status::Over => None,
        }
    }

    pub fn restart(&mut self) -> Change {
        self.snake = Snake::new(&self.board, 3, Direction::Right);
        self.score = 0;
        self.tick = 0;
        self.games += 1;
        self.status = Status::Running;
        self.spawn_food();
        Change::Restarted
    }

    /// Такт времени: шаг змейки, если игра идёт.
    pub fn tick(&mut self) -> Vec<Change> {
        if self.status != Status::Running {
            return Vec::new();
        }
        let eats = self.food == Some(self.snake.next_head());
        if let Err(c) = self.snake.step(&self.board, eats) {
            self.status = Status::Over;
            return vec![Change::Crashed(c)];
        }
        self.tick += 1;
        let mut changes = vec![Change::Moved];
        if eats {
            self.score += 1;
            changes.push(Change::Ate { score: self.score });
            if self.score > self.best {
                self.best = self.score;
                changes.push(Change::NewBest(self.best));
            }
            self.spawn_food();
        }
        changes
    }

    // ---- Чтение состояния (для представлений и автопилота) ----

    pub fn board(&self) -> Board {
        self.board
    }
    pub fn snake(&self) -> &Snake {
        &self.snake
    }
    pub fn food(&self) -> Option<Cell> {
        self.food
    }
    pub fn score(&self) -> u32 {
        self.score
    }
    pub fn best(&self) -> u32 {
        self.best
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn tick_no(&self) -> u32 {
        self.tick
    }
    pub fn games(&self) -> u32 {
        self.games
    }
    pub fn interval_ms(&self) -> u128 {
        self.speed.interval(self.score).as_millis()
    }
}
