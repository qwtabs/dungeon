use std::io;

use fight::Kind;

mod fight;
mod objects;
mod render;
mod walls;

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Floor,
    Wall,
    Exit,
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

const MAP: [&str; 25] = [
    "#########################",
    "#.#...#.......#.........#",
    "#.###.#.#.#####.#######.#",
    "#...#...#...........#...#",
    "###.#.#############.#.#.#",
    "#.#.#.#...#.......#.#.#.#",
    "#.#.###.#.#.#####.#.#.#.#",
    "#.#.....#...#.....#.#.#.#",
    "#.###########.#######.#.#",
    "#.....#...#.#...#.....#.#",
    "#.###.#.#.#.###.#.#####.#",
    "#.#.....#...#.#...#.....#",
    "#.#.#######.#.#####.#####",
    "#.#.#.....#...#...#.#...#",
    "#.###.###.#####.#.#.#.###",
    "#...#...#.....#.#...#...#",
    "#.#.###.#####.#.#######.#",
    "#.#.....#...#...#.......#",
    "#.#########.#####.#####.#",
    "#...#.........#...#.....#",
    "###.#####.###.#.#.#.#####",
    "#.#.....#...#.#.#.#.....#",
    "#.#####.###.#.###.#####.#",
    "#...........#.....#....X#",
    "#########################",
];

const fn parse_map() -> [[Tile; 25]; 25] {
    let mut grid = [[Tile::Floor; 25]; 25];
    let mut y = 0;
    while y < 25 {
        let bytes = MAP[y].as_bytes();
        let mut x = 0;
        while x < 25 {
            if bytes[x] == b'#' {
                grid[y][x] = Tile::Wall;
            } else if bytes[x] == b'X' {
                grid[y][x] = Tile::Exit;
            } else {
                grid[y][x] = Tile::Floor;
            }
            x += 1;
        }
        y += 1;
    }
    grid
}

const PRECOMPILED_GRID: [[Tile; 25]; 25] = parse_map();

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
    pub grid: [[Tile; 25]; 25],
    pub width: usize,
    pub height: usize,
    pub player: Player,
    pub chests: Vec<(usize, usize)>,
    pub monsters: Vec<Monster>,
    pub keys: usize,
    pub lives: u32,
    pub won: bool,
    seed: u64,
}

pub const KEY_PARTS: usize = 3;
const START: (usize, usize) = (1, 1);

pub struct Monster {
    pub x: usize,
    pub y: usize,
    home: (usize, usize),
    kind: Kind,
    health: u32,
}

impl Monster {
    fn new(x: usize, y: usize, kind: Kind) -> Self {
        Self {
            x,
            y,
            home: (x, y),
            kind,
            health: kind.health(),
        }
    }
}

impl World {
    fn new() -> Self {
        let height = 25;
        let width = 25;
        let player = Player::new(START.0, START.1);
        Self { 
            grid: PRECOMPILED_GRID, 
            width, 
            height, 
            player,
            chests: vec![(9, 17), (1, 21), (13, 1)],
            monsters: vec![Monster::new(11, 18, Kind::Trickster), Monster::new(2, 23, Kind::Brute), Monster::new(10, 1, Kind::Coward)],
            keys: 0,
            lives: 3,
            won: false,
            seed: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |d| d.as_nanos() as u64)
                | 1,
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

        if self.grid[next_y][next_x] == Tile::Exit {
            if self.keys == KEY_PARTS {
                self.won = true;
                println!("Ключ подошёл, дверь открылась. Вы выбрались из лабиринта!");
            } else {
                println!("Выход заперт. Частей ключа: {} из {}.", self.keys, KEY_PARTS);
            }
        } else if self.is_walkable(next_x, next_y) {
            self.player.x = next_x;
            self.player.y = next_y;
            println!("Вы продвинулись.");
            self.open_chest();
            if self.check_monsters() {
                return;
            }
            self.move_monsters();
            self.check_monsters();
        } else {
            println!("Стена лабиринта. Путь заблокирован.");
        }
    }

    fn open_chest(&mut self) {
        let pos = (self.player.x, self.player.y);
        if let Some(i) = self.chests.iter().position(|&c| c == pos) {
            self.chests.remove(i);
            self.keys += 1;
            println!("Вы открыли сундук и нашли часть ключа! ({} из {})", self.keys, KEY_PARTS);
        }
    }

    // Если игрок и монстр оказались в одной клетке, начинается бой
    fn check_monsters(&mut self) -> bool {
        let (px, py) = (self.player.x, self.player.y);
        let Some(i) = self.monsters.iter().position(|m| m.x == px && m.y == py) else {
            return false;
        };
        self.fight(i);
        true
    }

    fn random(&mut self, n: usize) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed % n as u64) as usize
    }

    // Монстры бродят не дальше 4 клеток от своего места
    fn move_monsters(&mut self) {
        for i in 0..self.monsters.len() {
            let (x, y) = (self.monsters[i].x, self.monsters[i].y);
            let home = self.monsters[i].home;
            let around = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
            let free: Vec<(usize, usize)> = around
                .into_iter()
                .filter(|&(nx, ny)| {
                    self.is_walkable(nx, ny) && nx.abs_diff(home.0) + ny.abs_diff(home.1) <= 4
                })
                .collect();
            if !free.is_empty() {
                let (nx, ny) = free[self.random(free.len())];
                self.monsters[i].x = nx;
                self.monsters[i].y = ny;
            }
        }
    }

    // Карта: вы = ^ > v <, C сундук, M монстр, X выход
    fn print_map(&self) {
        for y in (0..self.height).rev() {
            let line: String = (0..self.width)
                .map(|x| {
                    if (x, y) == (self.player.x, self.player.y) {
                        match self.player.direction {
                            Direction::South => '^',
                            Direction::East => '>',
                            Direction::North => 'v',
                            Direction::West => '<',
                        }
                    } else if self.monsters.iter().any(|m| (m.x, m.y) == (x, y)) {
                        'M'
                    } else if self.chests.contains(&(x, y)) {
                        'C'
                    } else {
                        match self.grid[y][x] {
                            Tile::Wall => '#',
                            Tile::Exit => 'X',
                            Tile::Floor => ' ',
                        }
                    }
                })
                .collect();
            println!("{}", line);
        }
    }
}

fn main() {
    let mut world = World::new();
    let mut input = String::new();

    println!("Лабиринт 25х25 готов.");

    loop {
        render::draw(&world);
        world.player.print_status();
        println!("Части ключа: {} из {}   Жизни: {}", world.keys, KEY_PARTS, world.lives);
        println!("Введи ход w,a,s,d или поворот q,e, карта m или stop: ");

        input.clear();
        if io::stdin().read_line(&mut input).expect("fail") == 0 {
            break;
        }
        let command = input.trim();

        match command {
            "stop" => {
                println!("Останавливаемся. Игра завершена.");
                break;
            }
            "w" | "s" | "a" | "d" => {
                world.move_player(command);
                if world.won || world.lives == 0 {
                    break;
                }
            }
            "m" => world.print_map(),
            "q" | "e" => {
                world.player.rotate(command);
            }
            _ => {
                println!("Некорректный ввод {}", command);
            }
        }
    }
}
