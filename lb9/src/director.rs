//! Посредник `Director` и его снимки `Memento`.
//!
//! «Посредник»: коллеги из [`crate::colleagues`] возвращают события, а `Director`
//! решает, кому их передать. «Снимок»: `Director` (создатель) сохраняет и
//! восстанавливает состояние коллег; поля `Memento` закрыты для всех, кроме этого модуля.

use std::collections::VecDeque;

use snake_core::{Board, Cell, Direction};

use crate::colleagues::{AchievementUnit, Event, FoodUnit, ScoreUnit, SnakeUnit, SoundUnit};

pub struct Director {
    board: Board,
    snake: SnakeUnit,
    food: FoodUnit,
    score: ScoreUnit,
    achievements: AchievementUnit,
    sound: SoundUnit,
    tick: u32,
    over: bool,
    /// Журнал маршрутизации: событие → получатели.
    pub routes: Vec<String>,
}

impl Director {
    pub fn new(board: Board, seed: u64, food_target: usize) -> Self {
        let mut d = Self {
            board,
            snake: SnakeUnit::new(&board),
            food: FoodUnit::new(seed),
            score: ScoreUnit::default(),
            achievements: AchievementUnit::default(),
            sound: SoundUnit::default(),
            tick: 0,
            over: false,
            routes: Vec::new(),
        };
        for _ in 0..food_target {
            d.food.place(&d.board, d.snake.snake.body());
        }
        d
    }

    pub fn turn(&mut self, dir: Direction) {
        self.snake.snake.turn(dir);
    }

    /// Ход: змейка делает шаг, дальше события расходятся через посредника.
    pub fn tick(&mut self) -> Vec<Event> {
        if self.over {
            return Vec::new();
        }
        self.tick += 1;
        let first = self.snake.step(&self.board);
        self.dispatch(first)
    }

    /// Маршрутизация: единственное место, где известно, кто на что реагирует.
    fn dispatch(&mut self, first: Event) -> Vec<Event> {
        let mut queue = VecDeque::from([first]);
        let mut all = Vec::new();
        while let Some(ev) = queue.pop_front() {
            let (targets, produced): (&str, Vec<Event>) = match &ev {
                Event::HeadMoved(cell) => ("еда", self.food.take(*cell).into_iter().collect()),
                Event::FoodEaten { points, .. } => {
                    let mut out = vec![self.score.add(*points), self.snake.grow(1)];
                    self.sound.play("хрум");
                    out.extend(self.food.place(&self.board, self.snake.snake.body()));
                    ("счёт, змейка, звук, еда", out)
                }
                Event::ScoreChanged(score) => ("достижения", self.achievements.check(*score, self.snake.snake.len())),
                Event::Grew(len) => ("достижения", self.achievements.check(self.score.score, *len)),
                Event::Achievement(_) => {
                    self.sound.play("фанфары");
                    ("звук", Vec::new())
                }
                Event::Crashed(_) => {
                    self.sound.play("удар");
                    self.over = true;
                    ("звук, конец партии", Vec::new())
                }
                Event::FoodPlaced(_) | Event::Sound(_) => ("—", Vec::new()),
            };
            self.routes.push(format!("ход {:>3}: {:<26} → {targets}", self.tick, ev.to_string()));
            queue.extend(produced);
            all.push(ev);
        }
        all
    }

    pub fn is_over(&self) -> bool {
        self.over
    }
    pub fn tick_no(&self) -> u32 {
        self.tick
    }
    pub fn score(&self) -> u32 {
        self.score.score
    }
    pub fn board(&self) -> Board {
        self.board
    }
    pub fn body(&self) -> &[Cell] {
        self.snake.snake.body()
    }
    pub fn heading(&self) -> Direction {
        self.snake.snake.dir()
    }
    pub fn food(&self) -> impl Iterator<Item = Cell> + '_ {
        self.food.cells.iter().map(|&(c, _)| c)
    }
    pub fn achievements(&self) -> impl Iterator<Item = &&'static str> {
        self.achievements.unlocked.iter()
    }
    pub fn sounds(&self) -> &[&'static str] {
        &self.sound.played
    }

    // ---- Снимок ----

    /// Создатель (Originator): сохраняет состояние игры в непрозрачный снимок.
    pub fn save(&self) -> Memento {
        Memento {
            tick: self.tick,
            snake: self.snake.clone(),
            food: self.food.clone(),
            score: self.score.clone(),
            achievements: self.achievements.clone(),
        }
    }

    /// Восстанавливает состояние из снимка. Звуки — уже прозвучавший вывод,
    /// их снимок не хранит и не откатывает.
    pub fn restore(&mut self, m: &Memento) {
        self.tick = m.tick;
        self.snake = m.snake.clone();
        self.food = m.food.clone();
        self.score = m.score.clone();
        self.achievements = m.achievements.clone();
        self.over = false;
    }
}

/// Снимок. Поля закрыты: хранитель может его хранить и передавать, но не читать
/// и не менять. Наружу видны только метаданные для меню выбора точки.
#[derive(Clone, Debug)]
pub struct Memento {
    tick: u32,
    snake: SnakeUnit,
    food: FoodUnit,
    score: ScoreUnit,
    achievements: AchievementUnit,
}

impl Memento {
    pub fn label(&self) -> String {
        format!("ход {}, счёт {}, длина {}", self.tick, self.score.score, self.snake.snake.len())
    }

    pub fn tick(&self) -> u32 {
        self.tick
    }
}
