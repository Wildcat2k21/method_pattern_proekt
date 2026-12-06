//! Паттерн «Наблюдатель»: игра публикует события, подписчики реагируют на них,
//! не будучи известны игре заранее.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Событие, о котором оповещаются подписчики.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameEvent {
    StateChanged { tick: u32, from: &'static str, to: &'static str },
    GameStarted { game_no: u32 },
    FoodEaten { tick: u32, score: u32, length: usize },
    GameOver { tick: u32, score: u32, reason: String },
}

pub trait Observer {
    fn notify(&mut self, event: &GameEvent);
}

/// Субъект (Subject). Хранит слабые ссылки: подписчик, которого удалили,
/// перестаёт получать события без явной отписки.
#[derive(Default)]
pub struct EventBus {
    subscribers: Vec<Weak<RefCell<dyn Observer>>>,
    pub delivered: u32,
}

impl EventBus {
    pub fn subscribe(&mut self, observer: &Rc<RefCell<dyn Observer>>) {
        self.subscribers.push(Rc::downgrade(observer));
    }

    pub fn unsubscribe(&mut self, observer: &Rc<RefCell<dyn Observer>>) {
        let target = Rc::downgrade(observer);
        self.subscribers.retain(|w| !w.ptr_eq(&target));
    }

    pub fn publish(&mut self, event: &GameEvent) {
        // Мёртвые ссылки (подписчик удалён) выбрасываются по ходу рассылки.
        self.subscribers.retain(|w| match w.upgrade() {
            Some(observer) => {
                observer.borrow_mut().notify(event);
                true
            }
            None => false,
        });
        self.delivered += 1;
    }

    pub fn subscriber_count(&self) -> usize {
        self.subscribers.iter().filter(|w| w.strong_count() > 0).count()
    }
}

// ---- Конкретные наблюдатели ----

/// Журнал переходов между экранами.
#[derive(Default)]
pub struct TransitionLog {
    pub lines: Vec<String>,
}

impl Observer for TransitionLog {
    fn notify(&mut self, event: &GameEvent) {
        if let GameEvent::StateChanged { tick, from, to } = event {
            self.lines.push(format!("такт {tick:>3}: {from} → {to}"));
        }
    }
}

/// Лучший результат за сеанс.
#[derive(Default)]
pub struct HighScore {
    pub best: u32,
    pub broken_at: Vec<u32>,
    pub scores: Vec<u32>,
}

impl Observer for HighScore {
    fn notify(&mut self, event: &GameEvent) {
        if let GameEvent::GameOver { score, .. } = *event {
            self.scores.push(score);
            if score > self.best {
                self.best = score;
                self.broken_at.push(score);
            }
        }
    }
}

/// Статистика сеанса.
#[derive(Default, Debug)]
pub struct Stats {
    pub games: u32,
    pub food: u32,
    pub longest: usize,
}

impl Observer for Stats {
    fn notify(&mut self, event: &GameEvent) {
        match *event {
            GameEvent::GameStarted { .. } => self.games += 1,
            GameEvent::FoodEaten { length, .. } => {
                self.food += 1;
                self.longest = self.longest.max(length);
            }
            _ => {}
        }
    }
}

/// «Комментатор» трансляции: подписывается и отписывается во время сеанса.
#[derive(Default)]
pub struct Commentator {
    pub said: Vec<String>,
}

impl Observer for Commentator {
    fn notify(&mut self, event: &GameEvent) {
        let line = match event {
            GameEvent::GameStarted { game_no } => format!("Партия №{game_no} началась!"),
            GameEvent::FoodEaten { score, .. } if score % 5 == 0 => format!("Уже {score} очков!"),
            GameEvent::GameOver { score, reason, .. } => format!("Конец: {reason}, итог {score}"),
            _ => return,
        };
        self.said.push(line);
    }
}
