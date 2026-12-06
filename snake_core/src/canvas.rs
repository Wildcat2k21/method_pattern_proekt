//! Текстовый холст: поле змейки в виде символов для вывода в терминал.

use std::fmt;

use crate::grid::{Board, Cell};

/// Сетка символов размером с поле, с рамкой при выводе.
/// Строки печатаются сверху вниз, поэтому `y = height - 1` — первая строка.
#[derive(Clone, Debug)]
pub struct TextCanvas {
    board: Board,
    cells: Vec<char>,
}

impl TextCanvas {
    pub const EMPTY: char = '·';

    pub fn new(board: Board) -> Self {
        Self { board, cells: vec![Self::EMPTY; board.area()] }
    }

    pub fn board(&self) -> Board {
        self.board
    }

    /// Ставит символ в клетку; клетки за пределами поля игнорируются.
    pub fn put(&mut self, cell: Cell, glyph: char) {
        if self.board.contains(cell) {
            let i = self.board.index(cell);
            self.cells[i] = glyph;
        }
    }

    pub fn get(&self, cell: Cell) -> Option<char> {
        self.board.contains(cell).then(|| self.cells[self.board.index(cell)])
    }
}

impl fmt::Display for TextCanvas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let w = self.board.width.max(0) as usize;
        writeln!(f, "┌{}┐", "─".repeat(w))?;
        for y in (0..self.board.height).rev() {
            let row: String = (0..self.board.width).map(|x| self.cells[self.board.index(Cell::new(x, y))]).collect();
            writeln!(f, "│{row}│")?;
        }
        write!(f, "└{}┘", "─".repeat(w))
    }
}
