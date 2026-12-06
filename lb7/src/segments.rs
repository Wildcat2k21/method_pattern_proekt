//! Паттерн «Итератор»: обход тела змейки от головы к хвосту. Клиент получает
//! готовые сегменты с ролью и формой изгиба и не знает, как хранится тело.

use snake_core::{Cell, Direction, Snake};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    Head,
    Body,
    Tail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub index: usize,
    pub cell: Cell,
    pub kind: SegmentKind,
    /// Символ, соединяющий сегмент с соседями: `─ │ ┌ ┐ └ ┘`, хвост `╴╶╵╷`, голова `▲▼◀▶`.
    pub glyph: char,
}

/// Итератор сегментов. Хранит ссылку на тело и позицию, ничего не копирует.
pub struct Segments<'a> {
    body: &'a [Cell],
    heading: Direction,
    front: usize,
}

pub fn segments(snake: &Snake) -> Segments<'_> {
    Segments { body: snake.body(), heading: snake.dir(), front: 0 }
}

/// Направление от `from` к соседней клетке `to`.
fn towards(from: Cell, to: Cell) -> Option<Direction> {
    Direction::ALL.into_iter().find(|&d| from.step(d) == to)
}

fn joint(a: Direction, b: Direction) -> char {
    use Direction::*;
    match (a, b) {
        (Left, Right) | (Right, Left) => '─',
        (Up, Down) | (Down, Up) => '│',
        (Up, Right) | (Right, Up) => '└',
        (Up, Left) | (Left, Up) => '┘',
        (Down, Right) | (Right, Down) => '┌',
        (Down, Left) | (Left, Down) => '┐',
        _ => '?',
    }
}

impl Iterator for Segments<'_> {
    type Item = Segment;

    fn next(&mut self) -> Option<Segment> {
        let i = self.front;
        let cell = *self.body.get(i)?;
        self.front += 1;
        let last = self.body.len() - 1;
        let (kind, glyph) = if i == 0 {
            let glyph = match self.heading {
                Direction::Up => '▲',
                Direction::Down => '▼',
                Direction::Left => '◀',
                Direction::Right => '▶',
            };
            (SegmentKind::Head, glyph)
        } else {
            let to_prev = towards(cell, self.body[i - 1]);
            if i == last {
                let glyph = match to_prev {
                    Some(Direction::Up) => '╵',
                    Some(Direction::Down) => '╷',
                    Some(Direction::Left) => '╴',
                    Some(Direction::Right) => '╶',
                    None => '?',
                };
                (SegmentKind::Tail, glyph)
            } else {
                let glyph = match (to_prev, towards(cell, self.body[i + 1])) {
                    (Some(a), Some(b)) => joint(a, b),
                    _ => '?',
                };
                (SegmentKind::Body, glyph)
            }
        };
        Some(Segment { index: i, cell, kind, glyph })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.body.len() - self.front;
        (n, Some(n))
    }
}

impl ExactSizeIterator for Segments<'_> {}
