use crate::{Tile, World, Direction};
use crate::objects::{self, Art};
use crate::walls::{SPRITES, W, H};

// Переводит клетку "dx вбок, dy вперёд" в координаты карты
fn cell(world: &World, dx: i32, dy: i32) -> Option<(usize, usize)> {
    let (rx, ry) = match world.player.direction {
        Direction::East    => (dy, -dx),
        Direction::North => (-dx, -dy),
        Direction::West     => (-dy, dx),
        Direction::South  => (dx, dy),
    };

    let x_res = world.player.x as i32 + rx;
    let y_res = world.player.y as i32 + ry;

    if x_res < 0 || y_res < 0 {
        return None;
    }

    let x = x_res as usize;
    let y = y_res as usize;

    if x >= world.width || y >= world.height {
        return None;
    }

    Some((x, y))
}

fn is_wall(world: &World, dx: i32, dy: i32) -> bool {
    cell(world, dx, dy).map_or(true, |(x, y)| world.grid[y][x] != Tile::Floor)
}

// Рисует картинку по центру экрана
fn put(screen: &mut [[char; W]; H], art: &Art) {
    let width = art.rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let left = (W - width) / 2;
    for (i, row) in art.rows.iter().enumerate() {
        let start = row.len() - row.trim_start().len();
        let end = row.trim_end().len();
        for (x, ch) in row.chars().enumerate() {
            if x >= start && x < end {
                screen[art.top + i][left + x] = ch;
            }
        }
    }
}

// Сундуки, монстры и дверь на 1-3 клетки прямо впереди
fn draw_objects(world: &World, screen: &mut [[char; W]; H]) {
    let mut visible: Vec<&Art> = Vec::new();
    for d in 1..=3 {
        let Some((x, y)) = cell(world, 0, d) else { break };
        let i = d as usize - 1;
        match world.grid[y][x] {
            Tile::Wall => break,
            Tile::Exit => {
                visible.push(&objects::DOOR[i]);
                break;
            }
            Tile::Floor => {}
        }
        if world.monsters.iter().any(|m| (m.x, m.y) == (x, y)) {
            visible.push(&objects::MONSTER[i]);
        } else if world.chests.contains(&(x, y)) {
            visible.push(&objects::CHEST[i]);
        }
    }
    // сначала дальние, потом ближние
    for art in visible.into_iter().rev() {
        put(screen, art);
    }
}

pub fn draw(world: &World) {
    let mut screen = [[' '; W]; H];

    for s in SPRITES.iter() {
        if !is_wall(world, s.dx, s.dy) {
            continue;
        }
        for (y, row) in s.rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch != '`' {
                    screen[y][x] = ch;
                }
            }
        }
    }

    draw_objects(world, &mut screen);

    println!("╔{}╗", "═".repeat(W));
    for row in screen.iter() {
        let line: String = row.iter().collect();
        println!("║{}║", line);
    }
    println!("╚{}╝", "═".repeat(W));
}

