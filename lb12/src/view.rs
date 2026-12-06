//! Представления (View): по-разному показывают одну и ту же модель.
//! Только читают её и ничего в ней не меняют.

use snake_core::TextCanvas;

use crate::model::{Change, GameModel, Status};

pub trait View {
    /// Реакция на изменения модели; `Some` — что вывести.
    fn update(&mut self, model: &GameModel, changes: &[Change]) -> Option<String>;
}

/// Поле целиком. Перерисовывается на важных событиях или каждые `every` тактов.
pub struct BoardView {
    pub every: u32,
}

impl BoardView {
    pub fn frame(model: &GameModel) -> String {
        let mut c = TextCanvas::new(model.board());
        if let Some(f) = model.food() {
            c.put(f, '*');
        }
        for (i, &cell) in model.snake().body().iter().enumerate() {
            c.put(cell, if i == 0 { '@' } else { 'o' });
        }
        let status = match model.status() {
            Status::Running => "",
            Status::Paused => "  [ПАУЗА]",
            Status::Over => "  [КОНЕЦ ПАРТИИ: r — заново, q — выход]",
        };
        format!("Счёт {}  Рекорд {}  Ход {}{status}\n{c}", model.score(), model.best(), model.tick_no())
    }
}

impl View for BoardView {
    fn update(&mut self, model: &GameModel, changes: &[Change]) -> Option<String> {
        let important = changes.iter().any(|c| matches!(c, Change::Crashed(_) | Change::Paused | Change::Restarted));
        let periodic = self.every > 0 && changes.contains(&Change::Moved) && model.tick_no().is_multiple_of(self.every);
        (important || periodic).then(|| Self::frame(model))
    }
}

/// Строка состояния (HUD): при смене статуса или партии и на каждых 5 очках.
pub struct StatusLineView {
    last: Option<(u32, u32, Status)>,
}

impl StatusLineView {
    pub fn new() -> Self {
        Self { last: None }
    }
}

impl Default for StatusLineView {
    fn default() -> Self {
        Self::new()
    }
}

impl View for StatusLineView {
    fn update(&mut self, model: &GameModel, _: &[Change]) -> Option<String> {
        let now = (model.score() / 5, model.games(), model.status());
        if self.last == Some(now) {
            return None;
        }
        self.last = Some(now);
        Some(format!(
            "[HUD] партия {} | счёт {:>2} | рекорд {:>2} | длина {:>2} | интервал {} мс | {:?}",
            model.games(),
            model.score(),
            model.best(),
            model.snake().len(),
            model.interval_ms(),
            model.status()
        ))
    }
}

/// Журнал событий для отладки: всё, кроме обычных шагов и поворотов.
pub struct EventLogView;

impl View for EventLogView {
    fn update(&mut self, model: &GameModel, changes: &[Change]) -> Option<String> {
        let shown: Vec<String> = changes
            .iter()
            .filter(|c| !matches!(c, Change::Moved | Change::Turned(_)))
            .map(|c| format!("{c:?}"))
            .collect();
        (!shown.is_empty()).then(|| format!("[LOG] ход {:>3}: {}", model.tick_no(), shown.join(", ")))
    }
}
