//! Паттерн «Строитель»: пошаговая сборка настроек партии с проверкой на последнем шаге.

use std::fmt;
use std::time::Duration;

use snake_core::{Board, Cell, Direction, SpeedRules, TextCanvas, rules};

/// Поведение на границе поля.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallMode {
    /// Удар о край поля завершает партию.
    Solid,
    /// Змейка выходит с противоположной стороны.
    Wrap,
}

/// Готовые настройки партии. Поля закрыты: получить объект можно только
/// через [`GameSettingsBuilder::build`], поэтому невалидных настроек не бывает.
#[derive(Clone, Debug, PartialEq)]
pub struct GameSettings {
    player: String,
    board: Board,
    initial_len: usize,
    start_dir: Direction,
    speed: SpeedRules,
    walls: WallMode,
    food_on_field: usize,
    obstacles: Vec<Cell>,
}

impl GameSettings {
    pub fn builder() -> GameSettingsBuilder {
        GameSettingsBuilder::default()
    }

    pub fn player(&self) -> &str {
        &self.player
    }
    pub fn board(&self) -> Board {
        self.board
    }
    pub fn walls(&self) -> WallMode {
        self.walls
    }
    pub fn speed(&self) -> SpeedRules {
        self.speed
    }
    pub fn food_on_field(&self) -> usize {
        self.food_on_field
    }

    /// Стартовое тело змейки по настройкам.
    pub fn initial_snake(&self) -> Vec<Cell> {
        rules::initial_snake(&self.board, self.initial_len, self.start_dir)
    }

    /// Стартовая картинка поля: препятствия `#`, голова `@`, тело `o`.
    pub fn preview(&self) -> TextCanvas {
        let mut canvas = TextCanvas::new(self.board);
        for &cell in &self.obstacles {
            canvas.put(cell, '#');
        }
        for (i, cell) in self.initial_snake().into_iter().enumerate() {
            canvas.put(cell, if i == 0 { '@' } else { 'o' });
        }
        canvas
    }
}

impl fmt::Display for GameSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "игрок {:<8} поле {:>2}×{:<2} длина {} старт {} края {:<7} еды {} препятствий {:>2} ход {}→{} мс",
            self.player,
            self.board.width,
            self.board.height,
            self.initial_len,
            self.start_dir.arrow(),
            match self.walls {
                WallMode::Solid => "стена",
                WallMode::Wrap => "сквозь",
            },
            self.food_on_field,
            self.obstacles.len(),
            self.speed.base.as_millis(),
            self.speed.min.as_millis(),
        )
    }
}

/// Ошибки, которые обнаруживает [`GameSettingsBuilder::build`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsError {
    EmptyPlayerName,
    BoardTooSmall { width: i32, height: i32 },
    SnakeDoesNotFit { len: usize },
    ObstacleOutside(Cell),
    ObstacleOnSnake(Cell),
    TooMuchFood { requested: usize, free: usize },
    SpeedRange { base: Duration, min: Duration },
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPlayerName => write!(f, "не задано имя игрока"),
            Self::BoardTooSmall { width, height } => {
                write!(f, "поле {width}×{height} меньше минимального {MIN_SIDE}×{MIN_SIDE}")
            }
            Self::SnakeDoesNotFit { len } => write!(f, "змейка длины {len} не помещается от центра поля"),
            Self::ObstacleOutside(c) => write!(f, "препятствие {c} за пределами поля"),
            Self::ObstacleOnSnake(c) => write!(f, "препятствие {c} лежит на стартовой змейке"),
            Self::TooMuchFood { requested, free } => {
                write!(f, "еды {requested}, а свободных клеток только {free}")
            }
            Self::SpeedRange { base, min } => {
                write!(f, "начальный интервал {base:?} меньше минимального {min:?}")
            }
        }
    }
}

impl std::error::Error for SettingsError {}

const MIN_SIDE: i32 = 5;

/// Строитель настроек. Каждый метод принимает и возвращает строитель по значению,
/// поэтому вызовы складываются в цепочку; всё, что не задано, берётся по умолчанию.
#[derive(Clone, Debug)]
pub struct GameSettingsBuilder {
    player: String,
    board: Board,
    initial_len: usize,
    start_dir: Direction,
    speed: SpeedRules,
    walls: WallMode,
    food_on_field: usize,
    obstacles: Vec<Cell>,
}

impl Default for GameSettingsBuilder {
    fn default() -> Self {
        Self {
            player: "player".into(),
            board: Board::new(20, 15),
            initial_len: 3,
            start_dir: Direction::Right,
            speed: SpeedRules::default(),
            walls: WallMode::Solid,
            food_on_field: 1,
            obstacles: Vec::new(),
        }
    }
}

impl GameSettingsBuilder {
    pub fn player(mut self, name: impl Into<String>) -> Self {
        self.player = name.into();
        self
    }

    pub fn board(mut self, width: i32, height: i32) -> Self {
        self.board = Board::new(width, height);
        self
    }

    pub fn snake(mut self, len: usize, dir: Direction) -> Self {
        self.initial_len = len;
        self.start_dir = dir;
        self
    }

    pub fn tick(mut self, base_ms: u64, min_ms: u64) -> Self {
        self.speed.base = Duration::from_millis(base_ms);
        self.speed.min = Duration::from_millis(min_ms);
        self
    }

    pub fn walls(mut self, mode: WallMode) -> Self {
        self.walls = mode;
        self
    }

    pub fn food(mut self, count: usize) -> Self {
        self.food_on_field = count;
        self
    }

    pub fn obstacle(mut self, cell: Cell) -> Self {
        self.obstacles.push(cell);
        self
    }

    /// Горизонтальная стена из `len` клеток, начиная с `from`.
    pub fn wall_line(mut self, from: Cell, len: i32) -> Self {
        self.obstacles.extend((0..len).map(|dx| Cell::new(from.x + dx, from.y)));
        self
    }

    /// Последний шаг: проверка согласованности всех параметров вместе.
    pub fn build(self) -> Result<GameSettings, SettingsError> {
        if self.player.trim().is_empty() {
            return Err(SettingsError::EmptyPlayerName);
        }
        let Board { width, height } = self.board;
        if width < MIN_SIDE || height < MIN_SIDE {
            return Err(SettingsError::BoardTooSmall { width, height });
        }
        let snake = rules::initial_snake(&self.board, self.initial_len, self.start_dir);
        if self.initial_len == 0 || snake.len() < self.initial_len {
            return Err(SettingsError::SnakeDoesNotFit { len: self.initial_len });
        }
        for &cell in &self.obstacles {
            if !self.board.contains(cell) {
                return Err(SettingsError::ObstacleOutside(cell));
            }
            if snake.contains(&cell) {
                return Err(SettingsError::ObstacleOnSnake(cell));
            }
        }
        let occupied: Vec<Cell> = snake.iter().chain(&self.obstacles).copied().collect();
        let free = rules::free_cells(&self.board, &occupied).len();
        if self.food_on_field == 0 || self.food_on_field > free {
            return Err(SettingsError::TooMuchFood { requested: self.food_on_field, free });
        }
        if self.speed.base < self.speed.min {
            return Err(SettingsError::SpeedRange { base: self.speed.base, min: self.speed.min });
        }
        Ok(GameSettings {
            player: self.player.trim().to_owned(),
            board: self.board,
            initial_len: self.initial_len,
            start_dir: self.start_dir,
            speed: self.speed,
            walls: self.walls,
            food_on_field: self.food_on_field,
            obstacles: self.obstacles,
        })
    }
}

/// Распорядитель (Director): знает, в каком порядке вызывать шаги строителя
/// для типовых режимов игры.
pub struct Presets;

impl Presets {
    pub fn classic(player: &str) -> Result<GameSettings, SettingsError> {
        GameSettings::builder().player(player).build()
    }

    pub fn arcade(player: &str) -> Result<GameSettings, SettingsError> {
        GameSettings::builder().player(player).board(24, 12).walls(WallMode::Wrap).food(5).tick(120, 50).build()
    }

    pub fn maze(player: &str) -> Result<GameSettings, SettingsError> {
        GameSettings::builder()
            .player(player)
            .board(16, 9)
            .snake(4, Direction::Up)
            .wall_line(Cell::new(2, 2), 4)
            .wall_line(Cell::new(10, 2), 4)
            .wall_line(Cell::new(2, 6), 4)
            .wall_line(Cell::new(10, 6), 4)
            .food(3)
            .tick(180, 80)
            .build()
    }
}
