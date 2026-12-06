//! Паттерн «Команда»: действия игрока и игры — объекты, которые можно выполнить,
//! отменить, сохранить в журнал и воспроизвести.

use std::fmt;

use snake_core::{Cell, Collision, Direction, Rng, Snake, rules};

use crate::Game;

/// Общий интерфейс команд.
pub trait Command: fmt::Debug {
    /// Выполняет команду; `Err` — команда не применима, состояние не изменено.
    fn execute(&mut self, game: &mut Game) -> Result<(), String>;
    /// Возвращает игру в состояние до `execute`.
    fn undo(&mut self, game: &mut Game);
    fn describe(&self) -> String;
    /// Исходный ввод, из которого создана команда: для записи и повтора партии.
    fn input(&self) -> Input;
}

/// Ввод, из которого строятся команды.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Turn(Direction),
    Step,
}

impl Input {
    pub fn into_command(self) -> Box<dyn Command> {
        match self {
            Self::Turn(dir) => Box::new(Turn::new(dir)),
            Self::Step => Box::new(Step::default()),
        }
    }
}

/// Поворот змейки.
#[derive(Debug)]
pub struct Turn {
    pub to: Direction,
    before: Option<Direction>,
}

impl Turn {
    pub fn new(to: Direction) -> Self {
        Self { to, before: None }
    }
}

impl Command for Turn {
    fn execute(&mut self, game: &mut Game) -> Result<(), String> {
        let before = game.snake.dir();
        if !game.snake.turn(self.to) {
            return Err(format!("поворот из {} в {} запрещён", before.arrow(), self.to.arrow()));
        }
        self.before = Some(before);
        Ok(())
    }

    fn undo(&mut self, game: &mut Game) {
        if let Some(dir) = self.before.take() {
            game.snake = Snake::from_body(game.snake.body().to_vec(), dir);
        }
    }

    fn describe(&self) -> String {
        format!("поворот {}", self.to.arrow())
    }

    fn input(&self) -> Input {
        Input::Turn(self.to)
    }
}

/// Шаг змейки. Хранит всё, что меняет, чтобы отмена была точной.
#[derive(Debug, Default)]
pub struct Step {
    saved: Option<StepUndo>,
    ate: bool,
}

#[derive(Debug)]
struct StepUndo {
    snake: Snake,
    food: Option<Cell>,
    rng: Rng,
    score: u32,
}

impl Command for Step {
    fn execute(&mut self, game: &mut Game) -> Result<(), String> {
        let next = game.snake.next_head();
        rules::check_move(&game.board, game.snake.body(), next).map_err(|c| match c {
            Collision::Wall => format!("стена в {next}"),
            Collision::Body => format!("тело в {next}"),
        })?;
        self.saved =
            Some(StepUndo { snake: game.snake.clone(), food: game.food, rng: game.rng.clone(), score: game.score });
        self.ate = game.food == Some(next);
        game.snake.advance_to(next, self.ate);
        if self.ate {
            game.score += 1;
            game.respawn_food();
        }
        game.ticks += 1;
        Ok(())
    }

    fn undo(&mut self, game: &mut Game) {
        if let Some(s) = self.saved.take() {
            game.snake = s.snake;
            game.food = s.food;
            game.rng = s.rng;
            game.score = s.score;
            game.ticks -= 1;
        }
    }

    fn describe(&self) -> String {
        if self.ate { "шаг, съедено".into() } else { "шаг".into() }
    }

    fn input(&self) -> Input {
        Input::Step
    }
}

/// Запись журнала: номер и команда.
#[derive(Debug)]
pub struct Record {
    pub seq: usize,
    pub command: Box<dyn Command>,
}

/// Инициатор (Invoker): выполняет команды и ведёт журнал для отмены.
#[derive(Debug, Default)]
pub struct History {
    done: Vec<Record>,
    next_seq: usize,
}

impl History {
    pub fn run(&mut self, game: &mut Game, mut command: Box<dyn Command>) -> Result<(), String> {
        command.execute(game)?;
        self.next_seq += 1;
        self.done.push(Record { seq: self.next_seq, command });
        Ok(())
    }

    /// Отменяет последние `n` команд; возвращает их описания в порядке отмены.
    pub fn rewind(&mut self, game: &mut Game, n: usize) -> Vec<String> {
        let mut undone = Vec::new();
        for _ in 0..n {
            let Some(mut rec) = self.done.pop() else { break };
            rec.command.undo(game);
            undone.push(format!("#{} {}", rec.seq, rec.command.describe()));
        }
        undone
    }

    pub fn len(&self) -> usize {
        self.done.len()
    }

    pub fn is_empty(&self) -> bool {
        self.done.is_empty()
    }

    /// Итератор по журналу; двусторонний, поэтому доступен и `.rev()`.
    pub fn iter(&self) -> HistoryIter<'_> {
        HistoryIter { records: &self.done, front: 0, back: self.done.len() }
    }

    /// Запись партии: ввод выполненных команд в исходном порядке.
    pub fn recording(&self) -> Vec<Input> {
        self.iter().map(|r| r.command.input()).collect()
    }
}

/// Итератор журнала команд.
pub struct HistoryIter<'a> {
    records: &'a [Record],
    front: usize,
    back: usize,
}

impl<'a> Iterator for HistoryIter<'a> {
    type Item = &'a Record;

    fn next(&mut self) -> Option<Self::Item> {
        (self.front < self.back).then(|| {
            self.front += 1;
            &self.records[self.front - 1]
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.back - self.front;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for HistoryIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        (self.front < self.back).then(|| {
            self.back -= 1;
            &self.records[self.back]
        })
    }
}

impl ExactSizeIterator for HistoryIter<'_> {}

impl<'a> IntoIterator for &'a History {
    type Item = &'a Record;
    type IntoIter = HistoryIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
