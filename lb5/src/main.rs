use std::rc::Rc;

use lb5::{FoodField, NaiveFoodItem, SnakeGame, TickReport};
use snake_core::{Board, Direction};

/// Клиент фасада: решает, куда повернуть, пользуясь только методами `SnakeGame`.
fn steer(game: &mut SnakeGame) {
    let head = game.head();
    let target = game.nearest_food().unwrap_or(head);
    let best = Direction::ALL.into_iter().filter(|&d| game.is_safe(d)).min_by_key(|&d| {
        let n = head.step(d);
        (n.x - target.x).abs() + (n.y - target.y).abs()
    });
    if let Some(d) = best {
        game.turn(d);
    }
}

fn play(game: &mut SnakeGame, max_ticks: u32, verbose: bool) {
    for _ in 0..max_ticks {
        steer(game);
        match game.tick() {
            TickReport::Ate { food, points } if verbose => {
                println!("  съедено {food:<5} +{points}, счёт {}", game.score())
            }
            TickReport::Crashed(c) => {
                println!("  столкновение: {c:?}");
                break;
            }
            _ => {}
        }
    }
}

fn main() -> std::io::Result<()> {
    println!("=== Приспособленец: 60 объектов на поле, 5 типов ===");
    let board = Board::new(30, 16);
    let mut field = FoodField::new(42);
    field.refill(&board, &[], 60, 0);
    println!("Объектов на поле: {}, создано типов фабрикой: {}", field.items().len(), field.factory().created());
    let mut types: Vec<_> = field.factory().types().collect();
    types.sort_by_key(|t| t.points);
    for t in &types {
        println!(
            "  {:<6} '{}' спрайт {} байт, ссылок из объектов поля: {:>2}",
            t.name,
            t.glyph,
            t.sprite.len(),
            Rc::strong_count(t) - 1
        );
    }

    let naive: usize = field.items().iter().map(|i| NaiveFoodItem::from_item(i).heap_size()).sum();
    let shared: usize = types.iter().map(|t| t.heap_size()).sum::<usize>() + std::mem::size_of_val(field.items());
    println!("\nПамять под еду на поле:");
    println!("  без приспособленца:  {naive:>7} байт ({} байт на объект)", naive / field.items().len());
    println!(
        "  с приспособленцем:   {shared:>7} байт ({} байт на объект + 5 типов)",
        std::mem::size_of::<lb5::FoodItem>()
    );
    println!("  экономия: в {:.1} раза", naive as f64 / shared as f64);

    println!("\n=== Фасад: партия через SnakeGame ===");
    let best_file = std::env::temp_dir().join("lb5_best_score.txt");
    let _ = std::fs::remove_file(&best_file); // чистый старт демонстрации
    println!("Файл рекорда: {}", best_file.display());

    println!("\nПартия 1:");
    let mut game = SnakeGame::new(30, 16, 60, best_file.clone(), 42);
    println!("{}", game.frame());
    play(&mut game, 60, true);
    println!("{}", game.frame());
    let s = game.finish()?;
    println!(
        "Итог: счёт {}, ходов {}, длина {}, прежний рекорд {}, новый рекорд: {}",
        s.score, s.ticks, s.length, s.previous_best, s.new_record
    );
    print!("Съедено по типам:");
    for (name, n) in game.eaten() {
        print!(" {name}×{n}");
    }
    println!();

    for (i, seed) in [(2, 7_u64), (3, 2026)] {
        let mut game = SnakeGame::new(30, 16, 60, best_file.clone(), seed);
        play(&mut game, 60, false);
        let s = game.finish()?;
        println!(
            "Партия {i}: счёт {:>3}, прежний рекорд {:>3}, новый рекорд: {}",
            s.score, s.previous_best, s.new_record
        );
    }
    println!("В файле рекорда: {}", std::fs::read_to_string(&best_file)?.trim());
    Ok(())
}
