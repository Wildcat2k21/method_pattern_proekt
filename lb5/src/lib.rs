//! ЛР5. Структурные паттерны «Фасад» и «Приспособленец» в игре «Змейка».

pub mod facade;
pub mod flyweight;
pub mod subsystems;

pub use facade::{SnakeGame, Summary, TickReport};
pub use flyweight::{FoodItem, FoodType, FoodTypeFactory, NaiveFoodItem};
pub use subsystems::FoodField;

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use snake_core::{Board, Collision, Direction};

    use super::*;

    fn temp_file(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("lb5_test_{name}_{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn factory_creates_each_type_once() {
        let mut f = FoodTypeFactory::default();
        let a1 = f.get("apple");
        let a2 = f.get("apple");
        let m = f.get("melon");
        assert!(Rc::ptr_eq(&a1, &a2));
        assert!(!Rc::ptr_eq(&a1, &m));
        assert_eq!(f.created(), 2);
    }

    #[test]
    fn field_with_many_items_shares_five_types() {
        let mut field = FoodField::new(3);
        field.refill(&Board::new(30, 16), &[], 120, 0);
        assert_eq!(field.items().len(), 120);
        assert_eq!(field.factory().created(), 5);
        let refs: usize = field.factory().types().map(|t| Rc::strong_count(t) - 1).sum();
        assert_eq!(refs, 120, "каждый объект держит ссылку, а не копию");
    }

    #[test]
    fn facade_runs_a_game_to_the_wall_and_saves_record() {
        let path = temp_file("wall");
        let mut game = SnakeGame::new(8, 5, 1, path.clone(), 1);
        let mut reports = Vec::new();
        while !game.is_over() {
            reports.push(game.tick());
        }
        assert_eq!(reports.last(), Some(&TickReport::Crashed(Collision::Wall)));
        assert_eq!(game.tick(), TickReport::AlreadyOver);
        let s = game.finish().unwrap();
        assert_eq!(s.previous_best, 0);
        assert_eq!(s.new_record, s.score > 0);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn growth_is_spread_over_ticks() {
        let path = temp_file("growth");
        // На поле 5×5 еда всюду, кроме змейки: каждый ход что-то съедается.
        let mut game = SnakeGame::new(5, 5, 22, path.clone(), 9);
        assert!(game.turn(Direction::Up));
        let mut lengths = Vec::new();
        for _ in 0..2 {
            assert!(matches!(game.tick(), TickReport::Ate { .. }));
            lengths.push(game.frame().matches(['@', 'o']).count());
        }
        assert!(lengths[0] == 4 && lengths[1] >= 5, "{lengths:?}");
        let _ = std::fs::remove_file(path);
    }
}
