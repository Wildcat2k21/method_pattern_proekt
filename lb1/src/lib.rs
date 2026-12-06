//! ЛР1. Порождающие паттерны «Строитель» и «Одиночка» в игре «Змейка».

pub mod context;
pub mod settings;

pub use context::{AlreadyInitialized, GameContext, ScoreRecord};
pub use settings::{GameSettings, GameSettingsBuilder, Presets, SettingsError, WallMode};

#[cfg(test)]
mod tests {
    use super::*;
    use snake_core::{Cell, Direction};

    #[test]
    fn builder_uses_defaults_for_missing_steps() {
        let s = GameSettings::builder().player("ann").build().unwrap();
        assert_eq!(s.board().width, 20);
        assert_eq!(s.walls(), WallMode::Solid);
        assert_eq!(s.initial_snake().len(), 3);
    }

    #[test]
    fn builder_reports_each_error() {
        let b = || GameSettings::builder().player("ann");
        assert_eq!(GameSettings::builder().player("  ").build(), Err(SettingsError::EmptyPlayerName));
        assert_eq!(b().board(4, 10).build(), Err(SettingsError::BoardTooSmall { width: 4, height: 10 }));
        assert_eq!(b().board(5, 5).snake(4, Direction::Right).build(), Err(SettingsError::SnakeDoesNotFit { len: 4 }));
        assert_eq!(b().obstacle(Cell::new(20, 0)).build(), Err(SettingsError::ObstacleOutside(Cell::new(20, 0))));
        assert_eq!(b().obstacle(Cell::new(9, 7)).build(), Err(SettingsError::ObstacleOnSnake(Cell::new(9, 7))));
        assert_eq!(b().board(5, 5).food(23).build(), Err(SettingsError::TooMuchFood { requested: 23, free: 22 }));
        assert!(matches!(b().tick(40, 60).build(), Err(SettingsError::SpeedRange { .. })));
    }

    #[test]
    fn presets_are_valid() {
        for preset in [Presets::classic, Presets::arcade, Presets::maze] {
            assert!(preset("bot").is_ok());
        }
    }

    // Единственный тест, который трогает глобальный экземпляр: тесты идут
    // в одном процессе, и `OnceLock` инициализируется только один раз.
    #[test]
    fn context_is_single_and_shared_between_threads() {
        let first = GameContext::init(Presets::classic("ann").unwrap()).unwrap();
        assert_eq!(GameContext::init(Presets::arcade("bob").unwrap()).err(), Some(AlreadyInitialized));
        assert_eq!(GameContext::instance().settings().player(), "ann");

        let addrs: Vec<usize> = (0..4)
            .map(|i| {
                std::thread::spawn(move || {
                    let ctx = GameContext::instance();
                    ctx.submit(&format!("t{i}"), i * 10);
                    ctx as *const GameContext as usize
                })
            })
            .map(|h| h.join().unwrap())
            .collect();
        assert!(addrs.iter().all(|&a| a == first as *const _ as usize));
        assert_eq!(first.top(10).len(), 4);
        assert_eq!(first.top(1)[0].score, 30);
    }
}
