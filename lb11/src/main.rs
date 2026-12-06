use std::collections::BTreeMap;

use lb11::{
    Adaptive, Borderless, Cautious, Classic, GameMode, Greedy, PathFinder, Play, RandomSafe, Strategy, TimeAttack,
};
use snake_core::Rng;

const SEEDS: u64 = 30;

fn main() {
    let modes: [&dyn GameMode; 3] = [&Classic, &Borderless, &TimeAttack];
    println!("=== Шаблонный метод: режимы различаются только хуками ===");
    for m in modes {
        let b = m.board();
        println!(
            "  {:<11} поле {}×{}, края {:<7} еды {}, лимит {:>4} ходов, очки за еду на 50-м ходу: {}",
            m.name(),
            b.width,
            b.height,
            if m.wrap() { "сквозь," } else { "стена," },
            m.food_on_field(),
            m.time_limit(),
            m.points(50)
        );
    }

    println!("\n=== Стратегия × режим: среднее по {SEEDS} партиям (одинаковые зёрна поля) ===");
    let make: [fn() -> Box<dyn Strategy>; 4] =
        [|| Box::new(RandomSafe(Rng::seeded(7))), || Box::new(Greedy), || Box::new(Cautious), || Box::new(PathFinder)];
    println!("  {:<9} {:<11} {:>6} {:>6} {:>6}  причины окончания", "стратегия", "режим", "очки", "макс", "ходов");
    for factory in make {
        for m in modes {
            let mut strategy = factory();
            let reports: Vec<_> = (0..SEEDS).map(|seed| m.play(strategy.as_mut(), seed)).collect();
            let avg = |f: fn(&lb11::Report) -> u32| reports.iter().map(f).sum::<u32>() as f64 / SEEDS as f64;
            let mut ends: BTreeMap<&str, u32> = BTreeMap::new();
            for r in &reports {
                *ends.entry(r.end).or_default() += 1;
            }
            println!(
                "  {:<9} {:<11} {:>6.1} {:>6} {:>6.0}  {}",
                strategy.name(),
                m.name(),
                avg(|r| r.score),
                reports.iter().map(|r| r.score).max().unwrap_or(0),
                avg(|r| r.ticks),
                ends.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ")
            );
        }
    }

    println!("\n=== Стратегия меняется на лету: Adaptive(greedy → bfs при длине ≥ 15) ===");
    let mut adaptive = Adaptive::new(Box::new(Greedy), Box::new(PathFinder), 15);
    let report = Classic.play(&mut adaptive, 4);
    println!("  переключения (ход, стратегия): {:?}", adaptive.switches);
    println!("  итог: {report:?}");
    for (name, mut s) in [("greedy", Box::new(Greedy) as Box<dyn Strategy>), ("bfs", Box::new(PathFinder))] {
        println!("  для сравнения {name:<6} на том же поле: {:?}", Classic.play(s.as_mut(), 4));
    }
}
