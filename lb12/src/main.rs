use std::io::{self, BufRead};

use lb12::{App, AutoPilot, BoardView, Controller, EventLogView, GameModel, KeyboardController, StatusLineView};
use snake_core::Board;

/// Контроллер-обёртка для демонстрации: автопилот плюс заранее заданные нажатия.
struct Scripted {
    pilot: AutoPilot,
    script: Vec<(u32, &'static str)>,
    step: u32,
}

impl Controller for Scripted {
    fn actions(&mut self, model: &GameModel) -> Vec<lb12::Action> {
        self.step += 1;
        match self.script.iter().find(|(t, _)| *t == self.step) {
            Some((_, keys)) => KeyboardController::<std::iter::Empty<String>>::parse(keys),
            None if model.status() == lb12::Status::Paused => Vec::new(),
            None => self.pilot.actions(model),
        }
    }
}

fn main() {
    let interactive = std::env::args().nth(1).as_deref() == Some("play");
    let model = GameModel::new(Board::new(20, 10), 7);
    let mut out = |text: String| println!("{text}");

    if interactive {
        // Одна строка — один такт: w a s d — повороты, p — пауза, r — заново, q — выход.
        println!("Управление: w/a/s/d + Enter — поворот и ход, Enter — ход, p — пауза, r — заново, q — выход");
        let mut app = App { model, views: vec![Box::new(BoardView { every: 1 }), Box::new(EventLogView)] };
        let stdin = io::stdin();
        let mut keyboard = KeyboardController::new(stdin.lock().lines().map_while(Result::ok));
        println!("{}", BoardView::frame(&app.model));
        let ticks = app.run(&mut keyboard, u32::MAX, &mut out);
        println!("Выход после {ticks} тактов. Счёт {}, рекорд {}", app.model.score(), app.model.best());
        return;
    }

    println!("=== MVC: одна модель, три представления, автопилот + сценарий нажатий ===");
    let mut app = App {
        model,
        views: vec![Box::new(BoardView { every: 0 }), Box::new(StatusLineView::new()), Box::new(EventLogView)],
    };
    let mut controller = Scripted { pilot: AutoPilot, script: vec![(25, "p"), (26, "w"), (28, "p")], step: 0 };
    let ticks = app.run(&mut controller, 260, &mut out);
    println!("\nТактов: {ticks}, партий: {}, рекорд: {}", app.model.games(), app.model.best());

    println!("\n=== Та же модель, другой набор представлений: только поле каждые 40 ходов ===");
    let mut app = App { model: GameModel::new(Board::new(20, 10), 7), views: vec![Box::new(BoardView { every: 40 })] };
    app.run(&mut AutoPilot, 81, &mut out);
}
