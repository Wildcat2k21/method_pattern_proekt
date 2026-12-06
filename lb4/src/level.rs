//! Паттерн «Компоновщик»: уровень — дерево препятствий, где группа и отдельная
//! стена обрабатываются одинаково.

use std::fmt::Write as _;

use snake_core::{Cell, Direction};

/// Общий интерфейс листьев и групп (Component).
pub trait LevelNode {
    fn name(&self) -> String;
    /// Все клетки, занятые узлом (для группы — объединение потомков).
    fn cells(&self) -> Vec<Cell>;
    /// Занята ли клетка: столкновение головы с препятствием.
    fn blocks(&self, cell: Cell) -> bool;
    /// Сдвиг узла целиком.
    fn shift(&mut self, dx: i32, dy: i32);
    /// Потомки; у листа их нет.
    fn children(&self) -> &[Box<dyn LevelNode>] {
        &[]
    }
}

// ---- Листья (Leaf) ----

/// Одиночный камень.
pub struct Rock(pub Cell);

/// Прямая стена из `len` клеток от `from` в направлении `dir`.
pub struct Wall {
    pub from: Cell,
    pub dir: Direction,
    pub len: i32,
}

impl LevelNode for Rock {
    fn name(&self) -> String {
        format!("камень {}", self.0)
    }
    fn cells(&self) -> Vec<Cell> {
        vec![self.0]
    }
    fn blocks(&self, cell: Cell) -> bool {
        self.0 == cell
    }
    fn shift(&mut self, dx: i32, dy: i32) {
        self.0 = Cell::new(self.0.x + dx, self.0.y + dy);
    }
}

impl LevelNode for Wall {
    fn name(&self) -> String {
        format!("стена {} {}{}", self.from, self.dir.arrow(), self.len)
    }
    fn cells(&self) -> Vec<Cell> {
        std::iter::successors(Some(self.from), |c| Some(c.step(self.dir))).take(self.len.max(0) as usize).collect()
    }
    fn blocks(&self, cell: Cell) -> bool {
        // Проверка без построения списка клеток: смещение вдоль направления.
        let (dx, dy) = self.dir.delta();
        let (ox, oy) = (cell.x - self.from.x, cell.y - self.from.y);
        let k = ox * dx + oy * dy;
        (0..self.len).contains(&k) && ox == k * dx && oy == k * dy
    }
    fn shift(&mut self, dx: i32, dy: i32) {
        self.from = Cell::new(self.from.x + dx, self.from.y + dy);
    }
}

// ---- Компоновщик (Composite) ----

/// Именованная группа узлов: комната, рамка, весь уровень.
pub struct Group {
    pub title: String,
    pub items: Vec<Box<dyn LevelNode>>,
}

impl Group {
    pub fn new(title: &str) -> Self {
        Self { title: title.into(), items: Vec::new() }
    }

    pub fn with(mut self, node: impl LevelNode + 'static) -> Self {
        self.items.push(Box::new(node));
        self
    }

    /// Комната: прямоугольник из четырёх стен с проёмом шириной 1 в середине нижней стены.
    pub fn room(title: &str, corner: Cell, w: i32, h: i32) -> Self {
        let door = w / 2;
        Self::new(title)
            .with(Wall { from: Cell::new(corner.x, corner.y + h - 1), dir: Direction::Right, len: w })
            .with(Wall { from: corner, dir: Direction::Right, len: door })
            .with(Wall { from: Cell::new(corner.x + door + 1, corner.y), dir: Direction::Right, len: w - door - 1 })
            .with(Wall { from: Cell::new(corner.x, corner.y + 1), dir: Direction::Up, len: h - 2 })
            .with(Wall { from: Cell::new(corner.x + w - 1, corner.y + 1), dir: Direction::Up, len: h - 2 })
    }
}

impl LevelNode for Group {
    fn name(&self) -> String {
        format!("{} [{} эл.]", self.title, self.items.len())
    }
    fn cells(&self) -> Vec<Cell> {
        self.items.iter().flat_map(|n| n.cells()).collect()
    }
    fn blocks(&self, cell: Cell) -> bool {
        self.items.iter().any(|n| n.blocks(cell))
    }
    fn shift(&mut self, dx: i32, dy: i32) {
        for n in &mut self.items {
            n.shift(dx, dy);
        }
    }
    fn children(&self) -> &[Box<dyn LevelNode>] {
        &self.items
    }
}

/// Дерево уровня с числом клеток в каждом узле. Обход одинаков для листьев и групп.
pub fn outline(node: &dyn LevelNode) -> String {
    fn walk(node: &dyn LevelNode, depth: usize, out: &mut String) {
        let _ = writeln!(out, "{}{} — клеток: {}", "  ".repeat(depth), node.name(), node.cells().len());
        for child in node.children() {
            walk(child.as_ref(), depth + 1, out);
        }
    }
    let mut out = String::new();
    walk(node, 0, &mut out);
    out
}
