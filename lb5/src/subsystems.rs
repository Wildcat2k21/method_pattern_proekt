//! Подсистемы игры. Каждая решает одну задачу и ничего не знает о других;
//! согласовывает их фасад [`crate::SnakeGame`].

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;

use snake_core::{Board, Cell, Rng, Snake, TextCanvas, rules};

use crate::flyweight::{FoodItem, FoodTypeFactory};

/// Поле еды: много объектов, разделяющих пять типов-приспособленцев.
pub struct FoodField {
    factory: FoodTypeFactory,
    items: Vec<FoodItem>,
    rng: Rng,
}

impl FoodField {
    const MIX: [(&'static str, usize); 5] = [("apple", 10), ("pear", 6), ("plum", 4), ("melon", 2), ("star", 1)];

    pub fn new(seed: u64) -> Self {
        Self { factory: FoodTypeFactory::default(), items: Vec::new(), rng: Rng::seeded(seed) }
    }

    pub fn items(&self) -> &[FoodItem] {
        &self.items
    }

    pub fn factory(&self) -> &FoodTypeFactory {
        &self.factory
    }

    /// Досыпает еду до `target` объектов в свободные клетки.
    pub fn refill(&mut self, board: &Board, blocked: &[Cell], target: usize, tick: u32) {
        while self.items.len() < target {
            let occupied: Vec<Cell> = blocked.iter().copied().chain(self.items.iter().map(|f| f.cell)).collect();
            let Some(cell) = self.rng.pick(&rules::free_cells(board, &occupied)) else { return };
            let total: usize = Self::MIX.iter().map(|m| m.1).sum();
            let mut roll = self.rng.below(total);
            let name = Self::MIX
                .iter()
                .find(|&&(_, w)| {
                    let hit = roll < w;
                    roll = roll.saturating_sub(w);
                    hit
                })
                .map(|m| m.0)
                .expect("roll < total");
            let kind = self.factory.get(name);
            self.items.push(FoodItem { cell, spawned_at: tick, kind });
        }
    }

    pub fn take(&mut self, cell: Cell) -> Option<FoodItem> {
        let i = self.items.iter().position(|f| f.cell == cell)?;
        Some(self.items.swap_remove(i))
    }

    pub fn nearest(&self, from: Cell) -> Option<Cell> {
        self.items.iter().map(|f| f.cell).min_by_key(|c| (c.x - from.x).abs() + (c.y - from.y).abs())
    }
}

/// Счёт текущей партии.
#[derive(Default)]
pub struct Scoreboard {
    pub score: u32,
    pub eaten: BTreeMap<&'static str, u32>,
}

impl Scoreboard {
    pub fn record(&mut self, item: &FoodItem) {
        self.score += item.kind.points;
        *self.eaten.entry(item.kind.name).or_default() += 1;
    }
}

/// Хранилище рекорда в текстовом файле (формат исходной игры: одно число).
pub struct HighScoreStore {
    path: PathBuf,
}

impl HighScoreStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn load(&self) -> u32 {
        fs::read_to_string(&self.path).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0)
    }

    pub fn save(&self, best: u32) -> io::Result<()> {
        fs::write(&self.path, format!("{best}\n"))
    }
}

/// Отрисовка кадра в текст.
pub struct Renderer;

impl Renderer {
    pub fn frame(board: Board, snake: &Snake, food: &[FoodItem], hud: &str) -> String {
        let mut canvas = TextCanvas::new(board);
        for f in food {
            canvas.put(f.cell, f.kind.glyph);
        }
        for (i, &c) in snake.body().iter().enumerate() {
            canvas.put(c, if i == 0 { '@' } else { 'o' });
        }
        format!("{hud}\n{canvas}")
    }
}
