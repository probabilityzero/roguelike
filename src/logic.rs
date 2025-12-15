use crate::world::{Entity, Tile, World};

pub fn try_move(world: &mut World, id: usize, dx: i32, dy: i32) {
    let (nx, ny) = (world.entities[id].x + dx, world.entities[id].y + dy);
    if !world.in_bounds(nx, ny) {
        return;
    }

    let target = world
        .entities
        .iter()
        .enumerate()
        .find(|(i, e)| *i != id && e.hp > 0 && e.x == nx && e.y == ny)
        .map(|(i, _)| i);

    if let Some(tid) = target {
        if world.entities[id].hostile != world.entities[tid].hostile {
            world.entities[tid].hp -= 2;
            world.log.push("Hit!".into());
        }
    } else if world.tile(nx, ny) == Tile::Floor {
        world.entities[id].x = nx;
        world.entities[id].y = ny;
    }
}

pub fn enemy_turns(world: &mut World) {
    let (px, py) = {
        let p = &world.entities[world.player];
        (p.x, p.y)
    };

    for i in 0..world.entities.len() {
        if i == world.player || world.entities[i].hp <= 0 {
            continue;
        }
        let dx = (px - world.entities[i].x).signum();
        let dy = (py - world.entities[i].y).signum();
        try_move(world, i, dx, dy);
    }
}
