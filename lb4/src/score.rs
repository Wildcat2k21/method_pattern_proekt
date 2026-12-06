//! Паттерн «Декоратор»: правила начисления очков навешиваются друг на друга
//! во время выполнения, не меняя базового правила.

/// Обстоятельства поедания еды.
#[derive(Clone, Copy, Debug)]
pub struct EatEvent {
    /// Номер хода.
    pub tick: u32,
    /// Ходов с прошлого поедания.
    pub since_last: u32,
    /// Длина змейки после поедания.
    pub length: usize,
    /// Базовая ценность еды.
    pub value: u32,
}

/// Общий интерфейс базового правила и декораторов (Component).
pub trait ScoreRule {
    fn points(&self, e: &EatEvent) -> u32;
    fn describe(&self) -> String;
}

/// Базовое правило (ConcreteComponent): очки равны ценности еды.
pub struct BasePoints;

impl ScoreRule for BasePoints {
    fn points(&self, e: &EatEvent) -> u32 {
        e.value
    }
    fn describe(&self) -> String {
        "ценность".into()
    }
}

/// Комбо: еда, съеденная не позже чем через `window` ходов после предыдущей, даёт `+bonus`.
pub struct Combo {
    pub inner: Box<dyn ScoreRule>,
    pub window: u32,
    pub bonus: u32,
}

/// Бонус за длину: `+1` за каждые `per` сегментов.
pub struct LengthBonus {
    pub inner: Box<dyn ScoreRule>,
    pub per: usize,
}

/// Счастливые ходы: на ходах `[from, to)` итог умножается на `factor`.
pub struct HappyHour {
    pub inner: Box<dyn ScoreRule>,
    pub from: u32,
    pub to: u32,
    pub factor: u32,
}

/// Потолок очков за одно поедание.
pub struct Cap {
    pub inner: Box<dyn ScoreRule>,
    pub max: u32,
}

impl ScoreRule for Combo {
    fn points(&self, e: &EatEvent) -> u32 {
        let base = self.inner.points(e);
        if e.since_last <= self.window { base + self.bonus } else { base }
    }
    fn describe(&self) -> String {
        format!("{} + комбо(≤{} ходов: +{})", self.inner.describe(), self.window, self.bonus)
    }
}

impl ScoreRule for LengthBonus {
    fn points(&self, e: &EatEvent) -> u32 {
        self.inner.points(e) + (e.length / self.per) as u32
    }
    fn describe(&self) -> String {
        format!("{} + длина/{}", self.inner.describe(), self.per)
    }
}

impl ScoreRule for HappyHour {
    fn points(&self, e: &EatEvent) -> u32 {
        let base = self.inner.points(e);
        if (self.from..self.to).contains(&e.tick) { base * self.factor } else { base }
    }
    fn describe(&self) -> String {
        format!("({}) ×{} на ходах {}..{}", self.inner.describe(), self.factor, self.from, self.to)
    }
}

impl ScoreRule for Cap {
    fn points(&self, e: &EatEvent) -> u32 {
        self.inner.points(e).min(self.max)
    }
    fn describe(&self) -> String {
        format!("min({}, {})", self.inner.describe(), self.max)
    }
}

/// Удобная сборка цепочки декораторов: `ScoreBuilder::base().combo(5, 2).cap(10).build()`.
pub struct ScoreBuilder(Box<dyn ScoreRule>);

impl ScoreBuilder {
    pub fn base() -> Self {
        Self(Box::new(BasePoints))
    }
    pub fn combo(self, window: u32, bonus: u32) -> Self {
        Self(Box::new(Combo { inner: self.0, window, bonus }))
    }
    pub fn length_bonus(self, per: usize) -> Self {
        Self(Box::new(LengthBonus { inner: self.0, per }))
    }
    pub fn happy_hour(self, from: u32, to: u32, factor: u32) -> Self {
        Self(Box::new(HappyHour { inner: self.0, from, to, factor }))
    }
    pub fn cap(self, max: u32) -> Self {
        Self(Box::new(Cap { inner: self.0, max }))
    }
    pub fn build(self) -> Box<dyn ScoreRule> {
        self.0
    }
}
