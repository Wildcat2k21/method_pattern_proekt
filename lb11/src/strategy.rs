//! Паттерн «Стратегия»: алгоритмы выбора направления взаимозаменяемы.

use std::collections::{HashSet, VecDeque};

use snake_core::{Cell, Direction, Rng};

use crate::Arena;

pub trait Strategy {
    fn name(&self) -> &'static str;
    fn choose(&mut self, arena: &Arena) -> Direction;
}

/// Допустимые направления: без разворота и без немедленного столкновения.
fn safe_dirs(a: &Arena) -> Vec<Direction> {
    Direction::ALL.into_iter().filter(|&d| d != a.snake.dir().opposite() && a.is_free(a.target(d))).collect()
}

fn nearest_food_dist(a: &Arena, c: Cell) -> i32 {
    a.food.iter().map(|&f| a.distance(c, f)).min().unwrap_or(0)
}

/// Свободные клетки, достижимые из `from`, если голова встанет туда.
fn room(a: &Arena, from: Cell) -> usize {
    let body = a.snake.body();
    let blocked: HashSet<Cell> = body[..body.len() - 1].iter().copied().collect();
    let mut seen = HashSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some(c) = queue.pop_front() {
        for d in Direction::ALL {
            let n = a.wrap_cell(c.step(d));
            if a.board.contains(n) && !blocked.contains(&n) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen.len()
}

/// Случайное безопасное направление.
pub struct RandomSafe(pub Rng);

impl Strategy for RandomSafe {
    fn name(&self) -> &'static str {
        "random"
    }
    fn choose(&mut self, a: &Arena) -> Direction {
        self.0.pick(&safe_dirs(a)).unwrap_or(a.snake.dir())
    }
}

/// Жадная: шаг, сильнее всего сокращающий расстояние до ближайшей еды.
pub struct Greedy;

impl Strategy for Greedy {
    fn name(&self) -> &'static str {
        "greedy"
    }
    fn choose(&mut self, a: &Arena) -> Direction {
        safe_dirs(a).into_iter().min_by_key(|&d| nearest_food_dist(a, a.target(d))).unwrap_or(a.snake.dir())
    }
}

/// Жадная, но отказывается от шагов в «мешок», где меньше места, чем длина змейки.
pub struct Cautious;

impl Strategy for Cautious {
    fn name(&self) -> &'static str {
        "cautious"
    }
    fn choose(&mut self, a: &Arena) -> Direction {
        let dirs = safe_dirs(a);
        let roomy: Vec<Direction> = dirs.iter().copied().filter(|&d| room(a, a.target(d)) > a.snake.len()).collect();
        let pool = if roomy.is_empty() { dirs } else { roomy };
        pool.into_iter()
            .min_by_key(|&d| (nearest_food_dist(a, a.target(d)), -(room(a, a.target(d)) as i64)))
            .unwrap_or(a.snake.dir())
    }
}

/// Поиск в ширину до ближайшей еды; если путь опасен или его нет — самое просторное направление.
pub struct PathFinder;

impl Strategy for PathFinder {
    fn name(&self) -> &'static str {
        "bfs"
    }
    fn choose(&mut self, a: &Arena) -> Direction {
        let body: HashSet<Cell> = a.snake.body().iter().copied().collect();
        let mut seen = HashSet::from([a.snake.head()]);
        let mut queue: VecDeque<(Cell, Direction)> =
            safe_dirs(a).into_iter().map(|d| (a.target(d), d)).filter(|&(c, _)| seen.insert(c)).collect();
        while let Some((c, first)) = queue.pop_front() {
            if a.food.contains(&c) {
                if room(a, a.target(first)) > a.snake.len() {
                    return first;
                }
                break;
            }
            for d in Direction::ALL {
                let n = a.wrap_cell(c.step(d));
                if a.board.contains(n) && !body.contains(&n) && seen.insert(n) {
                    queue.push_back((n, first));
                }
            }
        }
        safe_dirs(a).into_iter().max_by_key(|&d| room(a, a.target(d))).unwrap_or(a.snake.dir())
    }
}

/// Контекст, меняющий стратегию на лету: пока змейка короткая — жадная (быстро
/// к еде), когда длинная — осторожный поиск пути.
pub struct Adaptive {
    short: Box<dyn Strategy>,
    long: Box<dyn Strategy>,
    threshold: usize,
    using_long: bool,
    pub switches: Vec<(u32, &'static str)>,
}

impl Adaptive {
    pub fn new(short: Box<dyn Strategy>, long: Box<dyn Strategy>, threshold: usize) -> Self {
        Self { short, long, threshold, using_long: false, switches: Vec::new() }
    }
}

impl Strategy for Adaptive {
    fn name(&self) -> &'static str {
        "adaptive"
    }
    fn choose(&mut self, a: &Arena) -> Direction {
        let want_long = a.snake.len() >= self.threshold;
        if want_long != self.using_long {
            self.using_long = want_long;
            let now = if want_long { self.long.name() } else { self.short.name() };
            self.switches.push((a.tick, now));
        }
        if self.using_long { self.long.choose(a) } else { self.short.choose(a) }
    }
}
