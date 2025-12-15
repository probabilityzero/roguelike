use crossterm::event::{poll, read, Event, KeyCode};
use std::time::Duration;
use crate::logic;

pub enum Action {
    Quit,
    Move(i32, i32),
    None,
}

pub fn poll_action(timeout_ms: u64) -> crossterm::Result<Action> {
    if poll(Duration::from_millis(timeout_ms))? {
        if let Event::Key(k) = read()? {
            match k.code {
                KeyCode::Char('q') => return Ok(Action::Quit),
                KeyCode::Up => return Ok(Action::Move(0, -1)),
                KeyCode::Down => return Ok(Action::Move(0, 1)),
                KeyCode::Left => return Ok(Action::Move(-1, 0)),
                KeyCode::Right => return Ok(Action::Move(1, 0)),
                _ => return Ok(Action::None),
            }
        }
    }
    Ok(Action::None)
}
