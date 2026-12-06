use std::fs;

use lb14::{
    FileRepository, GameResult, InMemoryRepository, Player, PlayerMapper, Repository, ResultMapper, ScoreService,
    simulate,
};

/// Один и тот же сценарий для любой пары репозиториев.
fn season<P: Repository<Player>, R: Repository<GameResult>>(service: &mut ScoreService<P, R>) {
    let roster = [("ann", (12, 8)), ("bob", (16, 10)), ("eve", (20, 12)), ("Ann", (10, 6))];
    for (name, board) in roster {
        match service.register(name, board) {
            Ok(id) => println!("  зарегистрирован {name:<4} id={id}, поле {}×{}", board.0, board.1),
            Err(e) => println!("  отказ: {e}"),
        }
    }
    for round in 0..4 {
        for name in ["ann", "bob", "eve"] {
            let p = service.player_by_name(name).expect("игрок зарегистрирован");
            let outcome = simulate(p.favorite_board, 100 * round + u64::from(p.id));
            service.record(p.id, outcome).expect("результат сохраняется");
        }
    }
}

fn report<P: Repository<Player>, R: Repository<GameResult>>(service: &ScoreService<P, R>) {
    println!("  таблица лидеров (top 5):");
    for (i, (name, score, ticks)) in service.leaderboard(5).iter().enumerate() {
        println!("    {}. {name:<8} {score:>3} очк. за {ticks:>3} ходов", i + 1);
    }
    for p in service.players.all() {
        if let Some(s) = service.summary(p.id) {
            println!(
                "  {:<8} партий {}, лучший {:>2}, средний {:>5.1}, макс. длина {:>2}",
                s.name, s.games, s.best, s.average, s.longest
            );
        }
    }
}

fn main() -> Result<(), String> {
    println!("=== Сервис рекордов на InMemoryRepository ===");
    let mut memory = ScoreService { players: InMemoryRepository::default(), results: InMemoryRepository::default() };
    season(&mut memory);
    report(&memory);

    let dir = std::env::temp_dir();
    let (players_path, results_path) = (dir.join("lb14_players.tsv"), dir.join("lb14_results.tsv"));
    let _ = (fs::remove_file(&players_path), fs::remove_file(&results_path)); // чистый старт демонстрации

    println!("\n=== Тот же сервис на FileRepository (TSV + Data Mapper) ===");
    {
        let mut files = ScoreService {
            players: FileRepository::open(&players_path, PlayerMapper).map_err(|e| e.to_string())?,
            results: FileRepository::open(&results_path, ResultMapper).map_err(|e| e.to_string())?,
        };
        season(&mut files);
        report(&files);
        let same = memory.leaderboard(12) == files.leaderboard(12);
        println!("  результаты совпадают с InMemoryRepository: {same}");
    } // сервис «остановлен», в памяти ничего не осталось

    println!("\nФайл {}:", players_path.display());
    for line in fs::read_to_string(&players_path).map_err(|e| e.to_string())?.lines() {
        println!("  {line}");
    }
    let results = fs::read_to_string(&results_path).map_err(|e| e.to_string())?;
    println!("Файл {} (первые 5 из {} строк):", results_path.display(), results.lines().count());
    for line in results.lines().take(5) {
        println!("  {line}");
    }

    println!("\n=== Перезапуск: репозитории загружаются из файлов ===");
    let mut files = ScoreService {
        players: FileRepository::open(&players_path, PlayerMapper).map_err(|e| e.to_string())?,
        results: FileRepository::open(&results_path, ResultMapper).map_err(|e| e.to_string())?,
    };
    println!("  игроков {}, результатов {}", files.players.all().len(), files.results.all().len());
    let eve = files.player_by_name("eve").ok_or("eve не найдена")?;
    files.rename(eve.id, "eve_pro")?;
    let bob = files.player_by_name("bob").ok_or("bob не найден")?;
    let removed = files.delete_player(bob.id)?;
    println!("  eve → eve_pro; bob удалён вместе с {removed} результатами");
    report(&files);
    println!("Файл игроков после изменений:");
    for line in fs::read_to_string(&players_path).map_err(|e| e.to_string())?.lines() {
        println!("  {line}");
    }
    Ok(())
}
