//! Паттерн «Абстрактная фабрика»: согласованные семейства элементов оформления поля.

use snake_core::Direction;

use crate::food::FoodKind;

/// Как рисуется змейка.
pub trait SnakeSkin {
    fn head(&self, dir: Direction) -> char;
    fn body(&self) -> char;
    fn tail(&self) -> char;
}

/// Как рисуется еда каждого типа.
pub trait FoodStyle {
    fn glyph(&self, kind: FoodKind) -> char;
}

/// Как рисуются пустые клетки и стены.
pub trait Terrain {
    fn empty(&self) -> char;
    fn wall(&self) -> char;
}

/// Абстрактная фабрика: создаёт все три продукта одного семейства.
/// Рендерер работает только с этим трейтом, поэтому смешать «ASCII-змейку»
/// с «блочной» стеной невозможно — оба продукта приходят из одной фабрики.
pub trait ThemeFactory {
    fn name(&self) -> &'static str;
    fn snake_skin(&self) -> Box<dyn SnakeSkin>;
    fn food_style(&self) -> Box<dyn FoodStyle>;
    fn terrain(&self) -> Box<dyn Terrain>;
}

// ---- Семейство 1: классический ASCII (работает в любом терминале) ----

pub struct AsciiTheme;
struct AsciiSkin;
struct AsciiFood;
struct AsciiTerrain;

impl ThemeFactory for AsciiTheme {
    fn name(&self) -> &'static str {
        "ascii"
    }
    fn snake_skin(&self) -> Box<dyn SnakeSkin> {
        Box::new(AsciiSkin)
    }
    fn food_style(&self) -> Box<dyn FoodStyle> {
        Box::new(AsciiFood)
    }
    fn terrain(&self) -> Box<dyn Terrain> {
        Box::new(AsciiTerrain)
    }
}

impl SnakeSkin for AsciiSkin {
    fn head(&self, dir: Direction) -> char {
        match dir {
            Direction::Up => '^',
            Direction::Down => 'v',
            Direction::Left => '<',
            Direction::Right => '>',
        }
    }
    fn body(&self) -> char {
        'o'
    }
    fn tail(&self) -> char {
        '.'
    }
}

impl FoodStyle for AsciiFood {
    fn glyph(&self, kind: FoodKind) -> char {
        match kind {
            FoodKind::Apple => 'a',
            FoodKind::Cherry => 'c',
            FoodKind::Banana => 'b',
            FoodKind::Golden => '$',
            FoodKind::Poison => 'x',
        }
    }
}

impl Terrain for AsciiTerrain {
    fn empty(&self) -> char {
        ' '
    }
    fn wall(&self) -> char {
        '#'
    }
}

// ---- Семейство 2: блочная графика Unicode ----

pub struct BlockTheme;
struct BlockSkin;
struct BlockFood;
struct BlockTerrain;

impl ThemeFactory for BlockTheme {
    fn name(&self) -> &'static str {
        "block"
    }
    fn snake_skin(&self) -> Box<dyn SnakeSkin> {
        Box::new(BlockSkin)
    }
    fn food_style(&self) -> Box<dyn FoodStyle> {
        Box::new(BlockFood)
    }
    fn terrain(&self) -> Box<dyn Terrain> {
        Box::new(BlockTerrain)
    }
}

impl SnakeSkin for BlockSkin {
    fn head(&self, dir: Direction) -> char {
        match dir {
            Direction::Up => '▲',
            Direction::Down => '▼',
            Direction::Left => '◀',
            Direction::Right => '▶',
        }
    }
    fn body(&self) -> char {
        '■'
    }
    fn tail(&self) -> char {
        '▪'
    }
}

impl FoodStyle for BlockFood {
    fn glyph(&self, kind: FoodKind) -> char {
        match kind {
            FoodKind::Apple => '●',
            FoodKind::Cherry => '♥',
            FoodKind::Banana => '◗',
            FoodKind::Golden => '★',
            FoodKind::Poison => '✖',
        }
    }
}

impl Terrain for BlockTerrain {
    fn empty(&self) -> char {
        '·'
    }
    fn wall(&self) -> char {
        '█'
    }
}

// ---- Семейство 3: контурный стиль ----

pub struct OutlineTheme;
struct OutlineSkin;
struct OutlineFood;
struct OutlineTerrain;

impl ThemeFactory for OutlineTheme {
    fn name(&self) -> &'static str {
        "outline"
    }
    fn snake_skin(&self) -> Box<dyn SnakeSkin> {
        Box::new(OutlineSkin)
    }
    fn food_style(&self) -> Box<dyn FoodStyle> {
        Box::new(OutlineFood)
    }
    fn terrain(&self) -> Box<dyn Terrain> {
        Box::new(OutlineTerrain)
    }
}

impl SnakeSkin for OutlineSkin {
    fn head(&self, dir: Direction) -> char {
        match dir {
            Direction::Up => '△',
            Direction::Down => '▽',
            Direction::Left => '◁',
            Direction::Right => '▷',
        }
    }
    fn body(&self) -> char {
        '□'
    }
    fn tail(&self) -> char {
        '▫'
    }
}

impl FoodStyle for OutlineFood {
    fn glyph(&self, kind: FoodKind) -> char {
        match kind {
            FoodKind::Apple => '○',
            FoodKind::Cherry => '♡',
            FoodKind::Banana => '◌',
            FoodKind::Golden => '☆',
            FoodKind::Poison => '⊗',
        }
    }
}

impl Terrain for OutlineTerrain {
    fn empty(&self) -> char {
        ' '
    }
    fn wall(&self) -> char {
        '▒'
    }
}
