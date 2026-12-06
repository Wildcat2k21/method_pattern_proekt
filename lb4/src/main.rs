use lb4::{EatEvent, Group, LevelNode, Match, Rock, ScoreBuilder, ScoreRule, draw, four_rooms, outline};
use snake_core::{Board, Cell};

/// Путь от корня до листа, занимающего клетку: рекурсивный спуск по `children()`.
fn blocking_path(node: &dyn LevelNode, cell: Cell) -> Option<Vec<String>> {
    if !node.blocks(cell) {
        return None;
    }
    let mut path = vec![node.name()];
    if let Some(rest) = node.children().iter().find_map(|child| blocking_path(child.as_ref(), cell)) {
        path.extend(rest);
    }
    Some(path)
}

fn main() {
    let board = Board::new(30, 16);

    println!("=== Компоновщик: уровень как дерево препятствий ===");
    let mut level = four_rooms(board);
    print!("{}", outline(&level));
    println!("{}", draw(board, &level, &[], None));

    println!("\nОдинаковые операции для листа и для группы:");
    let probes = [
        (Cell::new(0, 7), "левый край"),
        (Cell::new(6, 2), "проём комнаты ЮЗ"),
        (Cell::new(6, 4), "внутри комнаты ЮЗ"),
        (Cell::new(24, 13), "верхняя стена комнаты СВ"),
        (Cell::new(15, 6), "центр"),
    ];
    for (c, note) in probes {
        let path = blocking_path(&level, c).map_or("—".to_owned(), |p| p.join(" → "));
        println!("  blocks({:<8}) = {:<5} {note:<25} {path}", c.to_string(), level.blocks(c));
    }

    let mut extra = Group::new("доп. камни").with(Rock(Cell::new(2, 2))).with(Rock(Cell::new(3, 3)));
    extra.shift(10, 9);
    println!(
        "\nГруппа «доп. камни» после shift(10, 9): {:?}",
        extra.cells().iter().map(ToString::to_string).collect::<Vec<_>>()
    );
    let before = level.cells().len();
    level.items.push(Box::new(extra));
    println!("Клеток в уровне: {before} → {} после добавления группы", level.cells().len());

    println!("\n=== Партия на уровне (бот, поиск пути с проверкой level.blocks) ===");
    let level = four_rooms(board);
    let mut game = Match::new(board, &level, 11);
    let mut events: Vec<EatEvent> = Vec::new();
    for _ in 0..400 {
        match game.tick(&level) {
            Ok(Some(e)) => events.push(e),
            Ok(None) => {}
            Err(cell) => {
                println!("столкновение в {cell}");
                break;
            }
        }
    }
    println!("ходов {}, съедено {}, длина {}", game.tick, events.len(), game.snake.len());
    println!("{}", draw(board, &level, game.snake.body(), game.food));

    println!("\n=== Декоратор: одни и те же поедания — разные наборы правил ===");
    let rules: [(&str, Box<dyn ScoreRule>); 5] = [
        ("A", ScoreBuilder::base().build()),
        ("B", ScoreBuilder::base().combo(12, 2).build()),
        ("C", ScoreBuilder::base().combo(12, 2).length_bonus(5).build()),
        ("D", ScoreBuilder::base().combo(12, 2).length_bonus(5).happy_hour(100, 200, 2).build()),
        ("E", ScoreBuilder::base().combo(12, 2).length_bonus(5).happy_hour(100, 200, 2).cap(8).build()),
    ];
    for (id, rule) in &rules {
        println!("  {id}: {}", rule.describe());
    }
    println!("\n  ход  после  длина  цен. |   A   B   C   D   E");
    let mut totals = [0u32; 5];
    for (i, e) in events.iter().enumerate() {
        let pts: Vec<u32> = rules.iter().map(|(_, r)| r.points(e)).collect();
        for (t, p) in totals.iter_mut().zip(&pts) {
            *t += p;
        }
        if i < 12 || i + 3 >= events.len() {
            println!(
                "  {:>3}  {:>5}  {:>5}  {:>4} | {}",
                e.tick,
                e.since_last,
                e.length,
                e.value,
                pts.iter().map(|p| format!("{p:>3}")).collect::<Vec<_>>().join(" ")
            );
        } else if i == 12 {
            println!("  ...");
        }
    }
    println!("  итого{:>18}| {}", "", totals.iter().map(|p| format!("{p:>3}")).collect::<Vec<_>>().join(" "));
}
