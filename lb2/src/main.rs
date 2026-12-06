use std::collections::BTreeMap;

use lb2::{AsciiTheme, BlockTheme, FoodKind, FoodRegistry, OutlineTheme, Scene, ThemeFactory};
use snake_core::{Board, Cell, Direction, Rng};

fn main() {
    println!("=== Прототип: реестр образцов еды ===");
    let mut registry = FoodRegistry::standard();
    for name in registry.names() {
        println!("  {name:<8} {}", registry.get(name).expect("имя из реестра").describe());
    }

    println!("\nНовые образцы без новых типов: копия существующего образца с изменённым параметром");
    let mega = registry.get("cherry").expect("cherry есть").boosted(3);
    let deadly = registry.get("poison").expect("poison есть").boosted(2);
    println!("  mega_cherry = cherry.boosted(3) → {}", mega.describe());
    println!("  deadly      = poison.boosted(2) → {}", deadly.describe());
    registry.register("mega_cherry", mega);
    registry.register("deadly", deadly);

    let early = registry.spawn("cherry", Cell::new(2, 2)).expect("cherry есть");
    registry.register("cherry", registry.get("cherry").expect("cherry есть").boosted(2));
    let late = registry.spawn("cherry", Cell::new(3, 3)).expect("cherry есть");
    println!("\nКопии независимы от образца и друг от друга:");
    println!("  вишня до замены образца   {} в {}", early.points(), early.cell());
    println!("  вишня после замены образца {} в {}", late.points(), late.cell());

    println!("\n=== Прототип: поле 26×14 заполняется копиями образцов ===");
    let mix =
        [("apple", 8), ("banana", 5), ("cherry", 4), ("mega_cherry", 1), ("golden", 2), ("poison", 3), ("deadly", 1)];
    let mut scene = Scene::new(Board::new(26, 14), 5, Direction::Right);
    let placed = scene.scatter(&registry, &mix, 60, &mut Rng::seeded(2026));
    let mut by_kind: BTreeMap<FoodKind, (usize, i32)> = BTreeMap::new();
    for item in &scene.food {
        let e = by_kind.entry(item.kind()).or_default();
        e.0 += 1;
        e.1 += item.points();
    }
    println!("Размещено объектов: {placed}");
    for (kind, (n, pts)) in &by_kind {
        println!("  {:<7} {n:>3} шт., сумма очков {pts:>4}", format!("{kind:?}"));
    }

    println!("\n=== Абстрактная фабрика: одна сцена — три семейства оформления ===");
    let themes: [&dyn ThemeFactory; 3] = [&AsciiTheme, &BlockTheme, &OutlineTheme];
    for theme in themes {
        println!("\nТема «{}»:\n{}", theme.name(), scene.render(theme));
    }
}
