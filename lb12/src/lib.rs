//! ЛР12. Архитектурный паттерн MVC в игре «Змейка».

pub mod controller;
pub mod model;
pub mod view;

pub use controller::{Action, AutoPilot, Controller, KeyboardController, apply};
pub use model::{Change, GameModel, Status};
pub use view::{BoardView, EventLogView, StatusLineView, View};

/// Связывает модель, представления и контроллер в игровой цикл.
pub struct App {
    pub model: GameModel,
    pub views: Vec<Box<dyn View>>,
}

impl App {
    /// Цикл: контроллер → модель → представления. `max_ticks` ограничивает демонстрацию.
    pub fn run(&mut self, controller: &mut dyn Controller, max_ticks: u32, out: &mut dyn FnMut(String)) -> u32 {
        let mut ticks = 0;
        while ticks < max_ticks {
            let actions = controller.actions(&self.model);
            let (mut changes, quit) = apply(&mut self.model, &actions);
            if quit {
                break;
            }
            changes.extend(self.model.tick());
            for view in &mut self.views {
                if let Some(text) = view.update(&self.model, &changes) {
                    out(text);
                }
            }
            ticks += 1;
        }
        ticks
    }
}

#[cfg(test)]
mod tests {
    use snake_core::{Board, Direction};

    use super::*;

    #[test]
    fn model_works_without_any_view_or_controller() {
        let mut m = GameModel::new(Board::new(8, 5), 1);
        assert_eq!(m.turn(Direction::Up), Some(Change::Turned(Direction::Up)));
        assert_eq!(m.turn(Direction::Down), None, "разворот запрещён");
        let mut last = Vec::new();
        while m.status() == Status::Running {
            last = m.tick();
        }
        assert!(matches!(last.as_slice(), [Change::Crashed(_)]));
        assert_eq!(m.tick(), Vec::new(), "после конца партии модель стоит");
    }

    #[test]
    fn keyboard_parsing() {
        type K = KeyboardController<std::vec::IntoIter<String>>;
        assert_eq!(K::parse("W"), [Action::Turn(Direction::Up)]);
        assert_eq!(K::parse("pq"), [Action::Pause, Action::Quit]);
        assert_eq!(K::parse("x ?"), []);
    }

    #[test]
    fn pause_freezes_model_and_views_see_it() {
        let lines = ["", "p", "", "", "p", ""].map(String::from).into_iter();
        let mut app = App { model: GameModel::new(Board::new(12, 6), 2), views: vec![Box::new(EventLogView)] };
        let mut log = Vec::new();
        app.run(&mut KeyboardController::new(lines), 100, &mut |s| log.push(s));
        assert_eq!(app.model.tick_no(), 3, "такты 2–4 прошли на паузе, модель стояла");
        assert!(log.iter().any(|l| l.contains("Paused")) && log.iter().any(|l| l.contains("Resumed")));
    }

    #[test]
    fn autopilot_restarts_after_crash() {
        let mut app = App { model: GameModel::new(Board::new(8, 5), 3), views: Vec::new() };
        app.run(&mut AutoPilot, 400, &mut |_| {});
        assert!(app.model.games() > 1);
    }
}
