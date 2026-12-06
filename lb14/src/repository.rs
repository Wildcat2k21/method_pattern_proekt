//! Паттерн «Репозиторий»: доступ к сущностям как к коллекции в памяти,
//! независимо от того, где они хранятся на самом деле.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub type Id = u32;

/// Сущность с идентификатором.
pub trait Entity: Clone {
    fn id(&self) -> Id;
    fn set_id(&mut self, id: Id);
}

#[derive(Debug)]
pub enum RepoError {
    NotFound(Id),
    Io(io::Error),
    Corrupt { line: usize, reason: String },
}

impl fmt::Display for RepoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "запись {id} не найдена"),
            Self::Io(e) => write!(f, "ошибка ввода-вывода: {e}"),
            Self::Corrupt { line, reason } => write!(f, "строка {line} повреждена: {reason}"),
        }
    }
}

impl From<io::Error> for RepoError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// Интерфейс репозитория: коллекция сущностей с поиском по условию.
pub trait Repository<T: Entity> {
    /// Добавляет сущность и присваивает ей новый идентификатор.
    fn add(&mut self, item: T) -> Result<Id, RepoError>;
    fn get(&self, id: Id) -> Option<T>;
    fn update(&mut self, item: T) -> Result<(), RepoError>;
    fn remove(&mut self, id: Id) -> Result<T, RepoError>;
    /// Все сущности, удовлетворяющие условию, по возрастанию идентификатора.
    fn find(&self, pred: &dyn Fn(&T) -> bool) -> Vec<T>;

    fn all(&self) -> Vec<T> {
        self.find(&|_| true)
    }
}

// ---- Реализация 1: в памяти ----

pub struct InMemoryRepository<T> {
    items: BTreeMap<Id, T>,
    next_id: Id,
}

impl<T> Default for InMemoryRepository<T> {
    fn default() -> Self {
        Self { items: BTreeMap::new(), next_id: 1 }
    }
}

impl<T: Entity> Repository<T> for InMemoryRepository<T> {
    fn add(&mut self, mut item: T) -> Result<Id, RepoError> {
        let id = self.next_id;
        self.next_id += 1;
        item.set_id(id);
        self.items.insert(id, item);
        Ok(id)
    }
    fn get(&self, id: Id) -> Option<T> {
        self.items.get(&id).cloned()
    }
    fn update(&mut self, item: T) -> Result<(), RepoError> {
        let slot = self.items.get_mut(&item.id()).ok_or(RepoError::NotFound(item.id()))?;
        *slot = item;
        Ok(())
    }
    fn remove(&mut self, id: Id) -> Result<T, RepoError> {
        self.items.remove(&id).ok_or(RepoError::NotFound(id))
    }
    fn find(&self, pred: &dyn Fn(&T) -> bool) -> Vec<T> {
        self.items.values().filter(|i| pred(i)).cloned().collect()
    }
}

// ---- Реализация 2: TSV-файл через преобразователь (Data Mapper) ----

/// Преобразователь данных: сущность ↔ строка таблицы. Сущность о файле не знает.
pub trait Mapper<T> {
    fn header(&self) -> &'static str;
    fn to_row(&self, item: &T) -> Vec<String>;
    fn read_row(&self, cols: &[&str]) -> Result<T, String>;
}

/// Репозиторий поверх файла с колонками через табуляцию. В памяти — тот же
/// `InMemoryRepository`, после каждого изменения файл перезаписывается целиком.
pub struct FileRepository<T, M> {
    path: PathBuf,
    mapper: M,
    cache: InMemoryRepository<T>,
}

impl<T: Entity, M: Mapper<T>> FileRepository<T, M> {
    /// Открывает файл (или создаёт пустой) и загружает все строки.
    pub fn open(path: &Path, mapper: M) -> Result<Self, RepoError> {
        let mut cache = InMemoryRepository::default();
        if let Ok(text) = fs::read_to_string(path) {
            for (n, line) in text.lines().enumerate().skip(1).filter(|(_, l)| !l.is_empty()) {
                let cols: Vec<&str> = line.split('\t').collect();
                let item = mapper.read_row(&cols).map_err(|reason| RepoError::Corrupt { line: n + 1, reason })?;
                cache.next_id = cache.next_id.max(item.id() + 1);
                cache.items.insert(item.id(), item);
            }
        }
        let repo = Self { path: path.to_owned(), mapper, cache };
        repo.flush()?;
        Ok(repo)
    }

    fn flush(&self) -> Result<(), RepoError> {
        let mut text = format!("{}\n", self.mapper.header());
        for item in self.cache.items.values() {
            text.push_str(&self.mapper.to_row(item).join("\t"));
            text.push('\n');
        }
        fs::write(&self.path, text)?;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl<T: Entity, M: Mapper<T>> Repository<T> for FileRepository<T, M> {
    fn add(&mut self, item: T) -> Result<Id, RepoError> {
        let id = self.cache.add(item)?;
        self.flush()?;
        Ok(id)
    }
    fn get(&self, id: Id) -> Option<T> {
        self.cache.get(id)
    }
    fn update(&mut self, item: T) -> Result<(), RepoError> {
        self.cache.update(item)?;
        self.flush()
    }
    fn remove(&mut self, id: Id) -> Result<T, RepoError> {
        let item = self.cache.remove(id)?;
        self.flush()?;
        Ok(item)
    }
    fn find(&self, pred: &dyn Fn(&T) -> bool) -> Vec<T> {
        self.cache.find(pred)
    }
}
