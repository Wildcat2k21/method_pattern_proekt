use std::collections::BTreeMap;
use std::fs;

use lb13::{EventStore, GameState, Heatmap, Leaderboard, PlayerStats, Projection, play_game};
use snake_core::Board;

fn main() -> Result<(), String> {
    let path = std::env::temp_dir().join("lb13_events.log");
    let board = Board::new(14, 8);

    println!("=== Запись: партии пишутся в журнал событий ===");
    {
        let mut store = EventStore::create(&path).map_err(|e| e.to_string())?;
        for (player, seeds) in [("ann", [1, 2]), ("bob", [3, 4]), ("eve", [5, 6])] {
            for seed in seeds {
                let game = play_game(&mut store, player, board, seed, 400)?;
                let state = GameState::replay(store.stream(game), None);
                println!(
                    "  партия {game}: {player}, счёт {:>2}, ходов {:>3}, конец: {}",
                    state.score,
                    state.tick,
                    state.ended.as_deref().unwrap_or("—")
                );
            }
        }
        let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
        let text = fs::read_to_string(store.path()).map_err(|e| e.to_string())?;
        for line in text.lines() {
            *kinds.entry(line.split(';').nth(2).unwrap_or("?")).or_default() += 1;
        }
        println!("Журнал {}: {} событий, {} байт", store.path().display(), store.all().len(), text.len());
        println!("  по типам: {kinds:?}");
        println!("  первые строки файла:");
        for line in text.lines().take(7) {
            println!("    {line}");
        }
    } // хранилище закрыто — «сервис остановлен»

    println!("\n=== Перезапуск: состояние восстанавливается только из журнала ===");
    let store = EventStore::open(&path)?;
    println!("Прочитано событий: {}", store.all().len());

    let leaders = Leaderboard::rebuild(store.all());
    println!("\nПроекция Leaderboard:");
    for (i, (player, score)) in leaders.top().iter().enumerate() {
        println!("  {}. {player:<4} {score:>3}", i + 1);
    }

    let stats = PlayerStats::rebuild(store.all());
    println!("\nПроекция PlayerStats:");
    for (player, s) in &stats.by_player {
        println!(
            "  {player:<4} партий {}, шагов {:>3}, поворотов {:>3}, еды {:>2}, причины конца {:?}",
            s.games, s.moves, s.turns, s.food, s.deaths
        );
    }

    println!("\nНовая проекция Heatmap, построенная по уже существующей истории");
    println!("(цифра — сколько раз здесь съедена еда, X — место гибели):");
    if let Some(map) = Heatmap::rebuild(store.all()).render() {
        println!("{map}");
    }

    println!("\n=== Путешествие во времени: партия 4 на разных ходах ===");
    let end = GameState::replay(store.stream(4), None);
    for t in [5, end.tick / 2, end.tick] {
        let s = GameState::replay(store.stream(4), Some(t));
        let status = s.ended.as_deref().map_or(String::new(), |r| format!(", окончена: {r}"));
        println!("Ход {:>3}: счёт {}, длина {}{status}", s.tick, s.score, s.snake.as_ref().map_or(0, |x| x.len()));
        if let Some(c) = s.render() {
            println!("{c}");
        }
    }
    Ok(())
}
