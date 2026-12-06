//! ЛР3. Структурные паттерны «Адаптер» и «Мост» в игре «Змейка».

pub mod input;
pub mod render;

use snake_core::{Board, Cell, Collision, Direction, Rng, Snake, rules};

pub use input::{Gamepad, GamepadAdapter, InputSource, KeyboardAdapter, LegacyKeyboard};
pub use render::{BoardView, MiniMapView, Surface, SvgSurface, TextSurface, Tile, View};

/// Минимальная модель партии: змейка, одна еда, счёт.
pub struct World {
    pub board: Board,
    pub snake: Snake,
    pub food: Option<Cell>,
    pub score: u32,
    pub ticks: u32,
    rng: Rng,
}

impl World {
    pub fn new(board: Board, seed: u64) -> Self {
        let mut world = Self {
            board,
            snake: Snake::new(&board, 3, Direction::Right),
            food: None,
            score: 0,
            ticks: 0,
            rng: Rng::seeded(seed),
        };
        world.respawn_food();
        world
    }

    fn respawn_food(&mut self) {
        self.food = self.rng.pick(&rules::free_cells(&self.board, self.snake.body()));
    }

    /// Один ход: поворот (если пришёл с устройства), шаг, поедание.
    pub fn tick(&mut self, input: Option<Direction>) -> Result<(), Collision> {
        if let Some(dir) = input {
            self.snake.turn(dir);
        }
        let eats = self.food == Some(self.snake.next_head());
        self.snake.step(&self.board, eats)?;
        self.ticks += 1;
        if eats {
            self.score += 1;
            self.respawn_food();
        }
        Ok(())
    }

    pub fn tile_at(&self, cell: Cell) -> Tile {
        if self.snake.head() == cell {
            Tile::Head
        } else if self.snake.body().contains(&cell) {
            Tile::Body
        } else if self.food == Some(cell) {
            Tile::Food
        } else {
            Tile::Empty
        }
    }
}

/// Игровой цикл не знает, какое устройство за `InputSource`.
/// Возвращает протокол: ход, направление с устройства, результат хода.
pub fn play(
    world: &mut World,
    input: &mut dyn InputSource,
    ticks: u32,
) -> Vec<(u32, Option<Direction>, Result<(), Collision>)> {
    let mut log = Vec::new();
    for _ in 0..ticks {
        let dir = input.poll();
        let result = world.tick(dir);
        log.push((world.ticks, dir, result));
        if result.is_err() {
            break;
        }
    }
    log
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_adapter_skips_releases_and_foreign_keys() {
        let kb = LegacyKeyboard::with_buffer([
            LegacyKeyboard::SPACE,
            LegacyKeyboard::UP | 0x80,
            LegacyKeyboard::W,
            LegacyKeyboard::LEFT,
        ]);
        let mut a = KeyboardAdapter::new(kb);
        assert_eq!(a.poll(), Some(Direction::Up));
        assert_eq!(a.poll(), Some(Direction::Left));
        assert_eq!(a.poll(), None);
    }

    #[test]
    fn gamepad_adapter_uses_dead_zone_and_dominant_axis() {
        let t = |x, y| GamepadAdapter::translate(x, y, 0.3);
        assert_eq!(t(0.1, -0.2), None);
        assert_eq!(t(0.9, 0.4), Some(Direction::Right));
        assert_eq!(t(-0.2, -0.7), Some(Direction::Down));
        assert_eq!(t(-0.5, 0.45), Some(Direction::Left));
    }

    #[test]
    fn same_game_from_different_devices() {
        let keys = [0, 0, LegacyKeyboard::UP, 0, LegacyKeyboard::LEFT];
        let stick = [(0.0, 0.0), (0.1, 0.0), (0.0, 0.8), (0.0, 0.0), (-0.9, 0.2)];
        let mut kb = KeyboardAdapter::new(LegacyKeyboard::with_buffer(keys));
        let mut pad = GamepadAdapter::new(Gamepad::with_samples(stick), 0.3);
        let (mut w1, mut w2) = (World::new(Board::new(10, 8), 1), World::new(Board::new(10, 8), 1));
        play(&mut w1, &mut kb, 5);
        play(&mut w2, &mut pad, 5);
        assert_eq!(w1.snake, w2.snake);
    }

    #[test]
    fn bridge_combines_any_view_with_any_surface() {
        let world = World::new(Board::new(8, 6), 3);
        let mut views: Vec<Box<dyn View>> = vec![
            Box::new(BoardView::new(Box::new(TextSurface::default()))),
            Box::new(MiniMapView::new(Box::new(TextSurface::default()), 2)),
            Box::new(BoardView::new(Box::new(SvgSurface::new(10)))),
            Box::new(MiniMapView::new(Box::new(SvgSurface::new(10)), 2)),
        ];
        let out: Vec<String> = views.iter_mut().map(|v| v.render(&world)).collect();
        assert_eq!(out[0].lines().filter(|l| l.starts_with('│')).count(), 6);
        assert_eq!(out[1].lines().filter(|l| l.starts_with('│')).count(), 3);
        assert!(out[0].contains('@') && out[1].contains('@'));
        assert!(out[2].starts_with("<svg") && out[2].matches("<rect").count() == 1 + 48);
        assert_eq!(out[3].matches("<rect").count(), 1 + 12);
    }
}
