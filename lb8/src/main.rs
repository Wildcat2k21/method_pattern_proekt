use std::collections::{BTreeMap, HashMap};

use lb8::{Chain, ChainBuilder, Food, Outcome, World, apply};
use snake_core::{Board, Cell, Direction, Rng, Snake, TextCanvas, rules};

/// Ситуация: название, тело змейки (голова первая), направление, ходов режима призрака.
type Case = (&'static str, Vec<(i32, i32)>, Direction, u32);

fn arena(seed: u64) -> World {
    let board = Board::new(20, 10);
    let rocks =
        vec![Cell::new(6, 3), Cell::new(6, 4), Cell::new(6, 5), Cell::new(13, 4), Cell::new(13, 5), Cell::new(13, 6)];
    let portals = HashMap::from([(Cell::new(2, 8), Cell::new(19, 1)), (Cell::new(19, 1), Cell::new(2, 8))]);
    let mut world = World {
        board,
        snake: Snake::from_body(vec![Cell::new(9, 2), Cell::new(8, 2), Cell::new(7, 2)], Direction::Right),
        rocks,
        portals,
        food: HashMap::new(),
        ghost_ticks: 0,
    };
    let mut rng = Rng::seeded(seed);
    refill(&mut world, &mut rng);
    world
}

/// Пять яблок, один яд и одна «призрачная» еда на поле.
fn refill(world: &mut World, rng: &mut Rng) {
    let want = [(Food::Apple, 5), (Food::Poison, 1), (Food::Ghost, 1)];
    for (kind, n) in want {
        while world.food.values().filter(|&&f| f == kind).count() < n {
            let mut taken: Vec<Cell> = world.snake.body().to_vec();
            taken.extend(&world.rocks);
            taken.extend(world.portals.keys());
            taken.extend(world.food.keys());
            match rng.pick(&rules::free_cells(&world.board, &taken)) {
                Some(c) => world.food.insert(c, kind),
                None => return,
            };
        }
    }
}

fn draw(world: &World) -> TextCanvas {
    let mut c = TextCanvas::new(world.board);
    for &r in &world.rocks {
        c.put(r, '#');
    }
    for &p in world.portals.keys() {
        c.put(p, 'O');
    }
    for (&cell, food) in &world.food {
        c.put(
            cell,
            match food {
                Food::Apple => 'a',
                Food::Poison => 'x',
                Food::Ghost => 'g',
            },
        );
    }
    for (i, &cell) in world.snake.body().iter().enumerate() {
        c.put(cell, if i == 0 { '@' } else { 'o' });
    }
    c
}

/// Бот спрашивает цепочку о каждом направлении и выбирает безопасный ход к ближайшему яблоку.
fn choose(chain: &Chain, world: &World) -> Direction {
    let apples: Vec<Cell> = world.food.iter().filter(|(_, f)| **f != Food::Poison).map(|(c, _)| *c).collect();
    let dist = |c: Cell| apples.iter().map(|a| (a.x - c.x).abs() + (a.y - c.y).abs()).min().unwrap_or(0);
    Direction::ALL
        .into_iter()
        .filter(|&d| d != world.snake.dir().opposite())
        .filter_map(|d| match chain.resolve(world, d).0 {
            Outcome::Crash(..) | Outcome::Eat(_, Food::Poison) => None,
            Outcome::Move(c) | Outcome::Eat(c, _) => Some((d, dist(c))),
        })
        .min_by_key(|&(_, dist)| dist)
        .map_or(world.snake.dir(), |(d, _)| d)
}

fn main() {
    println!("=== Цепочка обязанностей: одни и те же ситуации, две цепочки ===");
    let base = arena(5);
    println!("{}", draw(&base));
    let cases: [Case; 7] = [
        ("свободная клетка", vec![(9, 2), (8, 2)], Direction::Up, 0),
        ("правый край", vec![(19, 7), (18, 7)], Direction::Right, 0),
        ("портал", vec![(3, 8), (4, 8)], Direction::Left, 0),
        ("левый край → портал", vec![(0, 1), (1, 1)], Direction::Left, 0),
        ("камень", vec![(5, 4), (4, 4)], Direction::Right, 0),
        ("своё тело", vec![(10, 6), (10, 7), (11, 7), (11, 6), (11, 5)], Direction::Right, 0),
        ("своё тело, режим призрака", vec![(10, 6), (10, 7), (11, 7), (11, 6), (11, 5)], Direction::Right, 5),
    ];
    let chains = [("classic", Chain::classic()), ("arcade", Chain::arcade())];
    for (title, body, dir, ghost) in cases {
        let mut w = base.clone();
        w.snake = Snake::from_body(body.into_iter().map(|(x, y)| Cell::new(x, y)).collect(), dir);
        w.ghost_ticks = ghost;
        println!("\n{title}: голова {} {}", w.snake.head(), dir.arrow());
        for (name, chain) in &chains {
            let (outcome, trace) = chain.resolve(&w, dir);
            println!("  {name:<7} {:<52} {}", trace.join(" → "), outcome);
        }
    }

    println!("\n=== Порядок звеньев важен: еда перед камнями ===");
    let mut w = base.clone();
    w.snake = Snake::from_body(vec![Cell::new(5, 4), Cell::new(4, 4)], Direction::Right);
    w.food.insert(Cell::new(6, 4), Food::Apple);
    let wrong = ChainBuilder::new().bounds(false).eating().rocks().body().build();
    for (name, chain) in [("еда→камни", &wrong), ("камни→еда", &chains[0].1)] {
        let (outcome, trace) = chain.resolve(&w, Direction::Right);
        println!("  {name:<10} {:<35} {}", trace.join(" → "), outcome);
    }

    println!("\n=== Партии бота по 300 ходов: кто принимал решения ===");
    for (name, chain) in &chains {
        let mut world = arena(5);
        let mut rng = Rng::seeded(99);
        let mut deciders: BTreeMap<String, u32> = BTreeMap::new();
        let (mut ticks, mut eaten) = (0, 0);
        let mut end = String::from("ходы закончились");
        while ticks < 300 {
            let dir = choose(chain, &world);
            world.snake.turn(dir);
            let (outcome, trace) = chain.resolve(&world, world.snake.dir());
            *deciders.entry(trace.last().copied().unwrap_or("?").to_owned()).or_default() += 1;
            if trace.contains(&"порталы") && world.portals.contains_key(&world.snake.head().step(world.snake.dir()))
            {
                *deciders.entry("(через портал)".into()).or_default() += 1;
            }
            ticks += 1;
            if let Outcome::Crash(..) = outcome {
                end = format!("{outcome} на ходу {ticks}");
                break;
            }
            if matches!(outcome, Outcome::Eat(..)) {
                eaten += 1;
            }
            apply(&mut world, outcome);
            refill(&mut world, &mut rng);
        }
        println!("{name}: съедено {eaten}, длина {}, итог: {end}", world.snake.len());
        println!("  последнее звено цепочки: {deciders:?}");
        println!("{}", draw(&world));
    }
}
