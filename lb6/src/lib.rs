//! ЛР6. Структурный паттерн «Заместитель» в игре «Змейка»: онлайн-таблица рекордов
//! за тремя заместителями — виртуальным (ленивое подключение), кеширующим и защищающим.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

/// Результат партии, отправляемый на сервер.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub player: String,
    pub score: u32,
    pub ticks: u32,
    pub length: usize,
}

impl Entry {
    pub fn new(player: &str, score: u32, ticks: u32, length: usize) -> Self {
        Self { player: player.into(), score, ticks, length }
    }
}

/// «1 ход», «3 хода», «5 ходов».
pub fn ticks_word(n: u32) -> String {
    let word = match (n % 10, n % 100) {
        (1, r) if r != 11 => "ход",
        (2..=4, r) if !(12..=14).contains(&r) => "хода",
        _ => "ходов",
    };
    format!("{n} {word}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardError {
    Rejected(String),
}

impl fmt::Display for BoardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rejected(why) => write!(f, "отклонено: {why}"),
        }
    }
}

/// Общий интерфейс реального объекта и заместителей (Subject).
pub trait Leaderboard {
    fn top(&self, n: usize) -> Vec<Entry>;
    fn submit(&self, entry: Entry) -> Result<(), BoardError>;
}

/// Модельное время и счётчики сети, общие для сервера и демонстрации.
#[derive(Default, Debug)]
pub struct Network {
    pub now_ms: Cell<u64>,
    pub connects: Cell<u32>,
    pub requests: Cell<u32>,
    pub busy_ms: Cell<u64>,
}

impl Network {
    pub fn advance(&self, ms: u64) {
        self.now_ms.set(self.now_ms.get() + ms);
    }

    fn spend(&self, ms: u64) {
        self.requests.set(self.requests.get() + 1);
        self.busy_ms.set(self.busy_ms.get() + ms);
        self.advance(ms);
    }
}

/// Реальный объект (RealSubject): «удалённый сервер». Подключение стоит 300 мс,
/// каждый запрос — 120 мс модельного времени.
pub struct RemoteLeaderboard {
    net: Rc<Network>,
    rows: RefCell<Vec<Entry>>,
}

impl RemoteLeaderboard {
    pub const CONNECT_MS: u64 = 300;
    pub const REQUEST_MS: u64 = 120;

    pub fn connect(net: Rc<Network>) -> Self {
        net.connects.set(net.connects.get() + 1);
        net.advance(Self::CONNECT_MS);
        let rows = vec![Entry::new("ann", 64, 210, 40), Entry::new("bob", 51, 180, 33), Entry::new("eve", 38, 150, 27)];
        Self { net, rows: RefCell::new(rows) }
    }
}

impl Leaderboard for RemoteLeaderboard {
    fn top(&self, n: usize) -> Vec<Entry> {
        self.net.spend(Self::REQUEST_MS);
        let mut rows = self.rows.borrow().clone();
        rows.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.player.cmp(&b.player)));
        rows.truncate(n);
        rows
    }

    fn submit(&self, entry: Entry) -> Result<(), BoardError> {
        self.net.spend(Self::REQUEST_MS);
        self.rows.borrow_mut().push(entry);
        Ok(())
    }
}

/// Виртуальный заместитель: подключается к серверу только при первом обращении.
/// Игрок, который не открывал таблицу рекордов, не платит за подключение.
pub struct LazyLeaderboard {
    net: Rc<Network>,
    real: RefCell<Option<Rc<RemoteLeaderboard>>>,
}

impl LazyLeaderboard {
    pub fn new(net: Rc<Network>) -> Self {
        Self { net, real: RefCell::new(None) }
    }

    pub fn is_connected(&self) -> bool {
        self.real.borrow().is_some()
    }

    fn real(&self) -> Rc<RemoteLeaderboard> {
        Rc::clone(
            self.real.borrow_mut().get_or_insert_with(|| Rc::new(RemoteLeaderboard::connect(Rc::clone(&self.net)))),
        )
    }
}

impl Leaderboard for LazyLeaderboard {
    fn top(&self, n: usize) -> Vec<Entry> {
        self.real().top(n)
    }
    fn submit(&self, entry: Entry) -> Result<(), BoardError> {
        self.real().submit(entry)
    }
}

/// Кеширующий заместитель: HUD спрашивает таблицу каждый ход, а сервер —
/// не чаще раза в `ttl_ms`. Отправка результата сбрасывает кеш.
pub struct CachedLeaderboard<L: Leaderboard> {
    inner: L,
    net: Rc<Network>,
    ttl_ms: u64,
    cache: RefCell<Option<(u64, usize, Vec<Entry>)>>,
    pub hits: Cell<u32>,
}

impl<L: Leaderboard> CachedLeaderboard<L> {
    pub fn new(inner: L, net: Rc<Network>, ttl_ms: u64) -> Self {
        Self { inner, net, ttl_ms, cache: RefCell::new(None), hits: Cell::new(0) }
    }
}

impl<L: Leaderboard> Leaderboard for CachedLeaderboard<L> {
    fn top(&self, n: usize) -> Vec<Entry> {
        let now = self.net.now_ms.get();
        if let Some((at, size, rows)) = &*self.cache.borrow()
            && now - at < self.ttl_ms
            && *size >= n
        {
            self.hits.set(self.hits.get() + 1);
            return rows.iter().take(n).cloned().collect();
        }
        let rows = self.inner.top(n);
        *self.cache.borrow_mut() = Some((self.net.now_ms.get(), n, rows.clone()));
        rows
    }

    fn submit(&self, entry: Entry) -> Result<(), BoardError> {
        let result = self.inner.submit(entry);
        self.cache.borrow_mut().take();
        result
    }
}

/// Защищающий заместитель: пропускает на сервер только правдоподобные результаты.
/// Лучшая еда стоит 10 очков, а за ход съедается не больше одной, поэтому
/// очков не может быть больше `10 × ходов`, а длина не больше `3 + ходов`.
pub struct GuardedLeaderboard<L: Leaderboard> {
    inner: L,
    pub blocked: RefCell<Vec<(Entry, String)>>,
}

impl<L: Leaderboard> GuardedLeaderboard<L> {
    pub const MAX_POINTS_PER_TICK: u32 = 10;

    pub fn new(inner: L) -> Self {
        Self { inner, blocked: RefCell::new(Vec::new()) }
    }

    pub fn validate(e: &Entry) -> Result<(), String> {
        let name_ok =
            (1..=12).contains(&e.player.chars().count()) && e.player.chars().all(|c| c.is_alphanumeric() || c == '_');
        if !name_ok {
            return Err(format!("недопустимое имя «{}»", e.player));
        }
        if e.score > e.ticks * Self::MAX_POINTS_PER_TICK {
            return Err(format!("{} очков за {} невозможно", e.score, ticks_word(e.ticks)));
        }
        if e.length > 3 + e.ticks as usize {
            return Err(format!("длина {} за {} невозможна", e.length, ticks_word(e.ticks)));
        }
        Ok(())
    }
}

impl<L: Leaderboard> Leaderboard for GuardedLeaderboard<L> {
    fn top(&self, n: usize) -> Vec<Entry> {
        self.inner.top(n)
    }

    fn submit(&self, entry: Entry) -> Result<(), BoardError> {
        match Self::validate(&entry) {
            Ok(()) => self.inner.submit(entry),
            Err(why) => {
                self.blocked.borrow_mut().push((entry, why.clone()));
                Err(BoardError::Rejected(why))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_word_agrees_with_number() {
        let words: Vec<String> = [1, 3, 5, 11, 21, 112, 124].map(ticks_word).into();
        assert_eq!(words, ["1 ход", "3 хода", "5 ходов", "11 ходов", "21 ход", "112 ходов", "124 хода"]);
    }

    #[test]
    fn lazy_proxy_connects_on_first_call_only() {
        let net = Rc::new(Network::default());
        let board = LazyLeaderboard::new(Rc::clone(&net));
        assert_eq!(net.connects.get(), 0);
        assert!(!board.is_connected());
        board.top(3);
        board.top(3);
        assert_eq!(net.connects.get(), 1);
        assert_eq!(net.requests.get(), 2);
    }

    #[test]
    fn cache_serves_within_ttl_and_resets_on_submit() {
        let net = Rc::new(Network::default());
        let board = CachedLeaderboard::new(RemoteLeaderboard::connect(Rc::clone(&net)), Rc::clone(&net), 1000);
        board.top(3);
        net.advance(500);
        board.top(2); // меньше закешированного — из кеша
        assert_eq!((net.requests.get(), board.hits.get()), (1, 1));
        board.top(5); // больше закешированного — на сервер
        assert_eq!(net.requests.get(), 2);
        board.submit(Entry::new("zoe", 99, 300, 50)).unwrap();
        assert_eq!(board.top(1)[0].player, "zoe", "после отправки кеш сброшен");
        net.advance(2000);
        board.top(1);
        assert_eq!(net.requests.get(), 5);
    }

    #[test]
    fn guard_blocks_implausible_entries_without_network() {
        let net = Rc::new(Network::default());
        let board = GuardedLeaderboard::new(RemoteLeaderboard::connect(Rc::clone(&net)));
        assert!(board.submit(Entry::new("ok_1", 50, 5, 8)).is_ok());
        for bad in
            [Entry::new("", 1, 1, 3), Entry::new("x y", 1, 1, 3), Entry::new("a", 51, 5, 8), Entry::new("a", 1, 5, 9)]
        {
            assert!(matches!(board.submit(bad), Err(BoardError::Rejected(_))));
        }
        assert_eq!(net.requests.get(), 1);
        assert_eq!(board.blocked.borrow().len(), 4);
    }

    #[test]
    fn proxies_compose_and_keep_interface() {
        let net = Rc::new(Network::default());
        let board: Box<dyn Leaderboard> = Box::new(GuardedLeaderboard::new(CachedLeaderboard::new(
            LazyLeaderboard::new(Rc::clone(&net)),
            Rc::clone(&net),
            1000,
        )));
        assert!(board.submit(Entry::new("cheat", 1000, 10, 4)).is_err());
        assert_eq!(net.connects.get(), 0, "отклонённая отправка не открыла соединение");
        assert_eq!(board.top(3).len(), 3);
        assert_eq!(net.connects.get(), 1);
    }
}
