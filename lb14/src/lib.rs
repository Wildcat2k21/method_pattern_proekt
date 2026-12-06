//! ЛР14. Паттерн работы с данными «Репозиторий» в игре «Змейка».

pub mod model;
pub mod repository;

use snake_core::{Board, Direction, Rng, Snake, rules};

pub use model::{GameResult, Player, PlayerMapper, ResultMapper};
pub use repository::{Entity, FileRepository, Id, InMemoryRepository, Mapper, RepoError, Repository};

/// Сервис рекордов — бизнес-логика. Зависит только от интерфейса `Repository`,
/// поэтому одинаково работает с памятью и с файлами.
pub struct ScoreService<P: Repository<Player>, R: Repository<GameResult>> {
    pub players: P,
    pub results: R,
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub name: String,
    pub games: usize,
    pub best: u32,
    pub average: f64,
    pub longest: usize,
}

impl<P: Repository<Player>, R: Repository<GameResult>> ScoreService<P, R> {
    /// Регистрация: имя уникально без учёта регистра.
    pub fn register(&mut self, name: &str, board: (i32, i32)) -> Result<Id, String> {
        let lower = name.to_lowercase();
        if !self.players.find(&|p: &Player| p.name.to_lowercase() == lower).is_empty() {
            return Err(format!("имя «{name}» уже занято"));
        }
        self.players.add(Player { id: 0, name: name.into(), favorite_board: board }).map_err(|e| e.to_string())
    }

    pub fn player_by_name(&self, name: &str) -> Option<Player> {
        self.players.find(&|p: &Player| p.name == name).into_iter().next()
    }

    pub fn record(&mut self, player_id: Id, outcome: Outcome) -> Result<Id, String> {
        self.players.get(player_id).ok_or(format!("игрок {player_id} не найден"))?;
        let r = GameResult {
            id: 0,
            player_id,
            score: outcome.score,
            length: outcome.length,
            ticks: outcome.ticks,
            end: outcome.end.into(),
        };
        self.results.add(r).map_err(|e| e.to_string())
    }

    pub fn rename(&mut self, player_id: Id, new_name: &str) -> Result<(), String> {
        let mut p = self.players.get(player_id).ok_or(format!("игрок {player_id} не найден"))?;
        p.name = new_name.into();
        self.players.update(p).map_err(|e| e.to_string())
    }

    /// Удаление игрока вместе с его результатами.
    pub fn delete_player(&mut self, player_id: Id) -> Result<usize, String> {
        self.players.remove(player_id).map_err(|e| e.to_string())?;
        let own = self.results.find(&|r: &GameResult| r.player_id == player_id);
        for r in &own {
            self.results.remove(r.id).map_err(|e| e.to_string())?;
        }
        Ok(own.len())
    }

    /// Лучшие `n` результатов с именами игроков.
    pub fn leaderboard(&self, n: usize) -> Vec<(String, u32, u32)> {
        let mut all = self.results.all();
        all.sort_by(|a, b| b.score.cmp(&a.score).then(a.ticks.cmp(&b.ticks)).then(a.id.cmp(&b.id)));
        all.into_iter()
            .take(n)
            .map(|r| {
                let name = self.players.get(r.player_id).map_or("?".into(), |p| p.name);
                (name, r.score, r.ticks)
            })
            .collect()
    }

    pub fn summary(&self, player_id: Id) -> Option<Summary> {
        let p = self.players.get(player_id)?;
        let own = self.results.find(&|r: &GameResult| r.player_id == player_id);
        let total: u32 = own.iter().map(|r| r.score).sum();
        Some(Summary {
            name: p.name,
            games: own.len(),
            best: own.iter().map(|r| r.score).max().unwrap_or(0),
            average: if own.is_empty() { 0.0 } else { f64::from(total) / own.len() as f64 },
            longest: own.iter().map(|r| r.length).max().unwrap_or(0),
        })
    }
}

/// Итог партии, сыгранной ботом.
#[derive(Clone, Copy, Debug)]
pub struct Outcome {
    pub score: u32,
    pub length: usize,
    pub ticks: u32,
    pub end: &'static str,
}

/// Настоящая партия жадного бота: результаты для репозитория не выдуманы.
pub fn simulate(board: (i32, i32), seed: u64) -> Outcome {
    let board = Board::new(board.0, board.1);
    let mut rng = Rng::seeded(seed);
    let mut snake = Snake::new(&board, 3, Direction::Right);
    let mut food = rng.pick(&rules::free_cells(&board, snake.body()));
    let (mut score, mut ticks) = (0, 0);
    let end = loop {
        if ticks >= 1000 {
            break "лимит";
        }
        let head = snake.head();
        let target = food.unwrap_or(head);
        let best = Direction::ALL
            .into_iter()
            .filter(|&d| d != snake.dir().opposite() && rules::check_move(&board, snake.body(), head.step(d)).is_ok())
            .min_by_key(|&d| (head.step(d).x - target.x).abs() + (head.step(d).y - target.y).abs());
        if let Some(d) = best {
            snake.turn(d);
        }
        let eats = food == Some(snake.next_head());
        if snake.step(&board, eats).is_err() {
            break if best.is_none() { "тупик" } else { "столкновение" };
        }
        ticks += 1;
        if eats {
            score += 1;
            food = rng.pick(&rules::free_cells(&board, snake.body()));
        }
    };
    Outcome { score, length: snake.len(), ticks, end }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("lb14_{name}_{}.tsv", std::process::id()))
    }

    fn scenario<P: Repository<Player>, R: Repository<GameResult>>(
        s: &mut ScoreService<P, R>,
    ) -> Vec<(String, u32, u32)> {
        let ann = s.register("ann", (12, 8)).unwrap();
        let bob = s.register("bob", (16, 10)).unwrap();
        assert!(s.register("ANN", (5, 5)).is_err());
        for seed in 0..3 {
            s.record(ann, simulate((12, 8), seed)).unwrap();
            s.record(bob, simulate((16, 10), seed)).unwrap();
        }
        s.leaderboard(4)
    }

    #[test]
    fn same_service_same_results_on_both_storages() {
        let mut mem = ScoreService { players: InMemoryRepository::default(), results: InMemoryRepository::default() };
        let (pp, rp) = (temp("p"), temp("r"));
        let mut file = ScoreService {
            players: FileRepository::open(&pp, PlayerMapper).unwrap(),
            results: FileRepository::open(&rp, ResultMapper).unwrap(),
        };
        assert_eq!(scenario(&mut mem), scenario(&mut file));
        let _ = (std::fs::remove_file(pp), std::fs::remove_file(rp));
    }

    #[test]
    fn file_repository_persists_and_continues_ids() {
        let path = temp("persist");
        {
            let mut repo = FileRepository::open(&path, PlayerMapper).unwrap();
            repo.add(Player { id: 0, name: "ann".into(), favorite_board: (10, 6) }).unwrap();
            let id = repo.add(Player { id: 0, name: "bob".into(), favorite_board: (12, 8) }).unwrap();
            repo.remove(id).unwrap();
        }
        let mut repo = FileRepository::open(&path, PlayerMapper).unwrap();
        assert_eq!(repo.all().len(), 1);
        let id = repo.add(Player { id: 0, name: "eve".into(), favorite_board: (8, 8) }).unwrap();
        assert_eq!(id, 2, "идентификатор продолжает счёт после перезагрузки");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn corrupt_file_is_reported_with_line_number() {
        let path = temp("corrupt");
        std::fs::write(&path, "id\tname\tboard\n1\tann\t10x6\nx\tbob\t5x5\n").unwrap();
        match FileRepository::open(&path, PlayerMapper) {
            Err(RepoError::Corrupt { line, .. }) => assert_eq!(line, 3),
            other => panic!("ожидалась ошибка формата, получено {:?}", other.map(|_| ())),
        }
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn delete_player_cascades_to_results() {
        let mut s = ScoreService { players: InMemoryRepository::default(), results: InMemoryRepository::default() };
        scenario(&mut s);
        assert_eq!(s.delete_player(1), Ok(3));
        assert!(s.results.all().iter().all(|r| r.player_id == 2));
    }
}
