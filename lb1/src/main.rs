use std::thread;

use lb1::{GameContext, GameSettings, Presets, WallMode};
use snake_core::{Cell, Direction};

fn main() {
    println!("=== Строитель: готовые режимы (распорядитель Presets) ===");
    let presets =
        [("classic", Presets::classic("ann")), ("arcade", Presets::arcade("bob")), ("maze", Presets::maze("eve"))];
    for (name, settings) in &presets {
        match settings {
            Ok(s) => println!("{name:<8} {s}"),
            Err(e) => println!("{name:<8} ошибка: {e}"),
        }
    }
    let maze = presets[2].1.as_ref().expect("пресет maze корректен");
    println!("\nСтартовое поле режима maze:\n{}", maze.preview());

    println!("\n=== Строитель: пошаговая сборка своего режима ===");
    let custom = GameSettings::builder()
        .player("  zoe  ")
        .board(12, 7)
        .snake(5, Direction::Left)
        .walls(WallMode::Wrap)
        .obstacle(Cell::new(1, 1))
        .obstacle(Cell::new(10, 5))
        .food(4)
        .tick(200, 90)
        .build();
    match &custom {
        Ok(s) => println!("custom   {s}\n{}", s.preview()),
        Err(e) => println!("custom   ошибка: {e}"),
    }

    println!("\n=== Строитель: build() отклоняет несогласованные параметры ===");
    let broken = [
        ("пустое имя", GameSettings::builder().player(" ").build()),
        ("поле 4×4", GameSettings::builder().board(4, 4).build()),
        ("длина 9 на поле 6×6", GameSettings::builder().board(6, 6).snake(9, Direction::Up).build()),
        ("стена на змейке", GameSettings::builder().wall_line(Cell::new(5, 7), 6).build()),
        ("еда 30 на поле 5×6", GameSettings::builder().board(5, 6).food(30).build()),
        ("интервал 40 < 60 мс", GameSettings::builder().tick(40, 60).build()),
    ];
    for (case, result) in broken {
        println!("{case:<22} → {}", result.map(|_| "принято".to_owned()).unwrap_or_else(|e| e.to_string()));
    }

    println!("\n=== Одиночка: глобальный контекст игры ===");
    println!("до init: instance = {:?}", GameContext::try_instance().map(|c| c as *const _));
    let ctx = GameContext::init(Presets::classic("ann").expect("classic корректен")).expect("первая инициализация");
    println!("init(classic)  → {:p}", ctx);
    match GameContext::init(Presets::arcade("bob").expect("arcade корректен")) {
        Ok(_) => println!("init(arcade)   → создан второй экземпляр (ошибка!)"),
        Err(_) => println!("init(arcade)   → отказ: контекст уже создан, настройки не изменились"),
    }
    println!("активный игрок: {}", GameContext::instance().settings().player());

    let players = [("ann", 42), ("bob", 17), ("eve", 58), ("zoe", 33)];
    let handles: Vec<_> = players
        .into_iter()
        .map(|(player, score)| {
            thread::Builder::new()
                .name(format!("партия-{player}"))
                .spawn(move || {
                    let ctx = GameContext::instance();
                    ctx.submit(player, score);
                    (thread::current().name().unwrap_or("?").to_owned(), ctx)
                })
                .expect("поток создаётся")
        })
        .collect();
    for h in handles {
        let (name, addr) = h.join().expect("поток без паники");
        println!("{name:<12} записал результат через instance() = {addr:p}");
    }

    println!("\nОбщая таблица рекордов (top 3):");
    for (i, r) in GameContext::instance().top(3).iter().enumerate() {
        println!("  {}. {:<4} {:>3}", i + 1, r.player, r.score);
    }
}
