//! Паттерн «Пул потоков»: фиксированное число рабочих потоков берёт задачи
//! из общей очереди. Очередь — канал «производитель — потребитель»:
//! производитель — `execute`, потребители — рабочие потоки.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
    handle: Option<JoinHandle<usize>>,
}

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<Sender<Job>>,
    /// Сколько задач выполнил каждый рабочий — заполняется при завершении пула.
    pub done_per_worker: Vec<usize>,
}

impl ThreadPool {
    /// Пул из `size` рабочих потоков с именами `pool-1`, `pool-2`, …
    pub fn new(size: usize) -> Self {
        assert!(size > 0, "пулу нужен хотя бы один поток");
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (1..=size)
            .map(|id| {
                let receiver: Arc<Mutex<Receiver<Job>>> = Arc::clone(&receiver);
                let handle = thread::Builder::new()
                    .name(format!("pool-{id}"))
                    .spawn(move || {
                        let mut done = 0;
                        loop {
                            // Блокировка держится только на время получения задачи,
                            // выполняется задача уже без неё.
                            let next = receiver.lock().expect("очередь не отравлена").recv();
                            match next {
                                Ok(job) => {
                                    job();
                                    done += 1;
                                }
                                Err(_) => return done, // отправитель закрыт — задач больше не будет
                            }
                        }
                    })
                    .expect("поток создаётся");
                Worker { handle: Some(handle) }
            })
            .collect();
        Self { workers, sender: Some(sender), done_per_worker: Vec::new() }
    }

    pub fn size(&self) -> usize {
        self.workers.len()
    }

    /// Поставить задачу в очередь без результата.
    pub fn execute(&self, job: impl FnOnce() + Send + 'static) {
        self.sender.as_ref().expect("пул не остановлен").send(Box::new(job)).expect("рабочие потоки живы");
    }

    /// Поставить задачу и получить «обещание» её результата (Future / Promise).
    pub fn submit<R: Send + 'static>(&self, job: impl FnOnce() -> R + Send + 'static) -> Promise<R> {
        let (tx, rx) = mpsc::channel();
        self.execute(move || {
            let _ = tx.send(job()); // получатель мог уже отказаться от результата
        });
        Promise { rx }
    }

    /// Корректное завершение: закрыть очередь, дождаться, пока рабочие доделают
    /// уже поставленные задачи, собрать статистику.
    pub fn shutdown(&mut self) -> &[usize] {
        drop(self.sender.take());
        if self.done_per_worker.is_empty() {
            self.done_per_worker = self
                .workers
                .iter_mut()
                .filter_map(|w| w.handle.take())
                .map(|h| h.join().expect("рабочий поток без паники"))
                .collect();
        }
        &self.done_per_worker
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Результат, который появится позже.
pub struct Promise<R> {
    rx: Receiver<R>,
}

impl<R> Promise<R> {
    /// Дождаться результата.
    pub fn wait(self) -> R {
        self.rx.recv().expect("задача завершилась без результата (паника в задаче)")
    }

    /// Результат, если он уже готов; не блокирует.
    pub fn try_take(&self) -> Option<R> {
        self.rx.try_recv().ok()
    }
}
