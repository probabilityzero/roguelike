use crate::world::World;
use crate::constants::FOV_RADIUS;

pub fn compute_fov(world: &mut World) {
    world.visible.fill(false);
    let p = &world.entities[world.player];
    for dy in -FOV_RADIUS..=FOV_RADIUS {
        for dx in -FOV_RADIUS..=FOV_RADIUS {
            let x = p.x + dx;
            let y = p.y + dy;
            if world.in_bounds(x, y) && dx * dx + dy * dy <= FOV_RADIUS * FOV_RADIUS {
                let i = world.idx(x, y);
                world.visible[i] = true;
                world.explored[i] = true;
            }
        }
    }
}
