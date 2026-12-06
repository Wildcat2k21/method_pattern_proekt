//! Агрегат «Партия»: решает, какие события породить в ответ на команду, и
//! восстанавливает своё состояние, применяя события по порядку.

use snake_core::{Board, Cell, Direction, Rng, Snake, TextCanvas, rules};

use crate::event::Event;

#[derive(Clone, Debug, Default)]
pub struct GameState {
    pub player: String,
    pub board: Option<Board>,
    pub snake: Option<Snake>,
    pub food: Option<Cell>,
    pub tick: u32,
    pub score: u32,
    pub ended: Option<String>,
}

impl GameState {
    /// Применение события. Никакой случайности и проверок: событие — уже факт.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::GameStarted { player, width, height } => {
                let board = Board::new(*width, *height);
                self.player = player.clone();
                self.snake = Some(Snake::new(&board, 3, Direction::Right));
                self.board = Some(board);
            }
            Event::FoodSpawned { cell } => self.food = Some(*cell),
            Event::Turned { dir, .. } => {
                if let Some(s) = &mut self.snake {
                    s.turn(*dir);
                }
            }
            Event::Moved { tick, head } => {
                let grow = self.food == Some(*head);
                if let Some(s) = &mut self.snake {
                    s.advance_to(*head, grow);
                }
                self.tick = *tick;
            }
            Event::FoodEaten { .. } => {
                self.score += 1;
                self.food = None;
            }
            Event::GameEnded { tick, reason } => {
                self.tick = *tick;
                self.ended = Some(reason.clone());
            }
        }
    }

    /// Состояние партии на ходу `until` (или конечное) — «путешествие во времени».
    pub fn replay<'a>(events: impl IntoIterator<Item = &'a Event>, until: Option<u32>) -> Self {
        let mut s = Self::default();
        for e in events {
            let tick = match e {
                Event::Turned { tick, .. } | Event::Moved { tick, .. } | Event::FoodEaten { tick, .. } => *tick,
                Event::GameEnded { tick, .. } => *tick,
                _ => 0,
            };
            if until.is_some_and(|u| tick > u) {
                break;
            }
            s.apply(e);
        }
        s
    }

    pub fn render(&self) -> Option<TextCanvas> {
        let (board, snake) = (self.board?, self.snake.as_ref()?);
        let mut c = TextCanvas::new(board);
        if let Some(f) = self.food {
            c.put(f, '*');
        }
        for (i, &cell) in snake.body().iter().enumerate() {
            c.put(cell, if i == 0 { '@' } else { 'o' });
        }
        Some(c)
    }
}

/// Команды к агрегату.
pub enum Command {
    Start { player: String, board: Board },
    Turn(Direction),
    Tick,
}

/// Обработка команды: проверка по текущему состоянию и решение, какие события
/// произошли. Случайность (место еды) используется только здесь, а результат
/// фиксируется событием `FoodSpawned`, поэтому повтор истории детерминирован.
pub fn decide(state: &GameState, cmd: Command, rng: &mut Rng) -> Result<Vec<Event>, String> {
    if let Some(reason) = &state.ended {
        return Err(format!("партия окончена: {reason}"));
    }
    match cmd {
        Command::Start { player, board } => {
            if state.board.is_some() {
                return Err("партия уже начата".into());
            }
            let snake = Snake::new(&board, 3, Direction::Right);
            let food = rng.pick(&rules::free_cells(&board, snake.body())).ok_or("нет места для еды")?;
            Ok(vec![
                Event::GameStarted { player, width: board.width, height: board.height },
                Event::FoodSpawned { cell: food },
            ])
        }
        Command::Turn(dir) => {
            let snake = state.snake.as_ref().ok_or("партия не начата")?;
            Ok(rules::turn(snake.dir(), dir).map(|dir| Event::Turned { tick: state.tick, dir }).into_iter().collect())
        }
        Command::Tick => {
            let (board, snake) = (state.board.ok_or("партия не начата")?, state.snake.as_ref().ok_or("нет змейки")?);
            let tick = state.tick + 1;
            let next = snake.next_head();
            if let Err(c) = rules::check_move(&board, snake.body(), next) {
                return Ok(vec![Event::GameEnded { tick, reason: format!("{c:?}") }]);
            }
            let mut events = vec![Event::Moved { tick, head: next }];
            if state.food == Some(next) {
                events.push(Event::FoodEaten { tick, cell: next });
                let mut grown = snake.clone();
                grown.advance_to(next, true);
                if let Some(cell) = rng.pick(&rules::free_cells(&board, grown.body())) {
                    events.push(Event::FoodSpawned { cell });
                }
            }
            Ok(events)
        }
    }
}
