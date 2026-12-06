//! ЛР2. Порождающие паттерны «Абстрактная фабрика» и «Прототип» в игре «Змейка».

pub mod food;
pub mod theme;

use snake_core::{Board, Cell, Direction, Rng, TextCanvas, rules};

pub use food::{FoodKind, FoodPrototype, FoodRegistry, Fruit, Poison, TimedBonus};
pub use theme::{AsciiTheme, BlockTheme, OutlineTheme, ThemeFactory};

/// Состояние поля, которое нужно нарисовать.
#[derive(Debug)]
pub struct Scene {
    pub board: Board,
    pub snake: Vec<Cell>,
    pub dir: Direction,
    pub walls: Vec<Cell>,
    pub food: Vec<Box<dyn FoodPrototype>>,
}

impl Scene {
    /// Поле с рамкой-стеной внутри по краям, змейкой в центре и пустой едой.
    pub fn new(board: Board, snake_len: usize, dir: Direction) -> Self {
        let walls = board
            .cells()
            .filter(|c| c.x == 0 || c.y == 0 || c.x == board.width - 1 || c.y == board.height - 1)
            .collect();
        let snake = rules::initial_snake(&board, snake_len, dir);
        Self { board, snake, dir, walls, food: Vec::new() }
    }

    /// Раскладывает `count` объектов: имя образца выбирается по весам `mix`,
    /// клетка — случайная свободная. Возвращает, сколько удалось разместить.
    pub fn scatter(&mut self, registry: &FoodRegistry, mix: &[(&str, usize)], count: usize, rng: &mut Rng) -> usize {
        let total: usize = mix.iter().map(|&(_, w)| w).sum();
        let mut placed = 0;
        for _ in 0..count {
            let occupied: Vec<Cell> =
                self.snake.iter().chain(&self.walls).copied().chain(self.food.iter().map(|f| f.cell())).collect();
            let Some(cell) = rng.pick(&rules::free_cells(&self.board, &occupied)) else { break };
            let mut roll = rng.below(total);
            let name = mix
                .iter()
                .find(|&&(_, w)| {
                    let hit = roll < w;
                    roll = roll.saturating_sub(w);
                    hit
                })
                .map(|&(n, _)| n)
                .expect("roll < total");
            if let Some(item) = registry.spawn(name, cell) {
                self.food.push(item);
                placed += 1;
            }
        }
        placed
    }

    /// Рисует сцену продуктами одного семейства, полученными из фабрики.
    pub fn render(&self, theme: &dyn ThemeFactory) -> TextCanvas {
        let (skin, food, terrain) = (theme.snake_skin(), theme.food_style(), theme.terrain());
        let mut canvas = TextCanvas::new(self.board);
        for cell in self.board.cells() {
            canvas.put(cell, terrain.empty());
        }
        for &cell in &self.walls {
            canvas.put(cell, terrain.wall());
        }
        for item in &self.food {
            canvas.put(item.cell(), food.glyph(item.kind()));
        }
        let last = self.snake.len().saturating_sub(1);
        for (i, &cell) in self.snake.iter().enumerate() {
            let glyph = match i {
                0 => skin.head(self.dir),
                i if i == last => skin.tail(),
                _ => skin.body(),
            };
            canvas.put(cell, glyph);
        }
        canvas
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn clone_is_independent_from_prototype() {
        let mut registry = FoodRegistry::standard();
        let first = registry.spawn("cherry", Cell::new(3, 4)).unwrap();
        registry.register("cherry", registry.get("cherry").unwrap().boosted(2));
        let second = registry.spawn("cherry", Cell::new(5, 6)).unwrap();
        assert_eq!((first.points(), first.cell()), (3, Cell::new(3, 4)));
        assert_eq!((second.points(), second.cell()), (6, Cell::new(5, 6)));
        assert_eq!(registry.get("cherry").unwrap().cell(), Cell::new(0, 0));
    }

    #[test]
    fn unknown_prototype_gives_none() {
        assert!(FoodRegistry::standard().spawn("melon", Cell::new(1, 1)).is_none());
    }

    #[test]
    fn scatter_fills_free_cells_without_overlap() {
        let registry = FoodRegistry::standard();
        let mut scene = Scene::new(Board::new(12, 8), 3, Direction::Right);
        let free = 10 * 6 - 3;
        let placed = scene.scatter(&registry, &[("apple", 1), ("poison", 1)], 100, &mut Rng::seeded(1));
        assert_eq!(placed, free);
        let cells: HashSet<Cell> = scene.food.iter().map(|f| f.cell()).collect();
        assert_eq!(cells.len(), free);
        assert!(cells.iter().all(|c| !scene.walls.contains(c) && !scene.snake.contains(c)));
    }

    #[test]
    fn each_theme_family_uses_distinct_glyphs() {
        let kinds = [FoodKind::Apple, FoodKind::Cherry, FoodKind::Banana, FoodKind::Golden, FoodKind::Poison];
        let themes: [&dyn ThemeFactory; 3] = [&AsciiTheme, &BlockTheme, &OutlineTheme];
        for theme in themes {
            let (skin, food, terrain) = (theme.snake_skin(), theme.food_style(), theme.terrain());
            let mut glyphs: Vec<char> = kinds.iter().map(|&k| food.glyph(k)).collect();
            glyphs.extend([skin.body(), skin.tail(), terrain.empty(), terrain.wall()]);
            glyphs.extend(Direction::ALL.map(|d| skin.head(d)));
            let unique: HashSet<char> = glyphs.iter().copied().collect();
            assert_eq!(unique.len(), glyphs.len(), "тема {}", theme.name());
        }
    }
}
