use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use lb10::{Commentator, HighScore, Key, Observer, Session, Stats, TransitionLog};
use snake_core::{Board, Direction, rules};

/// «Игрок» в состоянии Playing: стрелка к еде, если поворот безопасен.
fn player_key(s: &Session) -> Option<Key> {
    let g = &s.game;
    let head = g.snake.head();
    let food = g.food?;
    Direction::ALL
        .into_iter()
        .filter(|&d| d != g.snake.dir().opposite() && rules::check_move(&g.board, g.snake.body(), head.step(d)).is_ok())
        .min_by_key(|&d| {
            let n = head.step(d);
            (n.x - food.x).abs() + (n.y - food.y).abs()
        })
        .filter(|&d| d != g.snake.dir())
        .map(Key::Arrow)
}

fn as_observer<T: Observer + 'static>(rc: &Rc<RefCell<T>>) -> Rc<RefCell<dyn Observer>> {
    rc.clone()
}

fn main() {
    let mut s = Session::new(Board::new(14, 8), 2026);

    let log = Rc::new(RefCell::new(TransitionLog::default()));
    let best = Rc::new(RefCell::new(HighScore::default()));
    let stats = Rc::new(RefCell::new(Stats::default()));
    let commentator = Rc::new(RefCell::new(Commentator::default()));
    for o in [as_observer(&log), as_observer(&best), as_observer(&stats)] {
        s.bus.subscribe(&o);
    }
    let commentator_dyn = as_observer(&commentator);
    s.bus.subscribe(&commentator_dyn);
    println!("Подписчиков: {}", s.bus.subscriber_count());

    // Сценарий нажатий по номерам тактов; в остальное время в Playing рулит «игрок».
    let script: HashMap<u32, Key> = HashMap::from([
        (2, Key::Arrow(Direction::Up)), // в меню стрелки игнорируются
        (3, Key::Enter),
        (5, Key::Arrow(Direction::Up)), // во время отсчёта — тоже
        (20, Key::Pause),
        (21, Key::Arrow(Direction::Down)), // на паузе — тоже
        (26, Key::Pause),
    ]);
    let mut quiet_since = None;
    let mut games_left = 2; // после первой партии — ещё две
    println!("\n=== Сеанс: такт → причина → переход состояния ===");
    for t in 1..=600 {
        let before = s.state_name();
        s.tick();
        if before != s.state_name() {
            println!("  такт {t:>3}: {:<14} {before:>9} → {}", "(время)", s.state_name());
        }
        let key = script.get(&t).copied().or_else(|| match s.state_name() {
            "Playing" => player_key(&s),
            "GameOver" if games_left > 0 => Some(Key::Enter),
            "GameOver" => Some(Key::Menu),
            _ => None,
        });
        if let Some(k) = key {
            let before = s.state_name();
            s.key(k);
            if script.contains_key(&t) || before != s.state_name() {
                println!("  такт {t:>3}: {:<14} {before:>9} → {}", format!("{k:?}"), s.state_name());
            }
            if before == "GameOver" && k == Key::Enter {
                games_left -= 1;
            }
        }
        // Комментатор уходит с трансляции, как только началась вторая партия.
        if quiet_since.is_none() && stats.borrow().games == 2 {
            s.bus.unsubscribe(&commentator_dyn);
            quiet_since = Some(t);
            println!("  такт {t:>3}: комментатор отписался, подписчиков {}", s.bus.subscriber_count());
        }
        if s.state_name() == "Menu" && games_left == 0 {
            break;
        }
    }

    println!("\n=== Наблюдатели после сеанса ===");
    println!("TransitionLog ({} переходов):", log.borrow().lines.len());
    for line in &log.borrow().lines {
        println!("  {line}");
    }
    println!("Commentator (отписан на такте {}):", quiet_since.unwrap_or(0));
    for line in &commentator.borrow().said {
        println!("  {line}");
    }
    let b = best.borrow();
    println!("HighScore: итоги партий {:?}, лучший {}, рекорд обновлялся: {:?}", b.scores, b.best, b.broken_at);
    println!("Stats: {:?}", stats.borrow());

    drop(stats);
    println!("\nПосле drop(stats) подписчиков: {} (слабая ссылка умерла)", s.bus.subscriber_count());
    println!("Всего событий опубликовано: {}", s.bus.delivered);
}
