//! Паттерн «Адаптер»: сторонние устройства ввода с несовместимыми интерфейсами
//! приводятся к интерфейсу игры [`InputSource`].

use std::collections::VecDeque;

use snake_core::Direction;

/// Целевой интерфейс (Target): то, чего ждёт игровой цикл.
pub trait InputSource {
    fn name(&self) -> &str;
    /// Запрошенное направление на этом ходу, если оно есть.
    fn poll(&mut self) -> Option<Direction>;
}

// ---- Адаптируемые классы (Adaptee): «сторонний» код, менять который нельзя ----

/// Драйвер клавиатуры: отдаёт скан-коды набора 1 IBM PC.
/// Код нажатия — `0x01..=0x7F`, код отпускания — тот же код с битом `0x80`.
pub struct LegacyKeyboard {
    buffer: VecDeque<u8>,
}

impl LegacyKeyboard {
    pub const UP: u8 = 0x48;
    pub const DOWN: u8 = 0x50;
    pub const LEFT: u8 = 0x4B;
    pub const RIGHT: u8 = 0x4D;
    pub const W: u8 = 0x11;
    pub const A: u8 = 0x1E;
    pub const S: u8 = 0x1F;
    pub const D: u8 = 0x20;
    pub const SPACE: u8 = 0x39;

    pub fn with_buffer(codes: impl IntoIterator<Item = u8>) -> Self {
        Self { buffer: codes.into_iter().collect() }
    }

    /// Аппаратное прерывание: в буфер приходят коды нажатия и отпускания клавиши.
    pub fn key_stroke(&mut self, code: u8) {
        self.buffer.extend([code, code | 0x80]);
    }

    /// Следующий скан-код из буфера контроллера; `0` — буфер пуст.
    pub fn read_scancode(&mut self) -> u8 {
        self.buffer.pop_front().unwrap_or(0)
    }
}

/// Драйвер геймпада: положение аналогового стика, оси в `[-1.0, 1.0]`,
/// ось `y` направлена вверх. Каждый вызов возвращает очередной отсчёт.
pub struct Gamepad {
    samples: VecDeque<(f32, f32)>,
}

impl Gamepad {
    pub fn with_samples(samples: impl IntoIterator<Item = (f32, f32)>) -> Self {
        Self { samples: samples.into_iter().collect() }
    }

    pub fn push_sample(&mut self, x: f32, y: f32) {
        self.samples.push_back((x, y));
    }

    pub fn read_stick(&mut self) -> (f32, f32) {
        self.samples.pop_front().unwrap_or((0.0, 0.0))
    }
}

// ---- Адаптеры (Adapter) ----

/// Скан-коды → направление. Отпускания клавиш и посторонние клавиши
/// пропускаются; за один ход читается весь буфер до первого направления.
pub struct KeyboardAdapter {
    keyboard: LegacyKeyboard,
}

impl KeyboardAdapter {
    pub fn new(keyboard: LegacyKeyboard) -> Self {
        Self { keyboard }
    }

    /// Доступ к устройству — для имитации нажатий в демонстрации.
    pub fn device_mut(&mut self) -> &mut LegacyKeyboard {
        &mut self.keyboard
    }

    fn translate(code: u8) -> Option<Direction> {
        match code {
            LegacyKeyboard::UP | LegacyKeyboard::W => Some(Direction::Up),
            LegacyKeyboard::DOWN | LegacyKeyboard::S => Some(Direction::Down),
            LegacyKeyboard::LEFT | LegacyKeyboard::A => Some(Direction::Left),
            LegacyKeyboard::RIGHT | LegacyKeyboard::D => Some(Direction::Right),
            _ => None,
        }
    }
}

impl InputSource for KeyboardAdapter {
    fn name(&self) -> &str {
        "клавиатура (скан-коды)"
    }

    fn poll(&mut self) -> Option<Direction> {
        loop {
            match self.keyboard.read_scancode() {
                0 => return None,
                code if code & 0x80 != 0 => continue, // отпускание клавиши
                code => {
                    if let Some(dir) = Self::translate(code) {
                        return Some(dir);
                    }
                }
            }
        }
    }
}

/// Аналоговый стик → направление: внутри мёртвой зоны — нет команды,
/// иначе побеждает ось с большим отклонением.
pub struct GamepadAdapter {
    pad: Gamepad,
    dead_zone: f32,
}

impl GamepadAdapter {
    pub fn new(pad: Gamepad, dead_zone: f32) -> Self {
        Self { pad, dead_zone }
    }

    pub fn device_mut(&mut self) -> &mut Gamepad {
        &mut self.pad
    }

    pub fn translate(x: f32, y: f32, dead_zone: f32) -> Option<Direction> {
        if x.abs().max(y.abs()) < dead_zone {
            None
        } else if x.abs() >= y.abs() {
            Some(if x > 0.0 { Direction::Right } else { Direction::Left })
        } else {
            Some(if y > 0.0 { Direction::Up } else { Direction::Down })
        }
    }
}

impl InputSource for GamepadAdapter {
    fn name(&self) -> &str {
        "геймпад (аналоговый стик)"
    }

    fn poll(&mut self) -> Option<Direction> {
        let (x, y) = self.pad.read_stick();
        Self::translate(x, y, self.dead_zone)
    }
}
