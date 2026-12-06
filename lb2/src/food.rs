//! Паттерн «Прототип»: еда создаётся копированием заранее настроенных образцов.

use std::collections::BTreeMap;
use std::fmt;

use snake_core::Cell;

/// Пять типов статических объектов на поле.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FoodKind {
    Apple,
    Cherry,
    Banana,
    Golden,
    Poison,
}

/// Общий интерфейс прототипов. Клиенту не нужно знать конкретный тип объекта,
/// чтобы получить его копию: достаточно вызвать `clone_at`.
pub trait FoodPrototype: fmt::Debug {
    fn kind(&self) -> FoodKind;
    fn cell(&self) -> Cell;
    /// Изменение счёта при поедании (у яда отрицательное).
    fn points(&self) -> i32;
    fn describe(&self) -> String;
    /// Копия объекта в клетке `cell`.
    fn clone_at(&self, cell: Cell) -> Box<dyn FoodPrototype>;
    /// Копия с очками, умноженными на `factor`: так из образца получают новый образец.
    fn boosted(&self, factor: i32) -> Box<dyn FoodPrototype>;
}

/// Обычный фрукт: даёт очки и удлиняет змейку.
#[derive(Clone, Debug)]
pub struct Fruit {
    pub kind: FoodKind,
    pub cell: Cell,
    pub points: i32,
    pub growth: u32,
}

/// Бонус, исчезающий через `ttl` ходов.
#[derive(Clone, Debug)]
pub struct TimedBonus {
    pub cell: Cell,
    pub points: i32,
    pub ttl: u32,
}

/// Яд: отнимает очки и укорачивает змейку.
#[derive(Clone, Debug)]
pub struct Poison {
    pub cell: Cell,
    pub penalty: i32,
    pub shrink: u32,
}

impl FoodPrototype for Fruit {
    fn kind(&self) -> FoodKind {
        self.kind
    }
    fn cell(&self) -> Cell {
        self.cell
    }
    fn points(&self) -> i32 {
        self.points
    }
    fn describe(&self) -> String {
        format!("{:?}: +{} очк., рост +{}", self.kind, self.points, self.growth)
    }
    fn clone_at(&self, cell: Cell) -> Box<dyn FoodPrototype> {
        Box::new(Self { cell, ..self.clone() })
    }
    fn boosted(&self, factor: i32) -> Box<dyn FoodPrototype> {
        Box::new(Self { points: self.points * factor, ..self.clone() })
    }
}

impl FoodPrototype for TimedBonus {
    fn kind(&self) -> FoodKind {
        FoodKind::Golden
    }
    fn cell(&self) -> Cell {
        self.cell
    }
    fn points(&self) -> i32 {
        self.points
    }
    fn describe(&self) -> String {
        format!("Golden: +{} очк., исчезает через {} ходов", self.points, self.ttl)
    }
    fn clone_at(&self, cell: Cell) -> Box<dyn FoodPrototype> {
        Box::new(Self { cell, ..self.clone() })
    }
    fn boosted(&self, factor: i32) -> Box<dyn FoodPrototype> {
        Box::new(Self { points: self.points * factor, ..self.clone() })
    }
}

impl FoodPrototype for Poison {
    fn kind(&self) -> FoodKind {
        FoodKind::Poison
    }
    fn cell(&self) -> Cell {
        self.cell
    }
    fn points(&self) -> i32 {
        -self.penalty
    }
    fn describe(&self) -> String {
        format!("Poison: −{} очк., змейка короче на {}", self.penalty, self.shrink)
    }
    fn clone_at(&self, cell: Cell) -> Box<dyn FoodPrototype> {
        Box::new(Self { cell, ..self.clone() })
    }
    fn boosted(&self, factor: i32) -> Box<dyn FoodPrototype> {
        Box::new(Self { penalty: self.penalty * factor, ..self.clone() })
    }
}

/// Реестр прототипов: имя → образец. Новые виды еды добавляются
/// регистрацией образца, без новых классов и без изменения кода спавна.
#[derive(Debug, Default)]
pub struct FoodRegistry {
    prototypes: BTreeMap<String, Box<dyn FoodPrototype>>,
}

impl FoodRegistry {
    /// Пять базовых образцов игры.
    pub fn standard() -> Self {
        let origin = Cell::new(0, 0);
        let mut r = Self::default();
        r.register("apple", Box::new(Fruit { kind: FoodKind::Apple, cell: origin, points: 1, growth: 1 }));
        r.register("cherry", Box::new(Fruit { kind: FoodKind::Cherry, cell: origin, points: 3, growth: 1 }));
        r.register("banana", Box::new(Fruit { kind: FoodKind::Banana, cell: origin, points: 2, growth: 2 }));
        r.register("golden", Box::new(TimedBonus { cell: origin, points: 10, ttl: 25 }));
        r.register("poison", Box::new(Poison { cell: origin, penalty: 5, shrink: 2 }));
        r
    }

    pub fn register(&mut self, name: &str, prototype: Box<dyn FoodPrototype>) {
        self.prototypes.insert(name.to_owned(), prototype);
    }

    pub fn get(&self, name: &str) -> Option<&dyn FoodPrototype> {
        self.prototypes.get(name).map(|p| p.as_ref())
    }

    /// Новый объект — копия образца `name` в клетке `cell`.
    pub fn spawn(&self, name: &str, cell: Cell) -> Option<Box<dyn FoodPrototype>> {
        self.get(name).map(|p| p.clone_at(cell))
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.prototypes.keys().map(String::as_str)
    }
}
