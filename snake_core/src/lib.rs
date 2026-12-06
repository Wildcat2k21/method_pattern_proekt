//! Предметная область варианта 10 «Игра „Змейка“» без игрового движка.
//!
//! Модули `grid` и `rules` перенесены из ядра (`src/core`) игры `snake_game` на Bevy:
//! там они уже были отделены от ECS. Лабораторные работы строят паттерны поверх
//! этих типов, поэтому собираются за секунды и не зависят от Bevy.

pub mod canvas;
pub mod grid;
pub mod rng;
pub mod rules;
pub mod snake;

pub use canvas::TextCanvas;
pub use grid::{Board, Cell, Direction};
pub use rng::Rng;
pub use rules::{Collision, SpeedRules};
pub use snake::Snake;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turn_forbids_reverse_and_repeat() {
        assert_eq!(rules::turn(Direction::Up, Direction::Left), Some(Direction::Left));
        assert_eq!(rules::turn(Direction::Up, Direction::Down), None);
        assert_eq!(rules::turn(Direction::Up, Direction::Up), None);
    }

    #[test]
    fn tail_cell_is_not_blocking() {
        let board = Board::new(5, 5);
        let body = [Cell::new(2, 2), Cell::new(1, 2), Cell::new(1, 1), Cell::new(2, 1)];
        assert_eq!(rules::check_move(&board, &body, Cell::new(2, 1)), Ok(()));
        assert_eq!(rules::check_move(&board, &body, Cell::new(1, 1)), Err(Collision::Body));
        assert_eq!(rules::check_move(&board, &body, Cell::new(5, 2)), Err(Collision::Wall));
    }

    #[test]
    fn snake_moves_grows_and_hits_wall() {
        let board = Board::new(5, 5);
        let mut s = Snake::new(&board, 3, Direction::Right);
        assert_eq!(s.body(), [Cell::new(2, 2), Cell::new(1, 2), Cell::new(0, 2)]);
        assert_eq!(s.step(&board, true), Ok(Cell::new(3, 2)));
        assert_eq!(s.len(), 4);
        assert!(!s.turn(Direction::Left));
        assert_eq!(s.step(&board, false), Ok(Cell::new(4, 2)));
        assert_eq!(s.step(&board, false), Err(Collision::Wall));
        assert_eq!(s.head(), Cell::new(4, 2));
    }

    #[test]
    fn rng_is_reproducible() {
        let (mut a, mut b) = (Rng::seeded(7), Rng::seeded(7));
        assert!((0..100).all(|_| a.below(10) == b.below(10)));
    }

    #[test]
    fn canvas_prints_top_row_first() {
        let mut c = TextCanvas::new(Board::new(2, 2));
        c.put(Cell::new(0, 1), '@');
        assert_eq!(c.to_string(), "┌──┐\n│@·│\n│··│\n└──┘");
    }
}
