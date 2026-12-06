//! Змейка: тело и направление. В игре на Bevy это хранилось в компонентах ECS;
//! здесь — обычная структура поверх правил из [`crate::rules`].

use crate::grid::{Board, Cell, Direction};
use crate::rules;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snake {
    /// `body[0]` — голова, последний элемент — хвост (как в `rules::check_move`).
    body: Vec<Cell>,
    dir: Direction,
}

impl Snake {
    /// Змейка длины `len` с головой в центре поля.
    pub fn new(board: &Board, len: usize, dir: Direction) -> Self {
        Self { body: rules::initial_snake(board, len, dir), dir }
    }

    pub fn from_body(body: Vec<Cell>, dir: Direction) -> Self {
        assert!(!body.is_empty(), "у змейки должна быть голова");
        Self { body, dir }
    }

    pub fn head(&self) -> Cell {
        self.body[0]
    }

    pub fn body(&self) -> &[Cell] {
        &self.body
    }

    pub fn len(&self) -> usize {
        self.body.len()
    }

    pub fn is_empty(&self) -> bool {
        self.body.is_empty()
    }

    pub fn dir(&self) -> Direction {
        self.dir
    }

    /// Поворот по правилам игры; `false`, если поворот запрещён.
    pub fn turn(&mut self, requested: Direction) -> bool {
        match rules::turn(self.dir, requested) {
            Some(dir) => {
                self.dir = dir;
                true
            }
            None => false,
        }
    }

    /// Клетка, куда голова попадёт на следующем ходу.
    pub fn next_head(&self) -> Cell {
        self.head().step(self.dir)
    }

    /// Переносит голову в `to`. Без роста хвост освобождает свою клетку.
    pub fn advance_to(&mut self, to: Cell, grow: bool) {
        self.body.insert(0, to);
        if !grow {
            self.body.pop();
        }
    }

    /// Укорачивает змейку на `n` сегментов, но не короче одной головы.
    pub fn shrink(&mut self, n: usize) {
        let keep = self.body.len().saturating_sub(n).max(1);
        self.body.truncate(keep);
    }

    /// Ход по правилам `check_move`: стена или тело — ошибка, змейка не двигается.
    pub fn step(&mut self, board: &Board, grow: bool) -> Result<Cell, rules::Collision> {
        let next = self.next_head();
        rules::check_move(board, &self.body, next)?;
        self.advance_to(next, grow);
        Ok(next)
    }
}
