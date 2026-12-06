//! Паттерн «Одиночка»: единственный на процесс контекст игры — активные настройки
//! и общая таблица рекордов, доступная из любого модуля и потока.

use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::settings::GameSettings;

/// Результат одной партии.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreRecord {
    pub player: String,
    pub score: u32,
}

pub struct GameContext {
    settings: GameSettings,
    leaderboard: Mutex<Vec<ScoreRecord>>,
}

/// Единственный экземпляр. `OnceLock` гарантирует однократную инициализацию
/// даже при одновременных вызовах из нескольких потоков.
static INSTANCE: OnceLock<GameContext> = OnceLock::new();

/// Повторная инициализация: контекст уже создан с другими настройками.
#[derive(Debug, PartialEq, Eq)]
pub struct AlreadyInitialized;

impl GameContext {
    /// Создаёт контекст. Конструктор закрыт: других способов получить
    /// `GameContext` нет, а второй вызов `init` возвращает ошибку.
    pub fn init(settings: GameSettings) -> Result<&'static GameContext, AlreadyInitialized> {
        let mut created = false;
        let ctx = INSTANCE.get_or_init(|| {
            created = true;
            GameContext { settings, leaderboard: Mutex::new(Vec::new()) }
        });
        created.then_some(ctx).ok_or(AlreadyInitialized)
    }

    /// Глобальная точка доступа. Паника, если контекст не создан: это ошибка
    /// порядка запуска программы, а не ситуация, которую нужно обрабатывать.
    pub fn instance() -> &'static GameContext {
        INSTANCE.get().expect("GameContext::init не вызван")
    }

    pub fn try_instance() -> Option<&'static GameContext> {
        INSTANCE.get()
    }

    pub fn settings(&self) -> &GameSettings {
        &self.settings
    }

    pub fn submit(&self, player: &str, score: u32) {
        self.board().push(ScoreRecord { player: player.into(), score });
    }

    /// Лучшие `n` результатов по убыванию очков.
    pub fn top(&self, n: usize) -> Vec<ScoreRecord> {
        let mut all = self.board().clone();
        all.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.player.cmp(&b.player)));
        all.truncate(n);
        all
    }

    fn board(&self) -> MutexGuard<'_, Vec<ScoreRecord>> {
        self.leaderboard.lock().expect("таблица рекордов отравлена паникой")
    }
}
