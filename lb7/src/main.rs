use lb7::{Game, History, Input, SegmentKind, Turn, segments};
use snake_core::{Board, Direction};

fn main() {
    let board = Board::new(16, 9);
    let mut game = Game::new(board, 21);
    let mut history = History::default();

    println!("=== Команда: партия как последовательность команд ===");
    println!("Старт: счёт {}, длина {}\n{}", game.score, game.snake.len(), game.render());

    println!("\nНеприменимая команда не выполняется и не попадает в журнал:");
    match history.run(&mut game, Box::new(Turn::new(Direction::Left))) {
        Ok(()) => println!("  выполнена (ошибка!)"),
        Err(e) => println!("  Turn(←): {e}; записей в журнале: {}", history.len()),
    }

    'game: for _ in 0..45 {
        for input in game.bot_inputs() {
            if let Err(e) = history.run(&mut game, input.into_command()) {
                println!("  стоп: {e}");
                break 'game;
            }
        }
    }
    println!("\nПосле {} команд: ход {}, счёт {}, длина {}", history.len(), game.ticks, game.score, game.snake.len());
    println!("{}", game.render());

    println!("\n=== Итератор журнала: прямой обход (первые 6) и обратный (последние 6) ===");
    let first: Vec<String> = history.iter().take(6).map(|r| format!("#{} {}", r.seq, r.command.describe())).collect();
    let last: Vec<String> =
        history.iter().rev().take(6).map(|r| format!("#{} {}", r.seq, r.command.describe())).collect();
    println!("  iter():       {}", first.join(", "));
    println!("  iter().rev(): {}", last.join(", "));
    let turns = history.iter().filter(|r| matches!(r.command.input(), Input::Turn(_))).count();
    let eats = (&history).into_iter().filter(|r| r.command.describe().contains("съедено")).count();
    println!("  поворотов {turns}, шагов {}, из них с едой {eats}", history.len() - turns);

    println!("\n=== Итератор сегментов змейки ===");
    for seg in segments(&game.snake).filter(|s| s.kind != SegmentKind::Body) {
        println!("  {:?}: #{} {} '{}'", seg.kind, seg.index, seg.cell, seg.glyph);
    }
    let joints: String = segments(&game.snake).map(|s| s.glyph).collect();
    let bends = segments(&game.snake).filter(|s| "┌┐└┘".contains(s.glyph)).count();
    println!("  от головы к хвосту: {joints}");
    println!("  сегментов {} (ExactSizeIterator::len), изгибов {bends}", segments(&game.snake).len());

    println!("\n=== Команда: отмена последних 12 команд ===");
    let snapshot_score = game.score;
    for line in history.rewind(&mut game, 12) {
        println!("  undo {line}");
    }
    println!("Ход {}, счёт {} (было {snapshot_score}), длина {}", game.ticks, game.score, game.snake.len());
    println!("{}", game.render());

    println!("\n=== Команда: повтор записи на новой партии с тем же зерном ===");
    let recording = history.recording();
    let mut replay_game = Game::new(board, 21);
    let mut replay = History::default();
    for input in &recording {
        replay.run(&mut replay_game, input.into_command()).expect("запись воспроизводима");
    }
    println!(
        "Повторено {} команд: ход {}, счёт {}, состояние совпадает с исходной партией: {}",
        recording.len(),
        replay_game.ticks,
        replay_game.score,
        replay_game == game
    );
}
