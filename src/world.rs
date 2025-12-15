use crate::constants::{FOV_RADIUS, MAX_ROOMS, ROOM_MAX, ROOM_MIN};
use rand::Rng;

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Wall,
    Floor,
}

#[derive(Clone)]
pub struct Entity {
    pub x: i32,
    pub y: i32,
    pub hp: i32,
    pub glyph: char,
    pub hostile: bool,
}

pub struct World {
    pub width: i32,
    pub height: i32,
    pub tiles: Vec<Tile>,
    pub entities: Vec<Entity>,
    pub player: usize,
    pub visible: Vec<bool>,
    pub explored: Vec<bool>,
    pub log: Vec<String>,
}

impl World {
    pub fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    pub fn tile(&self, x: i32, y: i32) -> Tile {
        self.tiles[self.idx(x, y)]
    }

    pub fn set_tile(&mut self, x: i32, y: i32, t: Tile) {
        let i = self.idx(x, y);
        self.tiles[i] = t;
    }
}

fn carve_room(world: &mut World, x: i32, y: i32, w: i32, h: i32) {
    for yy in y..y + h {
        for xx in x..x + w {
            world.set_tile(xx, yy, Tile::Floor);
        }
    }
}

fn carve_h(world: &mut World, x1: i32, x2: i32, y: i32) {
    for x in x1.min(x2)..=x1.max(x2) {
        world.set_tile(x, y, Tile::Floor);
    }
}

fn carve_v(world: &mut World, y1: i32, y2: i32, x: i32) {
    for y in y1.min(y2)..=y1.max(y2) {
        world.set_tile(x, y, Tile::Floor);
    }
}

pub fn generate_world(w: i32, h: i32) -> World {
    let tiles = vec![Tile::Wall; (w * h) as usize];
    let mut rng = rand::thread_rng();
    let mut rooms = Vec::new();

    let mut world = World {
        width: w,
        height: h,
        tiles,
        entities: Vec::new(),
        player: 0,
        visible: vec![false; (w * h) as usize],
        explored: vec![false; (w * h) as usize],
        log: Vec::new(),
    };

    for _ in 0..MAX_ROOMS {
        let rw = rng.gen_range(ROOM_MIN..=ROOM_MAX);
        let rh = rng.gen_range(ROOM_MIN..=ROOM_MAX);
        let rx = rng.gen_range(1..w - rw - 1);
        let ry = rng.gen_range(1..h - rh - 1);

        if rooms.iter().any(|&(x, y, ww, hh)| {
            rx < x + ww && rx + rw > x && ry < y + hh && ry + rh > y
        }) {
            continue;
        }

        carve_room(&mut world, rx, ry, rw, rh);

        if let Some(&(px, py, pw, ph)) = rooms.last() {
            let (cx, cy) = (rx + rw / 2, ry + rh / 2);
            let (pcx, pcy) = (px + pw / 2, py + ph / 2);
            if rng.gen_bool(0.5) {
                carve_h(&mut world, pcx, cx, pcy);
                carve_v(&mut world, pcy, cy, cx);
            } else {
                carve_v(&mut world, pcy, cy, pcx);
                carve_h(&mut world, pcx, cx, cy);
            }
        }

        rooms.push((rx, ry, rw, rh));
    }

    let (px, py, _, _) = rooms[0];
    world.entities.push(Entity {
        x: px + 1,
        y: py + 1,
        hp: 20,
        glyph: '@',
        hostile: false,
    });
    world.player = 0;

    for &(x, y, w, h) in rooms.iter().skip(1) {
        if rng.gen_bool(0.5) {
            world.entities.push(Entity {
                x: x + w / 2,
                y: y + h / 2,
                hp: 6,
                glyph: 'g',
                hostile: true,
            });
        }
    }

    world
}
