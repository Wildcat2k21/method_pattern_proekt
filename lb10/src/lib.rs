//! ЛР10. Поведенческие паттерны «Наблюдатель» и «Состояние» в игре «Змейка».

pub mod observer;
pub mod state;

use snake_core::{Board, Cell, Collision, Direction, Rng, Snake, rules};

pub use observer::{Commentator, EventBus, GameEvent, HighScore, Observer, Stats, TransitionLog};
pub use state::{Countdown, GameOver, Key, Menu, Paused, Playing, State};

/// Модель одной партии.
pub struct Game {
    pub board: Board,
    pub snake: Snake,
    pub food: Option<Cell>,
    pub score: u32,
}

/// Контекст (Context) паттерна «Состояние» и субъект «Наблюдателя».
pub struct Session {
    state: Option<Box<dyn State>>,
    pub game: Game,
    pub bus: EventBus,
    pub tick: u32,
    games: u32,
    rng: Rng,
}

impl Session {
    pub fn new(board: Board, seed: u64) -> Self {
        let game = Game { board, snake: Snake::new(&board, 3, Direction::Right), food: None, score: 0 };
        Self { state: Some(Box::new(Menu)), game, bus: EventBus::default(), tick: 0, games: 0, rng: Rng::seeded(seed) }
    }

    pub fn state_name(&self) -> &'static str {
        self.state.as_ref().map_or("?", |s| s.name())
    }

    /// Нажатие клавиши: решает текущее состояние.
    pub fn key(&mut self, key: Key) {
        self.transition(|state, s| state.on_key(key, s));
    }

    /// Такт времени: решает текущее состояние.
    pub fn tick(&mut self) {
        self.tick += 1;
        self.transition(|state, s| state.on_tick(s));
    }

    fn transition(&mut self, f: impl FnOnce(Box<dyn State>, &mut Session) -> Box<dyn State>) {
        let old = self.state.take().expect("состояние есть всегда, кроме момента перехода");
        let from = old.name();
        let new = f(old, self);
        let to = new.name();
        self.state = Some(new);
        if from != to {
            self.bus.publish(&GameEvent::StateChanged { tick: self.tick, from, to });
        }
    }

    pub(crate) fn new_game(&mut self) {
        let board = self.game.board;
        self.game = Game { board, snake: Snake::new(&board, 3, Direction::Right), food: None, score: 0 };
        self.game.food = self.rng.pick(&rules::free_cells(&board, self.game.snake.body()));
        self.games += 1;
        self.bus.publish(&GameEvent::GameStarted { game_no: self.games });
    }

    pub(crate) fn step(&mut self) -> Result<(), Collision> {
        let g = &mut self.game;
        let eats = g.food == Some(g.snake.next_head());
        if let Err(c) = g.snake.step(&g.board, eats) {
            let reason = match c {
                Collision::Wall => "стена".to_owned(),
                Collision::Body => "своё тело".to_owned(),
            };
            let score = g.score;
            self.bus.publish(&GameEvent::GameOver { tick: self.tick, score, reason });
            return Err(c);
        }
        if eats {
            g.score += 1;
            g.food = self.rng.pick(&rules::free_cells(&g.board, g.snake.body()));
            let event = GameEvent::FoodEaten { tick: self.tick, score: g.score, length: g.snake.len() };
            self.bus.publish(&event);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    fn session() -> Session {
        Session::new(Board::new(10, 6), 1)
    }

    #[test]
    fn transitions_follow_state_machine() {
        let mut s = session();
        let mut path = vec![s.state_name()];
        let mut step = |s: &mut Session, f: &dyn Fn(&mut Session)| {
            f(s);
            path.push(s.state_name());
        };
        step(&mut s, &|s| s.key(Key::Pause)); // в меню пауза ничего не делает
        step(&mut s, &|s| s.key(Key::Enter));
        for _ in 0..3 {
            step(&mut s, &|s| s.tick());
        }
        step(&mut s, &|s| s.key(Key::Pause));
        step(&mut s, &|s| s.tick()); // на паузе время стоит
        step(&mut s, &|s| s.key(Key::Pause));
        step(&mut s, &|s| s.key(Key::Arrow(Direction::Up)));
        while s.state_name() == "Playing" {
            s.tick();
        }
        path.push(s.state_name());
        assert_eq!(
            path,
            [
                "Menu",
                "Menu",
                "Countdown",
                "Countdown",
                "Countdown",
                "Playing",
                "Paused",
                "Paused",
                "Playing",
                "Playing",
                "GameOver"
            ]
        );
    }

    #[test]
    fn paused_game_does_not_move() {
        let mut s = session();
        s.key(Key::Enter);
        (0..3).for_each(|_| s.tick());
        s.key(Key::Pause);
        let head = s.game.snake.head();
        (0..10).for_each(|_| s.tick());
        assert_eq!(s.game.snake.head(), head);
    }

    #[test]
    fn observers_receive_events_and_dropped_ones_are_forgotten() {
        let mut s = session();
        let log = Rc::new(RefCell::new(TransitionLog::default()));
        let stats = Rc::new(RefCell::new(Stats::default()));
        let dynamic = |o: Rc<RefCell<dyn Observer>>| o;
        let (log_dyn, stats_dyn) = (dynamic(log.clone()), dynamic(stats.clone()));
        s.bus.subscribe(&log_dyn);
        s.bus.subscribe(&stats_dyn);
        s.key(Key::Enter);
        assert_eq!(log.borrow().lines.len(), 1);
        assert_eq!(stats.borrow().games, 1);

        s.bus.unsubscribe(&log_dyn);
        drop((stats_dyn, stats));
        assert_eq!(s.bus.subscriber_count(), 0);
        (0..3).for_each(|_| s.tick());
        assert_eq!(log.borrow().lines.len(), 1, "отписанный не получает событий");
    }
}
