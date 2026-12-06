//! ЛР13. Паттерн распределённых систем Event Sourcing в игре «Змейка».

pub mod aggregate;
pub mod event;
pub mod projection;

use snake_core::{Board, Direction, Rng, rules};

pub use aggregate::{Command, GameState, decide};
pub use event::{Event, EventStore, Record};
pub use projection::{Heatmap, Leaderboard, PlayerStats, Projection};

/// Сервис игры: команда → состояние из истории → решение → новые события в журнал.
pub fn play_game(store: &mut EventStore, player: &str, board: Board, seed: u64, max_ticks: u32) -> Result<u32, String> {
    let game = store.next_game_id();
    let mut rng = Rng::seeded(seed);
    let mut handle = |store: &mut EventStore, cmd: Command| -> Result<(), String> {
        // Состояние не хранится: каждый раз восстанавливается из потока событий.
        let state = GameState::replay(store.stream(game), None);
        let events = decide(&state, cmd, &mut rng)?;
        store.append(game, events).map_err(|e| e.to_string())
    };
    handle(store, Command::Start { player: player.into(), board })?;
    for _ in 0..max_ticks {
        let state = GameState::replay(store.stream(game), None);
        if state.ended.is_some() {
            break;
        }
        if let Some(dir) = bot(&state) {
            handle(store, Command::Turn(dir))?;
        }
        handle(store, Command::Tick)?;
    }
    Ok(game)
}

/// Игрок-бот: поворот к еде, если он безопасен.
fn bot(s: &GameState) -> Option<Direction> {
    let (board, snake, food) = (s.board?, s.snake.as_ref()?, s.food?);
    let head = snake.head();
    Direction::ALL
        .into_iter()
        .filter(|&d| d != snake.dir().opposite() && rules::check_move(&board, snake.body(), head.step(d)).is_ok())
        .min_by_key(|&d| {
            let n = head.step(d);
            (n.x - food.x).abs() + (n.y - food.y).abs()
        })
        .filter(|&d| d != snake.dir())
}

#[cfg(test)]
mod tests {
    use snake_core::Cell;

    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("lb13_{name}_{}.log", std::process::id()))
    }

    #[test]
    fn record_text_format_roundtrips() {
        let events = [
            Event::GameStarted { player: "ann".into(), width: 10, height: 6 },
            Event::FoodSpawned { cell: Cell::new(3, 4) },
            Event::Turned { tick: 2, dir: Direction::Left },
            Event::Moved { tick: 3, head: Cell::new(-1, 0) },
            Event::FoodEaten { tick: 3, cell: Cell::new(3, 4) },
            Event::GameEnded { tick: 9, reason: "Wall".into() },
        ];
        for (i, event) in events.into_iter().enumerate() {
            let r = Record { seq: i as u64 + 1, game: 7, event };
            assert_eq!(r.to_string().parse::<Record>(), Ok(r));
        }
        assert!("1;1;Teleported;x=1".parse::<Record>().is_err());
    }

    #[test]
    fn store_survives_restart_and_projections_match() {
        let path = temp("restart");
        let mut store = EventStore::create(&path).unwrap();
        play_game(&mut store, "ann", Board::new(10, 6), 1, 300).unwrap();
        play_game(&mut store, "bob", Board::new(10, 6), 2, 300).unwrap();
        let before =
            Leaderboard::rebuild(store.all()).top().into_iter().map(|(p, s)| (p.to_owned(), s)).collect::<Vec<_>>();
        let reopened = EventStore::open(&path).unwrap();
        assert_eq!(reopened.all(), store.all());
        let after =
            Leaderboard::rebuild(reopened.all()).top().into_iter().map(|(p, s)| (p.to_owned(), s)).collect::<Vec<_>>();
        assert_eq!(before, after);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn replay_is_deterministic_and_supports_time_travel() {
        let path = temp("travel");
        let mut store = EventStore::create(&path).unwrap();
        let g = play_game(&mut store, "eve", Board::new(12, 7), 3, 200).unwrap();
        let end = GameState::replay(store.stream(g), None);
        let mid = GameState::replay(store.stream(g), Some(end.tick / 2));
        assert!(end.ended.is_some());
        assert_eq!(mid.tick, end.tick / 2);
        assert!(mid.score <= end.score);
        assert!(mid.ended.is_none());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn ended_game_rejects_commands() {
        let mut s = GameState::default();
        s.apply(&Event::GameEnded { tick: 1, reason: "Wall".into() });
        assert!(decide(&s, Command::Tick, &mut Rng::seeded(0)).is_err());
    }
}
