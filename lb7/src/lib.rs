//! ЛР7. Поведенческие паттерны «Команда» и «Итератор» в игре «Змейка».

pub mod command;
pub mod segments;

use snake_core::{Board, Cell, Direction, Rng, Snake, TextCanvas, rules};

pub use command::{Command, History, HistoryIter, Input, Record, Step, Turn};
pub use segments::{Segment, SegmentKind, Segments, segments};

/// Получатель (Receiver) команд: состояние партии.
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub board: Board,
    pub snake: Snake,
    pub food: Option<Cell>,
    pub score: u32,
    pub ticks: u32,
    pub rng: Rng,
}

impl Game {
    pub fn new(board: Board, seed: u64) -> Self {
        let mut g = Self {
            board,
            snake: Snake::new(&board, 4, Direction::Right),
            food: None,
            score: 0,
            ticks: 0,
            rng: Rng::seeded(seed),
        };
        g.respawn_food();
        g
    }

    pub fn respawn_food(&mut self) {
        self.food = self.rng.pick(&rules::free_cells(&self.board, self.snake.body()));
    }

    /// Рисует поле; змейка — через итератор сегментов.
    pub fn render(&self) -> TextCanvas {
        let mut canvas = TextCanvas::new(self.board);
        if let Some(f) = self.food {
            canvas.put(f, '*');
        }
        for seg in segments(&self.snake) {
            canvas.put(seg.cell, seg.glyph);
        }
        canvas
    }

    /// Ввод «игрока»: повернуть к еде, если это безопасно, затем шаг.
    pub fn bot_inputs(&self) -> Vec<Input> {
        let head = self.snake.head();
        let food = self.food.unwrap_or(head);
        let safe = |d: Direction| {
            d != self.snake.dir().opposite() && rules::check_move(&self.board, self.snake.body(), head.step(d)).is_ok()
        };
        let best = Direction::ALL.into_iter().filter(|&d| safe(d)).min_by_key(|&d| {
            let n = head.step(d);
            (n.x - food.x).abs() + (n.y - food.y).abs()
        });
        match best {
            Some(d) if d != self.snake.dir() => vec![Input::Turn(d), Input::Step],
            _ => vec![Input::Step],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(game: &mut Game, history: &mut History, rounds: usize) {
        for _ in 0..rounds {
            for input in game.bot_inputs() {
                if history.run(game, input.into_command()).is_err() {
                    return;
                }
            }
        }
    }

    #[test]
    fn undo_restores_every_intermediate_state() {
        let mut game = Game::new(Board::new(12, 8), 4);
        let mut history = History::default();
        let mut states = vec![game.clone()];
        for _ in 0..40 {
            for input in game.bot_inputs() {
                history.run(&mut game, input.into_command()).unwrap();
                states.push(game.clone());
            }
        }
        assert!(game.score > 0, "в партии должна быть съедена еда");
        while !history.is_empty() {
            states.pop();
            history.rewind(&mut game, 1);
            assert_eq!(&game, states.last().unwrap());
        }
    }

    #[test]
    fn rejected_command_is_not_recorded() {
        let mut game = Game::new(Board::new(12, 8), 1);
        let mut history = History::default();
        assert!(history.run(&mut game, Box::new(Turn::new(Direction::Left))).is_err());
        assert!(history.is_empty());
    }

    #[test]
    fn replay_of_recording_gives_same_game() {
        let mut game = Game::new(Board::new(14, 9), 8);
        let mut history = History::default();
        play(&mut game, &mut history, 50);
        let mut copy = Game::new(Board::new(14, 9), 8);
        let mut replay = History::default();
        for input in history.recording() {
            replay.run(&mut copy, input.into_command()).unwrap();
        }
        assert_eq!(copy, game);
    }

    #[test]
    fn history_iterator_is_double_ended() {
        let mut game = Game::new(Board::new(12, 8), 2);
        let mut history = History::default();
        play(&mut game, &mut history, 5);
        let fwd: Vec<usize> = history.iter().map(|r| r.seq).collect();
        let mut back: Vec<usize> = history.iter().rev().map(|r| r.seq).collect();
        back.reverse();
        assert_eq!(fwd, back);
        assert_eq!(history.iter().len(), history.len());
        let mut it = history.iter();
        assert_eq!(it.next().map(|r| r.seq), Some(1));
        assert_eq!(it.next_back().map(|r| r.seq), Some(history.len()));
        assert_eq!(it.len(), history.len() - 2);
    }

    #[test]
    fn segments_have_roles_and_joints() {
        // Голова (2,2) ← (1,2) ← (1,1) ← (2,1) ← (3,1): «змейка-крючок».
        let body = [(2, 2), (1, 2), (1, 1), (2, 1), (3, 1)].map(|(x, y)| Cell::new(x, y)).to_vec();
        let snake = Snake::from_body(body, Direction::Right);
        let segs: Vec<Segment> = segments(&snake).collect();
        assert_eq!(segs.iter().map(|s| s.glyph).collect::<String>(), "▶┌└─╴");
        assert_eq!(segs[0].kind, SegmentKind::Head);
        assert_eq!(segs[4].kind, SegmentKind::Tail);
        assert_eq!(segments(&snake).len(), 5);
    }
}
