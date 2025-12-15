use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{poll, read, Event, KeyCode},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{
        disable_raw_mode, enable_raw_mode, size, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use rand::Rng;
use std::{
    io::{stdout, Write},
    time::Duration,
};

const FOV_RADIUS: i32 = 8;
const MAX_ROOMS: usize = 30;
const ROOM_MIN: i32 = 4;
const ROOM_MAX: i32 = 10;

#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Wall,
    Floor,
}

#[derive(Clone)]
struct Entity {
    x: i32,
    y: i32,
    hp: i32,
    glyph: char,
    hostile: bool,
}

struct World {
    width: i32,
    height: i32,
    tiles: Vec<Tile>,
    entities: Vec<Entity>,
    player: usize,
    visible: Vec<bool>,
    explored: Vec<bool>,
    log: Vec<String>,
}

impl World {
    fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }

    fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    fn tile(&self, x: i32, y: i32) -> Tile {
        self.tiles[self.idx(x, y)]
    }

    fn set_tile(&mut self, x: i32, y: i32, t: Tile) {
        let i = self.idx(x, y);
        self.tiles[i] = t;
    }
}

/* ---------- dungeon generation ---------- */
mod constants;
mod world;
mod fov;
mod logic;
mod render;
mod input;

use crossterm::{
    cursor::{Hide, Show},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, size, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::stdout;

fn main() -> std::io::Result<()> {
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen, Hide)?;

    let (w, h) = size()?;
    let mut world = world::generate_world(w as i32, h as i32 - 1);

    // main loop: explicit ordering to avoid temporal coupling or hidden state.
    loop {
        // 1) update visibility
        fov::compute_fov(&mut world);

        // 2) render current state
        render::render(&world);

        // 3) handle input (non-mutating until an action is returned)
        match input::poll_action(100)? {
            input::Action::Quit => break,
            input::Action::Move(dx, dy) => {
                // we capture the player index before mutably borrowing world in try_move
                let player_idx = world.player;
                logic::try_move(&mut world, player_idx, dx, dy);
                logic::enemy_turns(&mut world);
            }
            input::Action::None => {}
        }
    }

    execute!(out, Show, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
        }
