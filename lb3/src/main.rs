use std::fs;
use std::path::Path;

use lb3::{
    BoardView, Gamepad, GamepadAdapter, InputSource, KeyboardAdapter, LegacyKeyboard, MiniMapView, SvgSurface,
    TextSurface, View, World,
};
use snake_core::{Board, Direction, rules};

/// Имитация игрока: куда бы он повернул, глядя на поле (ближе к еде, не в препятствие).
fn player_intent(world: &World) -> Direction {
    let head = world.snake.head();
    let food = world.food.unwrap_or(head);
    let safe = |d: Direction| rules::check_move(&world.board, world.snake.body(), head.step(d)).is_ok();
    Direction::ALL
        .into_iter()
        .filter(|&d| d != world.snake.dir().opposite() && safe(d))
        .min_by_key(|&d| {
            let n = head.step(d);
            (n.x - food.x).abs() + (n.y - food.y).abs()
        })
        .unwrap_or(world.snake.dir())
}

/// Игрок жмёт то стрелки, то WASD — адаптер понимает оба набора скан-кодов.
fn scancode(dir: Direction, tick: u32) -> u8 {
    let arrows = tick.is_multiple_of(2);
    match dir {
        Direction::Up if arrows => LegacyKeyboard::UP,
        Direction::Up => LegacyKeyboard::W,
        Direction::Down if arrows => LegacyKeyboard::DOWN,
        Direction::Down => LegacyKeyboard::S,
        Direction::Left if arrows => LegacyKeyboard::LEFT,
        Direction::Left => LegacyKeyboard::A,
        Direction::Right if arrows => LegacyKeyboard::RIGHT,
        Direction::Right => LegacyKeyboard::D,
    }
}

/// Отклонение стика с «дрожанием руки»; на каждом пятом ходу рука отпущена
/// и стик в мёртвой зоне.
fn stick(dir: Direction, tick: u32) -> (f32, f32) {
    if tick % 5 == 4 {
        return (0.08, -0.11);
    }
    let wobble = [0.05, -0.12, 0.2, -0.04][tick as usize % 4];
    let (dx, dy) = dir.delta();
    (dx as f32 * 0.85 + wobble, dy as f32 * 0.85 - wobble)
}

/// Игровой цикл. `feed` имитирует физическое устройство (кладёт сырые данные
/// в драйвер), а сама игра читает только целевой интерфейс `InputSource`.
fn run<A: InputSource>(world: &mut World, adapter: &mut A, feed: impl Fn(&World, &mut A), ticks: u32) {
    println!("Устройство: {}", adapter.name());
    for _ in 0..ticks {
        feed(world, adapter);
        let input: &mut dyn InputSource = adapter;
        let dir = input.poll();
        let (before_dir, before_score) = (world.snake.dir(), world.score);
        let result = world.tick(dir);
        let turned = world.snake.dir() != before_dir;
        let ate = world.score > before_score;
        if turned || ate || result.is_err() {
            println!(
                "  ход {:>3}: команда {} голова {:<8} {}",
                world.ticks,
                dir.map_or('—', Direction::arrow),
                world.snake.head().to_string(),
                match result {
                    Err(c) => format!("столкновение: {c:?}"),
                    Ok(()) if ate => format!("съедено, счёт {}", world.score),
                    Ok(()) => "поворот".into(),
                }
            );
        }
        if result.is_err() {
            break;
        }
    }
    println!("  итог: ходов {}, счёт {}, длина {}", world.ticks, world.score, world.snake.len());
}

fn main() {
    let board = Board::new(24, 12);

    println!("=== Адаптер 1: клавиатура, скан-коды набора 1 → Direction ===");
    let mut kb_world = World::new(board, 7);
    let mut keyboard = KeyboardAdapter::new(LegacyKeyboard::with_buffer([]));
    run(&mut kb_world, &mut keyboard, |w, kb| kb.device_mut().key_stroke(scancode(player_intent(w), w.ticks)), 40);

    println!("\n=== Адаптер 2: геймпад, аналоговый стик → Direction ===");
    let mut pad_world = World::new(board, 7);
    let mut pad = GamepadAdapter::new(Gamepad::with_samples([]), 0.3);
    run(
        &mut pad_world,
        &mut pad,
        |w, p| {
            let (x, y) = stick(player_intent(w), w.ticks);
            p.device_mut().push_sample(x, y);
        },
        40,
    );

    println!("\n=== Мост: 2 вида × 2 поверхности ===");
    let mut text_views: Vec<Box<dyn View>> = vec![
        Box::new(BoardView::new(Box::new(TextSurface::default()))),
        Box::new(MiniMapView::new(Box::new(TextSurface::default()), 3)),
    ];
    for view in &mut text_views {
        println!("[{}]\n{}\n", view.surface().kind(), view.render(&kb_world));
    }

    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
    let mut svg_views: [(&str, Box<dyn View>); 2] = [
        ("frame_board.svg", Box::new(BoardView::new(Box::new(SvgSurface::new(20))))),
        ("frame_minimap.svg", Box::new(MiniMapView::new(Box::new(SvgSurface::new(20)), 3))),
    ];
    for (file, view) in &mut svg_views {
        let svg = view.render(&kb_world);
        fs::create_dir_all(&docs).expect("каталог docs создаётся");
        fs::write(docs.join(*file), &svg).expect("SVG записывается");
        println!(
            "[{}] lb3/docs/{file}: {} байт, плиток {}",
            view.surface().kind(),
            svg.len(),
            svg.matches("<rect").count() - 1
        );
    }
}
