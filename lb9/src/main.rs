use lb9::{Checkpoints, Director, choose};
use snake_core::{Board, TextCanvas};

fn draw(game: &Director) -> TextCanvas {
    let mut c = TextCanvas::new(game.board());
    for f in game.food() {
        c.put(f, '*');
    }
    for (i, &cell) in game.body().iter().enumerate() {
        c.put(cell, if i == 0 { '@' } else { 'o' });
    }
    c
}

fn main() {
    let board = Board::new(16, 10);

    println!("=== Посредник: как расходятся события первых двух поеданий ===");
    let mut game = Director::new(board, 12, 3);
    let mut eaten_ticks = Vec::new();
    while eaten_ticks.len() < 2 {
        if let Some(d) = choose(&game, false) {
            game.turn(d);
        }
        let before = game.score();
        game.tick();
        if game.score() > before {
            eaten_ticks.push(game.tick_no());
        }
    }
    for t in &eaten_ticks {
        let prefix = format!("ход {t:>3}:");
        for line in game.routes.iter().filter(|r| r.starts_with(&prefix)) {
            println!("  {line}");
        }
    }
    println!("Звуки: {:?}", game.sounds());

    println!("\n=== Снимок: контрольные точки каждые 20 ходов, «продолжить» после удара ===");
    let mut game = Director::new(board, 12, 3);
    let mut checkpoints = Checkpoints::new(3);
    let mut careful = false;
    let mut continues = 1;
    let mut evicted = 0;
    while game.tick_no() < 400 {
        let newer = checkpoints.latest().is_none_or(|m| game.tick_no() > m.tick());
        if game.tick_no().is_multiple_of(20) && newer {
            evicted += usize::from(checkpoints.push(game.save()).is_some());
        }
        if let Some(d) = choose(&game, careful) {
            game.turn(d);
        }
        game.tick();
        if game.is_over() {
            println!("\nУдар на ходу {}: счёт {}, длина {}", game.tick_no(), game.score(), game.body().len());
            println!("{}", draw(&game));
            println!("Точки в хранилище:");
            for label in checkpoints.labels() {
                println!("  {label}");
            }
            let Some(latest) = checkpoints.latest().filter(|_| continues > 0) else { break };
            continues -= 1;
            game.restore(latest);
            careful = true;
            println!("Продолжаем с «{}», игрок теперь осторожнее", latest.label());
        }
    }
    let state = if game.is_over() { "партия окончена" } else { "ходы закончились" };
    println!("\nИтог ({state}): ход {}, счёт {}, длина {}", game.tick_no(), game.score(), game.body().len());
    println!("Достижения: {:?}", game.achievements().collect::<Vec<_>>());
    println!("Старых точек вытеснено из хранилища (ёмкость 3): {evicted}");
    let count = |s: &str| game.sounds().iter().filter(|&&x| x == s).count();
    println!("Звуков за всё время: хрум {}, фанфары {}, удар {}", count("хрум"), count("фанфары"), count("удар"));
}
