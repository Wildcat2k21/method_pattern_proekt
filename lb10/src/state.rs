//! Паттерн «Состояние»: поведение сеанса на клавиши и ходы зависит от текущего
//! экрана. Каждый экран — отдельный тип, переход — замена объекта состояния.

use snake_core::Direction;

use crate::Session;

/// Клавиши игры.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Enter,
    Pause,
    Menu,
    Arrow(Direction),
}

/// Общий интерфейс состояний. Методы принимают `Box<Self>` и возвращают новое
/// состояние: старое поглощается, поэтому «остаться в двух состояниях сразу» нельзя.
pub trait State {
    fn name(&self) -> &'static str;
    fn on_key(self: Box<Self>, key: Key, s: &mut Session) -> Box<dyn State>;
    fn on_tick(self: Box<Self>, s: &mut Session) -> Box<dyn State>;
}

pub struct Menu;
pub struct Countdown(pub u32);
pub struct Playing;
pub struct Paused;
pub struct GameOver;

impl State for Menu {
    fn name(&self) -> &'static str {
        "Menu"
    }
    fn on_key(self: Box<Self>, key: Key, s: &mut Session) -> Box<dyn State> {
        match key {
            Key::Enter => {
                s.new_game();
                Box::new(Countdown(3))
            }
            _ => self,
        }
    }
    fn on_tick(self: Box<Self>, _: &mut Session) -> Box<dyn State> {
        self
    }
}

impl State for Countdown {
    fn name(&self) -> &'static str {
        "Countdown"
    }
    fn on_key(self: Box<Self>, key: Key, _: &mut Session) -> Box<dyn State> {
        match key {
            Key::Menu => Box::new(Menu),
            _ => self, // во время отсчёта поворачивать нельзя
        }
    }
    fn on_tick(self: Box<Self>, _: &mut Session) -> Box<dyn State> {
        if self.0 <= 1 { Box::new(Playing) } else { Box::new(Countdown(self.0 - 1)) }
    }
}

impl State for Playing {
    fn name(&self) -> &'static str {
        "Playing"
    }
    fn on_key(self: Box<Self>, key: Key, s: &mut Session) -> Box<dyn State> {
        match key {
            Key::Pause => Box::new(Paused),
            Key::Arrow(dir) => {
                s.game.snake.turn(dir);
                self
            }
            _ => self,
        }
    }
    fn on_tick(self: Box<Self>, s: &mut Session) -> Box<dyn State> {
        match s.step() {
            Ok(()) => self,
            Err(_) => Box::new(GameOver),
        }
    }
}

impl State for Paused {
    fn name(&self) -> &'static str {
        "Paused"
    }
    fn on_key(self: Box<Self>, key: Key, _: &mut Session) -> Box<dyn State> {
        match key {
            Key::Pause => Box::new(Playing),
            Key::Menu => Box::new(Menu),
            _ => self,
        }
    }
    fn on_tick(self: Box<Self>, _: &mut Session) -> Box<dyn State> {
        self // время на паузе не идёт
    }
}

impl State for GameOver {
    fn name(&self) -> &'static str {
        "GameOver"
    }
    fn on_key(self: Box<Self>, key: Key, s: &mut Session) -> Box<dyn State> {
        match key {
            Key::Enter => {
                s.new_game();
                Box::new(Countdown(3))
            }
            Key::Menu => Box::new(Menu),
            _ => self,
        }
    }
    fn on_tick(self: Box<Self>, _: &mut Session) -> Box<dyn State> {
        self
    }
}
