//! Паттерн «Приспособленец»: общие для всех объектов одного типа данные
//! (внутреннее состояние) хранятся один раз и разделяются через `Rc`.

use std::collections::HashMap;
use std::mem::size_of;
use std::rc::Rc;

use snake_core::Cell;

/// Сторона спрайта в пикселях; спрайт — RGBA, 4 байта на пиксель.
pub const SPRITE_SIDE: usize = 16;

/// Внутреннее (разделяемое) состояние типа еды: одинаково у всех яблок на поле.
#[derive(Debug)]
pub struct FoodType {
    pub name: &'static str,
    pub glyph: char,
    pub points: u32,
    pub growth: u32,
    pub description: String,
    /// Растровый спрайт 16×16 RGBA — самая «тяжёлая» часть.
    pub sprite: Vec<u8>,
}

impl FoodType {
    fn new(name: &'static str, glyph: char, points: u32, growth: u32, rgb: [u8; 3]) -> Self {
        let sprite = (0..SPRITE_SIDE * SPRITE_SIDE)
            .flat_map(|i| {
                let (x, y) = ((i % SPRITE_SIDE) as i32 - 8, (i / SPRITE_SIDE) as i32 - 8);
                let alpha = if x * x + y * y <= 49 { 255 } else { 0 };
                [rgb[0], rgb[1], rgb[2], alpha]
            })
            .collect();
        Self {
            name, glyph, points, growth, description: format!("{name}: +{points} очк., рост +{growth}"), sprite
        }
    }

    /// Байты, которые занимает один экземпляр типа вместе с данными в куче.
    pub fn heap_size(&self) -> usize {
        size_of::<Self>() + self.sprite.capacity() + self.description.capacity()
    }
}

/// Фабрика приспособленцев: выдаёт уже созданный тип или создаёт его один раз.
#[derive(Default)]
pub struct FoodTypeFactory {
    pool: HashMap<&'static str, Rc<FoodType>>,
    created: usize,
}

impl FoodTypeFactory {
    pub fn get(&mut self, name: &'static str) -> Rc<FoodType> {
        let created = &mut self.created;
        Rc::clone(self.pool.entry(name).or_insert_with(|| {
            *created += 1;
            Rc::new(match name {
                "apple" => FoodType::new("apple", 'a', 1, 1, [220, 40, 40]),
                "pear" => FoodType::new("pear", 'p', 2, 1, [180, 200, 60]),
                "plum" => FoodType::new("plum", 'u', 3, 2, [110, 40, 140]),
                "melon" => FoodType::new("melon", 'm', 5, 3, [80, 170, 70]),
                "star" => FoodType::new("star", '*', 10, 1, [250, 210, 50]),
                other => panic!("неизвестный тип еды: {other}"),
            })
        }))
    }

    /// Сколько раз действительно создавался тип (а не выдавался из пула).
    pub fn created(&self) -> usize {
        self.created
    }

    pub fn types(&self) -> impl Iterator<Item = &Rc<FoodType>> {
        self.pool.values()
    }
}

/// Объект на поле: внешнее (уникальное) состояние + ссылка на приспособленца.
#[derive(Clone, Debug)]
pub struct FoodItem {
    pub cell: Cell,
    pub spawned_at: u32,
    pub kind: Rc<FoodType>,
}

/// Тот же объект без приспособленца: каждый хранит свою копию всех данных типа.
#[allow(dead_code)]
pub struct NaiveFoodItem {
    pub cell: Cell,
    pub spawned_at: u32,
    pub name: String,
    pub glyph: char,
    pub points: u32,
    pub growth: u32,
    pub description: String,
    pub sprite: Vec<u8>,
}

impl NaiveFoodItem {
    pub fn from_item(item: &FoodItem) -> Self {
        let t = &item.kind;
        Self {
            cell: item.cell,
            spawned_at: item.spawned_at,
            name: t.name.to_owned(),
            glyph: t.glyph,
            points: t.points,
            growth: t.growth,
            description: t.description.clone(),
            sprite: t.sprite.clone(),
        }
    }

    pub fn heap_size(&self) -> usize {
        size_of::<Self>() + self.name.capacity() + self.description.capacity() + self.sprite.capacity()
    }
}
