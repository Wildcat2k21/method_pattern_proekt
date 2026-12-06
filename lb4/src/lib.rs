//! ЛР4. Структурные паттерны «Компоновщик» и «Декоратор» в игре «Змейка».

pub mod level;
pub mod score;

use std::collections::{HashSet, VecDeque};

use snake_core::{Board, Cell, Direction, Rng, Snake, TextCanvas, rules};

pub use level::{Group, LevelNode, Rock, Wall, outline};
pub use score::{BasePoints, Cap, Combo, EatEvent, HappyHour, LengthBonus, ScoreBuilder, ScoreRule};

/// Уровень «Четыре комнаты»: рамка, четыре комнаты с проёмами и камни в центре.
pub fn four_rooms(board: Board) -> Group {
    let (w, h) = (board.width, board.height);
    let frame = Group::new("рамка")
        .with(Wall { from: Cell::new(0, 0), dir: Direction::Right, len: w })
        .with(Wall { from: Cell::new(0, h - 1), dir: Direction::Right, len: w })
        .with(Wall { from: Cell::new(0, 1), dir: Direction::Up, len: h - 2 })
        .with(Wall { from: Cell::new(w - 1, 1), dir: Direction::Up, len: h - 2 });
    let rooms = Group::new("комнаты")
        .with(Group::room("комната СЗ", Cell::new(3, h - 7), 7, 5))
        .with(Group::room("комната СВ", Cell::new(w - 10, h - 7), 7, 5))
        .with(Group::room("комната ЮЗ", Cell::new(3, 2), 7, 5))
        .with(Group::room("комната ЮВ", Cell::new(w - 10, 2), 7, 5));
    let center = Group::new("центр")
        .with(Rock(Cell::new(w / 2 - 1, h / 2)))
        .with(Rock(Cell::new(w / 2 + 1, h / 2)))
        .with(Rock(Cell::new(w / 2, h / 2 - 2)));
    Group::new("уровень «Четыре комнаты»").with(frame).with(rooms).with(center)
}

pub fn draw(board: Board, level: &dyn LevelNode, snake: &[Cell], food: Option<Cell>) -> TextCanvas {
    let mut canvas = TextCanvas::new(board);
    for cell in level.cells() {
        canvas.put(cell, '#');
    }
    if let Some(f) = food {
        canvas.put(f, '*');
    }
    for (i, &c) in snake.iter().enumerate() {
        canvas.put(c, if i == 0 { '@' } else { 'o' });
    }
    canvas
}

/// Партия на уровне. Игрок-бот ищет путь к еде поиском в ширину, обходя
/// препятствия уровня (проверка `level.blocks` — через компоновщик) и своё тело.
pub struct Match {
    pub board: Board,
    pub snake: Snake,
    pub food: Option<Cell>,
    pub food_value: u32,
    pub tick: u32,
    last_eat: u32,
    rng: Rng,
}

impl Match {
    pub fn new(board: Board, level: &dyn LevelNode, seed: u64) -> Self {
        let mut m = Self {
            board,
            snake: Snake::from_body(
                vec![Cell::new(board.width / 2, 4), Cell::new(board.width / 2 - 1, 4)],
                Direction::Right,
            ),
            food: None,
            food_value: 1,
            tick: 0,
            last_eat: 0,
            rng: Rng::seeded(seed),
        };
        m.respawn(level);
        m
    }

    fn respawn(&mut self, level: &dyn LevelNode) {
        let mut occupied = level.cells();
        occupied.extend_from_slice(self.snake.body());
        self.food = self.rng.pick(&rules::free_cells(&self.board, &occupied));
        self.food_value = [1, 1, 2, 3, 5][self.rng.below(5)];
    }

    fn free(&self, level: &dyn LevelNode, cell: Cell) -> bool {
        rules::check_move(&self.board, self.snake.body(), cell).is_ok() && !level.blocks(cell)
    }

    /// Клетки, достижимые из `from` (тело, кроме хвоста, и препятствия непроходимы).
    fn space(&self, level: &dyn LevelNode, from: Cell, body: &[Cell]) -> usize {
        let blocked = &body[..body.len().saturating_sub(1)];
        let mut seen = HashSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(c) = queue.pop_front() {
            for d in Direction::ALL {
                let n = c.step(d);
                if self.board.contains(n) && !level.blocks(n) && !blocked.contains(&n) && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        seen.len()
    }

    /// Первый шаг кратчайшего пути до еды (BFS по свободным клеткам).
    fn path_step(&self, level: &dyn LevelNode) -> Option<Direction> {
        let target = self.food?;
        let start = self.snake.head();
        let mut seen = HashSet::from([start]);
        let mut queue = VecDeque::new();
        for d in Direction::ALL {
            let c = start.step(d);
            if d != self.snake.dir().opposite() && self.free(level, c) && seen.insert(c) {
                queue.push_back((c, d));
            }
        }
        while let Some((c, first)) = queue.pop_front() {
            if c == target {
                return Some(first);
            }
            for d in Direction::ALL {
                let n = c.step(d);
                if self.board.contains(n) && !level.blocks(n) && !self.snake.body().contains(&n) && seen.insert(n) {
                    queue.push_back((n, first));
                }
            }
        }
        None
    }

    /// Шаг к еде, если после него змейке хватает места; иначе — в самую просторную сторону.
    fn plan(&self, level: &dyn LevelNode) -> Option<Direction> {
        let head = self.snake.head();
        let room_after = |d: Direction| {
            let mut body = self.snake.body().to_vec();
            body.insert(0, head.step(d));
            self.space(level, head.step(d), &body)
        };
        if let Some(d) = self.path_step(level).filter(|&d| room_after(d) > self.snake.len() + 2) {
            return Some(d);
        }
        Direction::ALL
            .into_iter()
            .filter(|&d| d != self.snake.dir().opposite() && self.free(level, head.step(d)))
            .max_by_key(|&d| room_after(d))
    }

    /// Один ход; `Ok(Some(event))`, если съедена еда, `Err(())` — столкновение.
    pub fn tick(&mut self, level: &dyn LevelNode) -> Result<Option<EatEvent>, Cell> {
        if let Some(d) = self.plan(level) {
            self.snake.turn(d);
        }
        let next = self.snake.next_head();
        if !self.free(level, next) {
            return Err(next);
        }
        let eats = self.food == Some(next);
        self.snake.advance_to(next, eats);
        self.tick += 1;
        if !eats {
            return Ok(None);
        }
        let event = EatEvent {
            tick: self.tick,
            since_last: self.tick - self.last_eat,
            length: self.snake.len(),
            value: self.food_value,
        };
        self.last_eat = self.tick;
        self.respawn(level);
        Ok(Some(event))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(tick: u32, since_last: u32, length: usize, value: u32) -> EatEvent {
        EatEvent { tick, since_last, length, value }
    }

    #[test]
    fn wall_blocks_matches_its_cells() {
        for dir in Direction::ALL {
            let wall = Wall { from: Cell::new(5, 5), dir, len: 4 };
            let cells = wall.cells();
            for x in 0..11 {
                for y in 0..11 {
                    let c = Cell::new(x, y);
                    assert_eq!(wall.blocks(c), cells.contains(&c), "{dir:?} {c}");
                }
            }
        }
    }

    #[test]
    fn group_aggregates_children_and_shifts_whole_subtree() {
        let mut room = Group::room("r", Cell::new(0, 0), 5, 4);
        assert_eq!(room.cells().len(), 5 + 2 + 2 + 2 * 2); // верх, низ с проёмом, бока
        assert!(!room.blocks(Cell::new(2, 0)), "проём");
        room.shift(10, 1);
        assert!(room.blocks(Cell::new(10, 1)) && !room.blocks(Cell::new(0, 0)));
        let level = Group::new("l").with(room).with(Rock(Cell::new(30, 30)));
        assert_eq!(level.cells().len(), 14);
        assert!(level.blocks(Cell::new(30, 30)));
    }

    #[test]
    fn decorators_wrap_in_given_order() {
        let e = event(12, 3, 9, 2);
        assert_eq!(ScoreBuilder::base().build().points(&e), 2);
        assert_eq!(ScoreBuilder::base().combo(5, 3).build().points(&e), 5);
        assert_eq!(ScoreBuilder::base().combo(5, 3).happy_hour(10, 20, 2).build().points(&e), 10);
        // Порядок важен: умножение до прибавки комбо даёт другой результат.
        assert_eq!(ScoreBuilder::base().happy_hour(10, 20, 2).combo(5, 3).build().points(&e), 7);
        assert_eq!(ScoreBuilder::base().length_bonus(4).cap(3).build().points(&e), 3);
    }

    #[test]
    fn bot_survives_level_and_eats() {
        let board = Board::new(30, 16);
        let level = four_rooms(board);
        let mut m = Match::new(board, &level, 5);
        let eaten = (0..300).filter_map(|_| m.tick(&level).expect("бот не врезается")).count();
        assert!(eaten >= 10, "съедено {eaten}");
    }
}
