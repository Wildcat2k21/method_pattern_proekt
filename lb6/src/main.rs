use std::rc::Rc;

use lb6::{
    CachedLeaderboard, Entry, GuardedLeaderboard, LazyLeaderboard, Leaderboard, Network, RemoteLeaderboard, ticks_word,
};

/// HUD игры: каждый ход показывает лидера и ничего не знает о заместителях.
fn hud_line(board: &dyn Leaderboard) -> String {
    let top = board.top(3);
    top.iter().map(|e| format!("{} {}", e.player, e.score)).collect::<Vec<_>>().join(" | ")
}

/// 40 ходов партии по 150 мс; на каждом ходу HUD запрашивает таблицу.
fn session(title: &str, board: &dyn Leaderboard, net: &Network) {
    let start = (net.requests.get(), net.busy_ms.get(), net.now_ms.get());
    let mut last = String::new();
    for tick in 1..=40 {
        net.advance(150);
        let line = hud_line(board);
        if line != last || tick == 40 {
            println!("  ход {tick:>2}: {line}");
            last = line;
        }
    }
    println!(
        "  {title}: запросов к серверу {}, время в сети {} мс из {} мс партии",
        net.requests.get() - start.0,
        net.busy_ms.get() - start.1,
        net.now_ms.get() - start.2
    );
}

fn main() {
    println!("=== Без заместителя: HUD обращается к серверу напрямую ===");
    let net = Rc::new(Network::default());
    let direct = RemoteLeaderboard::connect(Rc::clone(&net));
    session("напрямую", &direct, &net);

    println!("\n=== Кеширующий заместитель (TTL 2000 мс) ===");
    let net = Rc::new(Network::default());
    let cached = CachedLeaderboard::new(RemoteLeaderboard::connect(Rc::clone(&net)), Rc::clone(&net), 2000);
    session("через кеш", &cached, &net);
    println!("  попаданий в кеш: {}", cached.hits.get());

    println!("\n=== Виртуальный заместитель: подключение по первому требованию ===");
    let net = Rc::new(Network::default());
    let lazy = LazyLeaderboard::new(Rc::clone(&net));
    println!("  игра запущена, меню открыто: подключений {}, connected = {}", net.connects.get(), lazy.is_connected());
    println!("  игрок открыл «Рекорды»: {}", hud_line(&lazy));
    println!(
        "  подключений {}, connected = {}, прошло {} мс",
        net.connects.get(),
        lazy.is_connected(),
        net.now_ms.get()
    );
    println!("  повторный просмотр: {}", hud_line(&lazy));
    println!("  подключений {} (повторно не подключается)", net.connects.get());

    println!("\n=== Защищающий заместитель + кеш + ленивое подключение ===");
    let net = Rc::new(Network::default());
    let board =
        GuardedLeaderboard::new(CachedLeaderboard::new(LazyLeaderboard::new(Rc::clone(&net)), Rc::clone(&net), 2000));
    let submissions = [
        Entry::new("zoe", 72, 260, 41),
        Entry::new("h4cker", 9999, 120, 30),
        Entry::new("speedy", 40, 3, 5),
        Entry::new("", 10, 50, 8),
        Entry::new("max", 58, 190, 260),
        Entry::new("kim", 66, 240, 37),
    ];
    for e in submissions {
        let label = format!(
            "{}: {} очк., {}, длина {}",
            if e.player.is_empty() { "«»" } else { &e.player },
            e.score,
            ticks_word(e.ticks),
            e.length
        );
        match board.submit(e) {
            Ok(()) => println!("  {:<44} ← {label}", "принято"),
            Err(err) => println!("  {:<44} ← {label}", err.to_string()),
        }
    }
    println!("  отклонено без обращения к серверу: {}", board.blocked.borrow().len());
    println!("  подключений {}, запросов {}", net.connects.get(), net.requests.get());
    println!("\n  Таблица рекордов (top 5):");
    for (i, e) in board.top(5).iter().enumerate() {
        println!("    {}. {:<6} {:>3}", i + 1, e.player, e.score);
    }
}
