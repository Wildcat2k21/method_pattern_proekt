use std::collections::BTreeMap;
use std::thread;
use std::time::Instant;

use lb15::{Bot, Outcome, ThreadPool, evaluate_pooled, evaluate_sequential, play};

const SEEDS: u64 = 24;

fn main() {
    let cores = thread::available_parallelism().map_or(1, |n| n.get());
    println!("Доступно ядер: {cores}");

    println!("\n=== Пул из 3 потоков: 8 задач, обещания результата ===");
    let mut pool = ThreadPool::new(3);
    let promises: Vec<_> = (1..=8u64).map(|seed| pool.submit(move || play(Bot::Cautious, seed))).collect();
    println!("Задачи поставлены в очередь; main не ждал ни одной партии");
    for p in promises {
        let o = p.wait();
        println!("  seed {:>2}: счёт {:>3}, ходов {:>4}  [{}]", o.seed, o.score, o.ticks, o.worker);
    }
    let done = pool.shutdown().to_vec();
    println!("Задач выполнено потоками pool-1..3: {done:?} (сумма {})", done.iter().sum::<usize>());

    let jobs: Vec<(Bot, u64)> = Bot::ALL.iter().flat_map(|&b| (0..SEEDS).map(move |s| (b, s))).collect();
    println!("\n=== Оценка ботов: партий {} (ботов {}, зёрен {SEEDS}) ===", jobs.len(), Bot::ALL.len());

    let start = Instant::now();
    let reference = evaluate_sequential(&jobs);
    let base = start.elapsed();
    println!("  последовательно:          {:>7.1} мс", base.as_secs_f64() * 1e3);

    let key = |v: &[Outcome]| v.iter().map(|o| (o.bot, o.seed, o.score, o.ticks)).collect::<Vec<_>>();
    let mut sizes = vec![1, 2, 4, 8];
    if cores > 8 {
        sizes.push(cores);
    }
    let mut last_load = Vec::new();
    for size in sizes {
        let mut pool = ThreadPool::new(size);
        let start = Instant::now();
        let results = evaluate_pooled(&pool, &jobs);
        let took = start.elapsed();
        last_load = pool.shutdown().to_vec();
        println!(
            "  пул {size:>2} {:<8}        {:>7.1} мс, ускорение ×{:.1}, результаты совпадают: {}",
            if size == 1 { "поток:" } else { "потоков:" },
            took.as_secs_f64() * 1e3,
            base.as_secs_f64() / took.as_secs_f64(),
            key(&results) == key(&reference)
        );
    }
    println!("  распределение задач в последнем пуле: {last_load:?}");

    println!("\n=== Итоги по ботам (одинаковы при любом числе потоков) ===");
    let mut by_bot: BTreeMap<String, Vec<&Outcome>> = BTreeMap::new();
    for o in &reference {
        by_bot.entry(format!("{:?}", o.bot)).or_default().push(o);
    }
    for (bot, games) in by_bot {
        let n = games.len() as f64;
        let avg = games.iter().map(|o| f64::from(o.score)).sum::<f64>() / n;
        let max = games.iter().map(|o| o.score).max().unwrap_or(0);
        let ticks = games.iter().map(|o| f64::from(o.ticks)).sum::<f64>() / n;
        println!("  {bot:<9} средний счёт {avg:>5.1}, максимум {max:>3}, ходов в среднем {ticks:>6.1}");
    }
}
