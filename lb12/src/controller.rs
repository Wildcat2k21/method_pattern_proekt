//! Контроллеры (Controller): превращают ввод в операции над моделью.

use snake_core::{Direction, rules};

use crate::model::{Change, GameModel, Status};

/// Команда пользователя, независимая от источника ввода.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Turn(Direction),
    Pause,
    Restart,
    Quit,
}

pub trait Controller {
    /// Команды на этот такт.
    fn actions(&mut self, model: &GameModel) -> Vec<Action>;
}

/// Клавиатура: одна строка ввода — один такт. `w a s d` — повороты,
/// `p` — пауза, `r` — новая партия, `q` — выход, пустая строка — просто такт.
pub struct KeyboardController<I: Iterator<Item = String>> {
    lines: I,
}

impl<I: Iterator<Item = String>> KeyboardController<I> {
    pub fn new(lines: I) -> Self {
        Self { lines }
    }

    pub fn parse(line: &str) -> Vec<Action> {
        line.chars()
            .filter_map(|ch| match ch.to_ascii_lowercase() {
                'p' => Some(Action::Pause),
                'r' => Some(Action::Restart),
                'q' => Some(Action::Quit),
                key => Direction::from_key(key).map(Action::Turn),
            })
            .collect()
    }
}

impl<I: Iterator<Item = String>> Controller for KeyboardController<I> {
    fn actions(&mut self, _: &GameModel) -> Vec<Action> {
        match self.lines.next() {
            Some(line) => Self::parse(&line),
            None => vec![Action::Quit], // ввод закончился
        }
    }
}

/// Автопилот: смотрит на модель и «нажимает» поворот к еде.
pub struct AutoPilot;

impl Controller for AutoPilot {
    fn actions(&mut self, model: &GameModel) -> Vec<Action> {
        if model.status() == Status::Over {
            return vec![Action::Restart];
        }
        let snake = model.snake();
        let head = snake.head();
        let Some(food) = model.food() else { return Vec::new() };
        Direction::ALL
            .into_iter()
            .filter(|&d| {
                d != snake.dir().opposite() && rules::check_move(&model.board(), snake.body(), head.step(d)).is_ok()
            })
            .min_by_key(|&d| {
                let n = head.step(d);
                (n.x - food.x).abs() + (n.y - food.y).abs()
            })
            .filter(|&d| d != snake.dir())
            .map(Action::Turn)
            .into_iter()
            .collect()
    }
}

/// Применение команд к модели. Возвращает изменения и признак выхода.
pub fn apply(model: &mut GameModel, actions: &[Action]) -> (Vec<Change>, bool) {
    let mut changes = Vec::new();
    for &a in actions {
        match a {
            Action::Turn(d) => changes.extend(model.turn(d)),
            Action::Pause => changes.extend(model.toggle_pause()),
            Action::Restart => changes.push(model.restart()),
            Action::Quit => return (changes, true),
        }
    }
    (changes, false)
}
