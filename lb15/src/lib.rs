//! ЛР15. Идиоматический паттерн «Пул потоков» (с очередью «производитель —
//! потребитель» и обещаниями результата) в игре «Змейка»: массовая оценка ботов.

pub mod pool;

use std::collections::{HashSet, VecDeque};

use snake_core::{Board, Cell, Direction, Rng, Snake, rules};

pub use pool::{Promise, ThreadPool};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bot {
    Greedy,
    Cautious,
    Explorer,
}

impl Bot {
    pub const ALL: [Bot; 3] = [Bot::Greedy, Bot::Cautious, Bot::Explorer];
}

/// Итог партии.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub bot: Bot,
    pub seed: u64,
    pub score: u32,
    pub ticks: u32,
    /// Имя потока, на котором сыграна партия.
    pub worker: String,
}

fn room(board: &Board, body: &[Cell], from: Cell) -> usize {
    let blocked: HashSet<Cell> = body[..body.len() - 1].iter().copied().collect();
    let mut seen = HashSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some(c) = queue.pop_front() {
        for d in Direction::ALL {
            let n = c.step(d);
            if board.contains(n) && !blocked.contains(&n) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen.len()
}

/// Одна партия бота на поле 20×12 (до 1500 ходов). Детерминирована по `seed`.
pub fn play(bot: Bot, seed: u64) -> Outcome {
    let board = Board::new(20, 12);
    let mut rng = Rng::seeded(seed);
    let mut snake = Snake::new(&board, 3, Direction::Right);
    let mut food = rng.pick(&rules::free_cells(&board, snake.body()));
    let (mut score, mut ticks) = (0, 0);
    while ticks < 1500 {
        let head = snake.head();
        let target = food.unwrap_or(head);
        let dist = |c: Cell| (c.x - target.x).abs() + (c.y - target.y).abs();
        let safe: Vec<Direction> = Direction::ALL
            .into_iter()
            .filter(|&d| d != snake.dir().opposite() && rules::check_move(&board, snake.body(), head.step(d)).is_ok())
            .collect();
        let choice = match bot {
            Bot::Greedy => safe.iter().copied().min_by_key(|&d| dist(head.step(d))),
            Bot::Cautious => {
                let roomy: Vec<Direction> =
                    safe.iter().copied().filter(|&d| room(&board, snake.body(), head.step(d)) > snake.len()).collect();
                let pool = if roomy.is_empty() { &safe } else { &roomy };
                pool.iter().copied().min_by_key(|&d| dist(head.step(d)))
            }
            // Больше всего свободного места, при равенстве — ближе к еде.
            Bot::Explorer => {
                safe.iter().copied().max_by_key(|&d| (room(&board, snake.body(), head.step(d)), -dist(head.step(d))))
            }
        };
        if let Some(d) = choice {
            snake.turn(d);
        }
        let eats = food == Some(snake.next_head());
        if snake.step(&board, eats).is_err() {
            break;
        }
        ticks += 1;
        if eats {
            score += 1;
            food = rng.pick(&rules::free_cells(&board, snake.body()));
        }
    }
    let worker = std::thread::current().name().unwrap_or("main").to_owned();
    Outcome { bot, seed, score, ticks, worker }
}

/// Все партии последовательно в текущем потоке.
pub fn evaluate_sequential(jobs: &[(Bot, u64)]) -> Vec<Outcome> {
    jobs.iter().map(|&(bot, seed)| play(bot, seed)).collect()
}

/// Все партии в пуле: каждая — задача с обещанием результата.
/// Результаты собираются в исходном порядке задач.
pub fn evaluate_pooled(pool: &ThreadPool, jobs: &[(Bot, u64)]) -> Vec<Outcome> {
    let promises: Vec<Promise<Outcome>> =
        jobs.iter().map(|&(bot, seed)| pool.submit(move || play(bot, seed))).collect();
    promises.into_iter().map(Promise::wait).collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn pool_runs_every_job_exactly_once() {
        let counter = Arc::new(AtomicUsize::new(0));
        let mut pool = ThreadPool::new(3);
        for _ in 0..50 {
            let c = Arc::clone(&counter);
            pool.execute(move || {
                c.fetch_add(1, Ordering::SeqCst);
            });
        }
        let per_worker: usize = pool.shutdown().iter().sum();
        assert_eq!(counter.load(Ordering::SeqCst), 50);
        assert_eq!(per_worker, 50);
    }

    #[test]
    fn promise_returns_result_and_order_is_kept() {
        let pool = ThreadPool::new(4);
        let promises: Vec<Promise<u64>> = (0..20u64).map(|i| pool.submit(move || i * i)).collect();
        let squares: Vec<u64> = promises.into_iter().map(Promise::wait).collect();
        assert_eq!(squares, (0..20u64).map(|i| i * i).collect::<Vec<_>>());
    }

    #[test]
    fn pooled_results_equal_sequential() {
        let jobs: Vec<(Bot, u64)> = Bot::ALL.iter().flat_map(|&b| (0..4).map(move |s| (b, s))).collect();
        let strip = |v: Vec<Outcome>| v.into_iter().map(|o| (o.bot, o.seed, o.score, o.ticks)).collect::<Vec<_>>();
        let pool = ThreadPool::new(3);
        assert_eq!(strip(evaluate_sequential(&jobs)), strip(evaluate_pooled(&pool, &jobs)));
    }

    #[test]
    fn drop_waits_for_queued_jobs() {
        let counter = Arc::new(AtomicUsize::new(0));
        {
            let pool = ThreadPool::new(2);
            for _ in 0..10 {
                let c = Arc::clone(&counter);
                pool.execute(move || {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    c.fetch_add(1, Ordering::SeqCst);
                });
            }
        } // drop: очередь закрыта, рабочие доделали всё
        assert_eq!(counter.load(Ordering::SeqCst), 10);
    }
}
