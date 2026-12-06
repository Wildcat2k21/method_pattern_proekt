//! ЛР8. Поведенческий паттерн «Цепочка обязанностей» в игре «Змейка»:
//! ход головы проходит по цепочке обработчиков, каждый из которых либо
//! решает исход, либо (возможно, изменив запрос) передаёт его дальше.

use std::collections::HashMap;
use std::fmt;

use snake_core::{Board, Cell, Direction, Snake};

/// Что лежит в клетке.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Food {
    Apple,
    Poison,
    Ghost,
}

/// Состояние поля, которое читают обработчики.
#[derive(Clone, Debug)]
pub struct World {
    pub board: Board,
    pub snake: Snake,
    pub rocks: Vec<Cell>,
    pub portals: HashMap<Cell, Cell>,
    pub food: HashMap<Cell, Food>,
    /// Сколько ходов ещё можно проходить сквозь своё тело.
    pub ghost_ticks: u32,
}

/// Запрос, который передаётся по цепочке. Обработчики могут менять цель
/// (выход за край, портал) и дописывают себя в трассу.
#[derive(Clone, Debug)]
pub struct MoveRequest {
    pub from: Cell,
    pub to: Cell,
    pub trace: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Move(Cell),
    Eat(Cell, Food),
    Crash(Cell, &'static str),
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Move(c) => write!(f, "ход в {c}"),
            Self::Eat(c, food) => write!(f, "съедено {food:?} в {c}"),
            Self::Crash(c, why) => write!(f, "столкновение в {c}: {why}"),
        }
    }
}

/// Звено цепочки (Handler). `next` — следующий обработчик; у последнего его нет.
pub trait MoveHandler {
    fn name(&self) -> &'static str;
    fn handle(&self, req: &mut MoveRequest, world: &World) -> Outcome;
}

/// Общая часть звеньев: ссылка на следующее и передача запроса дальше.
pub struct Link {
    next: Option<Box<dyn MoveHandler>>,
}

impl Link {
    fn pass(&self, req: &mut MoveRequest, world: &World) -> Outcome {
        match &self.next {
            Some(next) => {
                req.trace.push(next.name());
                next.handle(req, world)
            }
            None => Outcome::Move(req.to),
        }
    }
}

// ---- Конкретные обработчики (ConcreteHandler) ----

/// Край поля: в режиме стен — столкновение, в сквозном режиме — выход с другой стороны.
pub struct Bounds {
    pub wrap: bool,
    link: Link,
}

impl MoveHandler for Bounds {
    fn name(&self) -> &'static str {
        if self.wrap { "края(сквозь)" } else { "края(стена)" }
    }
    fn handle(&self, req: &mut MoveRequest, world: &World) -> Outcome {
        let b = world.board;
        if !b.contains(req.to) {
            if !self.wrap {
                return Outcome::Crash(req.to, "край поля");
            }
            req.to = Cell::new(req.to.x.rem_euclid(b.width), req.to.y.rem_euclid(b.height));
        }
        self.link.pass(req, world)
    }
}

/// Портал переносит голову в парную клетку; дальше проверяется уже она.
pub struct Portals {
    link: Link,
}

impl MoveHandler for Portals {
    fn name(&self) -> &'static str {
        "порталы"
    }
    fn handle(&self, req: &mut MoveRequest, world: &World) -> Outcome {
        if let Some(&exit) = world.portals.get(&req.to) {
            req.to = exit;
        }
        self.link.pass(req, world)
    }
}

pub struct Rocks {
    link: Link,
}

impl MoveHandler for Rocks {
    fn name(&self) -> &'static str {
        "камни"
    }
    fn handle(&self, req: &mut MoveRequest, world: &World) -> Outcome {
        if world.rocks.contains(&req.to) {
            return Outcome::Crash(req.to, "камень");
        }
        self.link.pass(req, world)
    }
}

/// Тело: клетка хвоста свободна (хвост уходит), в режиме «призрака» тело проницаемо.
pub struct Body {
    link: Link,
}

impl MoveHandler for Body {
    fn name(&self) -> &'static str {
        "тело"
    }
    fn handle(&self, req: &mut MoveRequest, world: &World) -> Outcome {
        let body = world.snake.body();
        if world.ghost_ticks == 0 && body[..body.len() - 1].contains(&req.to) {
            return Outcome::Crash(req.to, "своё тело");
        }
        self.link.pass(req, world)
    }
}

pub struct Eating {
    link: Link,
}

impl MoveHandler for Eating {
    fn name(&self) -> &'static str {
        "еда"
    }
    fn handle(&self, req: &mut MoveRequest, world: &World) -> Outcome {
        match world.food.get(&req.to) {
            Some(&food) => Outcome::Eat(req.to, food),
            None => self.link.pass(req, world),
        }
    }
}

/// Сборка цепочки из упорядоченного списка звеньев.
pub struct ChainBuilder {
    kinds: Vec<Kind>,
}

#[derive(Clone, Copy)]
enum Kind {
    Bounds(bool),
    Portals,
    Rocks,
    Body,
    Eating,
}

impl ChainBuilder {
    pub fn new() -> Self {
        Self { kinds: Vec::new() }
    }
    pub fn bounds(mut self, wrap: bool) -> Self {
        self.kinds.push(Kind::Bounds(wrap));
        self
    }
    pub fn portals(mut self) -> Self {
        self.kinds.push(Kind::Portals);
        self
    }
    pub fn rocks(mut self) -> Self {
        self.kinds.push(Kind::Rocks);
        self
    }
    pub fn body(mut self) -> Self {
        self.kinds.push(Kind::Body);
        self
    }
    pub fn eating(mut self) -> Self {
        self.kinds.push(Kind::Eating);
        self
    }

    /// Звенья связываются с конца: каждое получает уже собранный хвост цепочки.
    pub fn build(self) -> Chain {
        let mut next: Option<Box<dyn MoveHandler>> = None;
        for kind in self.kinds.into_iter().rev() {
            let link = Link { next: next.take() };
            next = Some(match kind {
                Kind::Bounds(wrap) => Box::new(Bounds { wrap, link }),
                Kind::Portals => Box::new(Portals { link }),
                Kind::Rocks => Box::new(Rocks { link }),
                Kind::Body => Box::new(Body { link }),
                Kind::Eating => Box::new(Eating { link }),
            });
        }
        Chain { head: next }
    }
}

impl Default for ChainBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Клиент обращается только к началу цепочки.
pub struct Chain {
    head: Option<Box<dyn MoveHandler>>,
}

impl Chain {
    /// Классика: твёрдые края, камни, тело, еда.
    pub fn classic() -> Self {
        ChainBuilder::new().bounds(false).rocks().body().eating().build()
    }

    /// Аркада: сквозные края и порталы.
    pub fn arcade() -> Self {
        ChainBuilder::new().bounds(true).portals().rocks().body().eating().build()
    }

    pub fn resolve(&self, world: &World, dir: Direction) -> (Outcome, Vec<&'static str>) {
        let from = world.snake.head();
        let mut req = MoveRequest { from, to: from.step(dir), trace: Vec::new() };
        let outcome = match &self.head {
            Some(h) => {
                req.trace.push(h.name());
                h.handle(&mut req, world)
            }
            None => Outcome::Move(req.to),
        };
        if matches!(outcome, Outcome::Move(_)) {
            req.trace.push("ход");
        }
        (outcome, req.trace)
    }
}

/// Применяет исход хода к миру.
pub fn apply(world: &mut World, outcome: Outcome) {
    match outcome {
        Outcome::Move(to) => world.snake.advance_to(to, false),
        Outcome::Eat(to, food) => {
            world.food.remove(&to);
            match food {
                Food::Apple => world.snake.advance_to(to, true),
                Food::Poison => {
                    world.snake.advance_to(to, false);
                    world.snake.shrink(2);
                }
                Food::Ghost => {
                    world.snake.advance_to(to, false);
                    world.ghost_ticks = 12;
                }
            }
        }
        Outcome::Crash(..) => {}
    }
    world.ghost_ticks = world.ghost_ticks.saturating_sub(u32::from(!matches!(outcome, Outcome::Eat(_, Food::Ghost))));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let board = Board::new(10, 6);
        World {
            board,
            snake: Snake::from_body(vec![Cell::new(9, 2), Cell::new(8, 2), Cell::new(7, 2)], Direction::Right),
            rocks: vec![Cell::new(3, 2)],
            portals: HashMap::from([(Cell::new(0, 2), Cell::new(5, 5)), (Cell::new(5, 5), Cell::new(0, 2))]),
            food: HashMap::from([(Cell::new(6, 0), Food::Apple)]),
            ghost_ticks: 0,
        }
    }

    #[test]
    fn classic_stops_at_edge() {
        let (o, trace) = Chain::classic().resolve(&world(), Direction::Right);
        assert_eq!(o, Outcome::Crash(Cell::new(10, 2), "край поля"));
        assert_eq!(trace, ["края(стена)"], "дальше края запрос не пошёл");
    }

    #[test]
    fn arcade_wraps_then_teleports() {
        let (o, trace) = Chain::arcade().resolve(&world(), Direction::Right);
        assert_eq!(o, Outcome::Move(Cell::new(5, 5)));
        assert_eq!(trace, ["края(сквозь)", "порталы", "камни", "тело", "еда", "ход"]);
    }

    #[test]
    fn body_collision_unless_ghost() {
        let mut w = world();
        w.snake = Snake::from_body(
            [(4, 3), (4, 4), (5, 4), (5, 3), (5, 2)].map(|(x, y)| Cell::new(x, y)).to_vec(),
            Direction::Right,
        );
        assert_eq!(Chain::classic().resolve(&w, Direction::Right).0, Outcome::Crash(Cell::new(5, 3), "своё тело"));
        w.ghost_ticks = 3;
        assert_eq!(Chain::classic().resolve(&w, Direction::Right).0, Outcome::Move(Cell::new(5, 3)));
    }

    #[test]
    fn order_of_links_matters() {
        // Еда раньше камней: «съедено» даже на камне — поэтому камни стоят перед едой.
        let mut w = world();
        w.food.insert(Cell::new(3, 2), Food::Apple);
        w.snake = Snake::from_body(vec![Cell::new(2, 2), Cell::new(1, 2)], Direction::Right);
        let wrong = ChainBuilder::new().bounds(false).eating().rocks().build();
        assert!(matches!(wrong.resolve(&w, Direction::Right).0, Outcome::Eat(..)));
        assert!(matches!(Chain::classic().resolve(&w, Direction::Right).0, Outcome::Crash(_, "камень")));
    }

    #[test]
    fn empty_chain_just_moves() {
        let o = ChainBuilder::new().build().resolve(&world(), Direction::Up).0;
        assert_eq!(o, Outcome::Move(Cell::new(9, 3)));
    }
}
