use std::io;

mod render;
mod walls;

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Floor,
    Wall,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Direction {
    South,
    East,
    North,
    West,
}

impl Direction {
    fn rotate(self, side: &str) -> Self {
        let current_val = self as usize;
        let next_val = if side == "q" {
            (current_val + 3) % 4
        } else if side == "e" {
            (current_val + 1) % 4
        } else {
            current_val
        };
        
        match next_val {
            0 => Direction::South,
            1 => Direction::East,
            2 => Direction::North,
            _ => Direction::West,
        }
    }
}

const MAP: [&str; 50] = [
    "##################################################",
    "#.#.........#.............#...#.....#.....#.....##",
    "#.###.#.#####.#########.#.#.#.#.#.#.###.#.###.#.##",
    "#...#.#.............#...#.#.#.....#...#.#...#.#.##",
    "###.#.#############.#.###.#.#########.#.###.###.##",
    "#.#.#.#...#.......#.#.#...#...#.........#.#.....##",
    "#.#.###.#.#.#####.#...#.#####.#.#######.#.#####.##",
    "#.#.....#...#.......#.#.......#.#.......#.....#.##",
    "#.###########.#######.#########.#.#######.#####.##",
    "#...........#...#.....#...#...#.#...#.....#.....##",
    "#.#########.###.#.#####.###.#.#.#.#.#.###.#.###.##",
    "#.....#.....#.#...#...#.....#...#.#.#.#...#...#.##",
    "#.###.#.#####.#####.#.#.###########.#.#.#.###.#.##",
    "#.#...#.........#.#.#...#.............#.#...#...##",
    "#.#.###.#.#####.#.#.#####.###########.#.#######.##",
    "#.#.#...#...#.#...#.#...#.....#.......#.#.....#.##",
    "###.#.#####.#.###.#.#.#.#.###.#.#######.#.###.#.##",
    "#...#.....#.#...#.#.#.#.#...#.#.......#...#...#.##",
    "#.#.#####.#.#.#.#.#.#.#####.#.#######.#####.###.##",
    "#.#.#...#.#.#.#...#.#.#.....#.....#.#.#.....#...##",
    "#.###.#.#.#.#######.#.#.#########.#.#.#.#####.####",
    "#.....#.#...#...#...#.#...#.....#.#...#.........##",
    "#######.#####.#.#.###.###.#.###.#.#.###########.##",
    "#.......#...#.#.#.#.......#...#...#.....#...#...##",
    "#.#.#####.#.#.#.#.#.#########.###########.#.#.####",
    "#.#.#.....#...#...#.#...#...#.........#...#.#...##",
    "#.#.#.#############.###.#.#.###.#####.#.###.######",
    "#.#.#.....#.........#...#.#...#.....#...#...#...##",
    "#.#######.#.######.##.###.###.#####.#####.###.#.##",
    "#.....#...#...#.......#...#.#...#...#...#.....#.##",
    "###.#.#.#####.#####.#.#.###.###.#.###.#.#######.##",
    "#...#.#.....#.......#.#...#.#...#.#...#...#...#.##",
    "#.#########.###.###.#.###.#.#.#####.#####.#.#.#.##",
    "#.#.....#...#.#...#.#...#.#.#.....#...#.#...#.#.##",
    "#.#.#.#.#.###.#.#.#.###.#.#.#####.###.#.#####.#.##",
    "#...#.#.#...#.#.#...#...#.#...........#.........##",
    "#####.#####.#.#.#####.#.#.#############.#######.##",
    "#.....#...#.#.#.#.....#.#.#.......#.....#...#...##",
    "#.###.#.#.#.#.#.#.#######.#.#####.#.#####.#.######",
    "#.#...#.#...#.....#.....#...#.....#.#...#.#.....##",
    "#.#####.###########.###.#.###.#####.###.#.#####.##",
    "#.....#.............#.#.#.#...#.........#.#...#.##",
    "#.###.###############.#.###.#############.###.#.##",
    "#...........#.........#...#...#...............#.##",
    "#####.###.###.#.#########.#.#.#.###############.##",
    "#.....#...#...#...#.......#.#.......#.......#...##",
    "#.#########.#####.#.#################.#####.#.#.##",
    "#...............#.....................#.......#.##",
    "##################################################",
    "##################################################",
];

const fn parse_map() -> [[Tile; 50]; 50] {
    let mut grid = [[Tile::Floor; 50]; 50];
    let mut y = 0;
    while y < 50 {
        let bytes = MAP[y].as_bytes();
        let mut x = 0;
        while x < 50 {
            if bytes[x] == b'#' {
                grid[y][x] = Tile::Wall;
            } else {
                grid[y][x] = Tile::Floor;
            }
            x += 1;
        }
        y += 1;
    }
    grid
}

const PRECOMPILED_GRID: [[Tile; 50]; 50] = parse_map();

pub struct Player {
    pub x: usize,
    pub y: usize,
    pub direction: Direction,
}

impl Player {
    fn new(x: usize, y: usize) -> Self {
        Self {
            x,
            y,
            direction: Direction::South,
        }
    }

    fn print_status(&self) {
        println!("Ваша позиция = {} {}", self.x, self.y);
    }

    fn rotate(&mut self, side: &str) {
        let old_direction = self.direction;
        self.direction = self.direction.rotate(side);

        if self.direction != old_direction {
            if side == "q" {
                println!("Вы повернули голову налево d = {:?}", self.direction);
            } else if side == "e" {
                println!("Вы повернули голову направо d = {:?}", self.direction);
            }
        }
    }
}

pub struct World {
    pub grid: [[Tile; 50]; 50],
    pub width: usize,
    pub height: usize,
    pub player: Player,
}

impl World {
    fn new() -> Self {
        let height = 50;
        let width = 50;
        let player = Player::new(1, 1);
        Self { 
            grid: PRECOMPILED_GRID, 
            width, 
            height, 
            player 
        }
    }

    fn is_walkable(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        self.grid[y][x] == Tile::Floor
    }

    fn move_player(&mut self, command: &str) {
        let p = &self.player;
        let mut next_x = p.x;
        let mut next_y = p.y;

        match command {
            "w" => match p.direction {
                Direction::South  => next_y += 1,
                Direction::East    => next_x += 1,
                Direction::North => if p.y > 0 { next_y -= 1; },
                Direction::West     => if p.x > 0 { next_x -= 1; },
            },
            "s" => match p.direction {
                Direction::South  => if p.y > 0 { next_y -= 1; },
                Direction::East    => if p.x > 0 { next_x -= 1; },
                Direction::North => next_y += 1,
                Direction::West     => next_x += 1,
            },
            "a" => match p.direction {
                Direction::South  => if p.x > 0 { next_x -= 1; },
                Direction::East    => next_y += 1,
                Direction::North => next_x += 1,
                Direction::West     => if p.y > 0 { next_y -= 1; },
            },
            "d" => match p.direction {
                Direction::South  => next_x += 1,
                Direction::East    => if p.y > 0 { next_y -= 1; },
                Direction::North => if p.x > 0 { next_x -= 1; },
                Direction::West     => next_y += 1,
            },
            _ => return,
        }

        if self.is_walkable(next_x, next_y) {
            self.player.x = next_x;
            self.player.y = next_y;
            println!("Вы продвинулись.");
        } else {
            println!("Стена лабиринта. Путь заблокирован.");
        }
    }
}

fn main() {
    let mut world = World::new();
    let mut input = String::new();

    println!("Лабиринт 50х50 готов.");

    loop {
        render::draw(&world);
        world.player.print_status();
        println!("Введи ход w,a,s,d или поворот q,e или stop: ");

        input.clear();
        io::stdin().read_line(&mut input).expect("fail");
        let command = input.trim();

        match command {
            "stop" => {
                println!("Останавливаемся. Игра завершена.");
                break;
            }
            "w" | "s" | "a" | "d" => {
                world.move_player(command);
            }
            "q" | "e" => {
                world.player.rotate(command);
            }
            _ => {
                println!("Некорректный ввод {}", command);
            }
        }
    }
}
