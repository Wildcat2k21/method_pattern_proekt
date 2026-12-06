//! Паттерн «Мост»: что рисуется (вид) отделено от того, куда рисуется (поверхность).
//! Обе иерархии расширяются независимо: M видов × N поверхностей = M + N типов.

use std::fmt::Write as _;

use snake_core::Cell;

use crate::World;

/// Что лежит в клетке изображения.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tile {
    Empty,
    Food,
    Body,
    Head,
}

// ---- Реализация (Implementor) ----

/// Поверхность вывода знает только примитивы: сетку, плитку, подпись.
pub trait Surface {
    fn kind(&self) -> &'static str;
    fn begin(&mut self, cols: i32, rows: i32);
    /// Плитка в столбце `col`, строке `row` (строка 0 — верхняя).
    fn tile(&mut self, col: i32, row: i32, tile: Tile);
    fn label(&mut self, text: &str);
    fn finish(&mut self) -> String;
}

/// Символы в терминале.
#[derive(Default)]
pub struct TextSurface {
    cols: i32,
    grid: Vec<char>,
    labels: Vec<String>,
}

impl Surface for TextSurface {
    fn kind(&self) -> &'static str {
        "text"
    }

    fn begin(&mut self, cols: i32, rows: i32) {
        self.cols = cols;
        self.grid = vec!['·'; (cols * rows).max(0) as usize];
        self.labels.clear();
    }

    fn tile(&mut self, col: i32, row: i32, tile: Tile) {
        self.grid[(row * self.cols + col) as usize] = match tile {
            Tile::Empty => '·',
            Tile::Food => '*',
            Tile::Body => 'o',
            Tile::Head => '@',
        };
    }

    fn label(&mut self, text: &str) {
        self.labels.push(text.to_owned());
    }

    fn finish(&mut self) -> String {
        let mut out = String::new();
        for line in &self.labels {
            out.push_str(line);
            out.push('\n');
        }
        let border = "─".repeat(self.cols as usize);
        let _ = writeln!(out, "┌{border}┐");
        for row in self.grid.chunks(self.cols as usize) {
            let _ = writeln!(out, "│{}│", row.iter().collect::<String>());
        }
        let _ = write!(out, "└{border}┘");
        out
    }
}

/// Векторное изображение SVG: каждая плитка — квадрат `size` пикселей.
pub struct SvgSurface {
    size: i32,
    rows: i32,
    body: String,
    labels: Vec<String>,
    cols: i32,
}

impl SvgSurface {
    pub fn new(size: i32) -> Self {
        Self { size, rows: 0, body: String::new(), labels: Vec::new(), cols: 0 }
    }

    const LABEL_H: i32 = 22;
}

impl Surface for SvgSurface {
    fn kind(&self) -> &'static str {
        "svg"
    }

    fn begin(&mut self, cols: i32, rows: i32) {
        self.cols = cols;
        self.rows = rows;
        self.body.clear();
        self.labels.clear();
    }

    fn tile(&mut self, col: i32, row: i32, tile: Tile) {
        let (fill, inset, radius) = match tile {
            Tile::Empty => ("#1d2b1f", 0, 0),
            Tile::Food => ("#e5484d", 3, self.size / 2),
            Tile::Body => ("#46a758", 1, 3),
            Tile::Head => ("#2b6e37", 1, 5),
        };
        let (x, y) = (col * self.size + inset, Self::LABEL_H + row * self.size + inset);
        let side = self.size - 2 * inset;
        let _ =
            write!(self.body, r#"<rect x="{x}" y="{y}" width="{side}" height="{side}" rx="{radius}" fill="{fill}"/>"#);
    }

    fn label(&mut self, text: &str) {
        self.labels.push(text.to_owned());
    }

    fn finish(&mut self) -> String {
        let (w, h) = (self.cols * self.size, Self::LABEL_H + self.rows * self.size);
        let caption = self.labels.join("  ");
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" fill="#101810"/><text x="4" y="16" font-family="monospace" font-size="13" fill="#dfe">{caption}</text>{}</svg>"##,
            self.body
        )
    }
}

// ---- Абстракция (Abstraction) и её уточнения ----

/// Вид игры: решает, что показывать, и рисует через переданную поверхность.
pub trait View {
    fn surface(&mut self) -> &mut dyn Surface;
    fn compose(&mut self, world: &World);

    /// Общий для всех видов шаг: собрать изображение и вернуть результат поверхности.
    fn render(&mut self, world: &World) -> String {
        self.compose(world);
        self.surface().finish()
    }
}

/// Полное поле, клетка в клетку, со строкой счёта.
pub struct BoardView {
    surface: Box<dyn Surface>,
}

impl BoardView {
    pub fn new(surface: Box<dyn Surface>) -> Self {
        Self { surface }
    }
}

impl View for BoardView {
    fn surface(&mut self) -> &mut dyn Surface {
        self.surface.as_mut()
    }

    fn compose(&mut self, world: &World) {
        let board = world.board;
        let s = self.surface.as_mut();
        s.begin(board.width, board.height);
        s.label(&format!("Счёт {}  Длина {}  Ход {}", world.score, world.snake.len(), world.ticks));
        for cell in board.cells() {
            s.tile(cell.x, board.height - 1 - cell.y, world.tile_at(cell));
        }
    }
}

/// Мини-карта: блок `scale × scale` клеток → одна плитка с самым важным
/// содержимым блока (голова > тело > еда > пусто).
pub struct MiniMapView {
    surface: Box<dyn Surface>,
    scale: i32,
}

impl MiniMapView {
    pub fn new(surface: Box<dyn Surface>, scale: i32) -> Self {
        Self { surface, scale: scale.max(1) }
    }
}

impl View for MiniMapView {
    fn surface(&mut self) -> &mut dyn Surface {
        self.surface.as_mut()
    }

    fn compose(&mut self, world: &World) {
        let k = self.scale;
        let (cols, rows) = ((world.board.width + k - 1) / k, (world.board.height + k - 1) / k);
        let s = self.surface.as_mut();
        s.begin(cols, rows);
        s.label(&format!("Мини-карта 1:{k}"));
        for row in 0..rows {
            for col in 0..cols {
                let tile = (0..k * k)
                    .map(|i| Cell::new(col * k + i % k, row * k + i / k))
                    .filter(|&c| world.board.contains(c))
                    .map(|c| world.tile_at(c))
                    .max()
                    .unwrap_or(Tile::Empty);
                s.tile(col, rows - 1 - row, tile);
            }
        }
    }
}
