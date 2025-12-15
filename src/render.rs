use crate::world::World;
use crossterm::{
    cursor::{MoveTo, Show},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
};
use std::io::stdout;

pub fn render(world: &World) {
    let mut out = stdout();
    let mut frame = String::new();

    for y in 0..world.height {
        for x in 0..world.width {
            let i = world.idx(x, y);
            if !world.explored[i] {
                frame.push(' ');
                continue;
            }
            if !world.visible[i] {
                frame.push('.');
                continue;
            }
            frame.push(match world.tile(x, y) {
                crate::world::Tile::Wall => '#',
                crate::world::Tile::Floor => '.',
            });
        }
        frame.push('\n');
    }

    execute!(out, MoveTo(0, 0), Print(frame)).unwrap();

    for e in &world.entities {
        if e.hp > 0 && world.visible[world.idx(e.x, e.y)] {
            execute!(
                out,
                MoveTo(e.x as u16, e.y as u16),
                SetForegroundColor(if e.hostile { Color::Red } else { Color::White }),
                Print(e.glyph),
                ResetColor
            )
            .unwrap();
        }
    }

    let log_y = world.height as u16;
    execute!(out, MoveTo(0, log_y), Print(" ".repeat(world.width as usize))).unwrap();
    if let Some(msg) = world.log.last() {
        execute!(out, MoveTo(0, log_y), Print(msg)).unwrap();
    }
}
