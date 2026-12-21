use std::io;

use crate::{Tile, World};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Trickster, // обманщик: часто притворяется
    Brute,     // громила: 5 здоровья
    Coward,    // трус: ранил вас и сбежал
}

impl Kind {
    pub fn health(self) -> u32 {
        if self == Kind::Brute { 5 } else { 3 }
    }

    fn name(self) -> &'static str {
        match self {
            Kind::Trickster => "Обманщик",
            Kind::Brute => "Громила",
            Kind::Coward => "Трус",
        }
    }
}

#[derive(Clone, Copy)]
enum Pose {
    High,
    Low,
    Open,
    Feint,
}

const HIGH: [&str; 12] = [
    r"   ____         ____    ",
    r"   \XXX\       /XXX/    ",
    r"    \XXX\     /XXX/     ",
    r"     \  \_____/  /      ",
    r"      \/  \ /  \/       ",
    r"      |   O O   |       ",
    r"      |  \vvv/  |       ",
    r"      |   ^^^   |       ",
    r"       \_______/        ",
    r"        /     \         ",
    r"       /       \        ",
    r"     _/         \_      ",
];

const LOW: [&str; 12] = [
    r"                        ",
    r"                        ",
    r"        _______         ",
    r"       /  \ /  \        ",
    r"      |   o o   |       ",
    r"      |  -vvv-  |       ",
    r"     __\_______/__      ",
    r"    /  /       \  \     ",
    r"   /  /         \  \    ",
    r" _/  /___________\  \_  ",
    r"<========XXXXXXXX=====> ",
    r"                        ",
];

const OPEN: [&str; 12] = [
    r"         _______        ",
    r"        /       \       ",
    r"       |  -   -  |      ",
    r"       |   ___   |      ",
    r"       |  / R \  |      ",
    r"       |  \___/  |      ",
    r"     ___\_______/___    ",
    r"    /    |     |    \   ",
    r"   O     |     |     O  ",
    r"         |_____|        ",
    r"         /     \        ",
    r"       _/       \_      ",
];

const FEINT: [&str; 12] = [
    r"         _______        ",
    r"        /       \       ",
    r"       |  -   o  |      ",
    r"       |   ___   |      ",
    r"       |  / R \  |      ",
    r"       |  \___/  |      ",
    r"     ___\_______/___    ",
    r"    /    |     |    \   ",
    r"   O     |     |     X  ",
    r"         |_____|        ",
    r"         /     \        ",
    r"       _/       \_      ",
];

impl World {
    // Бой с монстром номер i
    pub fn fight(&mut self, i: usize) {
        let kind = self.monsters[i].kind;
        println!("\n*** На вас напал монстр: {}! ***", kind.name());

        while self.lives > 0 {
            let pose = match (self.random(10), kind) {
                (0..=4, Kind::Trickster) if self.random(2) == 0 => Pose::Feint,
                (0..=2, _) => Pose::High,
                (3..=5, _) => Pose::Low,
                _ => Pose::Open,
            };
            let (art, text, right) = match pose {
                Pose::High => (HIGH, "Монстр заносит лапы над головой!", "a"),
                Pose::Low => (LOW, "Монстр пригнулся и метит по ногам!", "w"),
                Pose::Open => (OPEN, "Монстр рычит, закрыв глаза.", "f"),
                Pose::Feint => (FEINT, "Монстр рычит... и поглядывает на вас.", "s"),
            };

            println!("╔{}╗", "═".repeat(24));
            for row in art {
                println!("║{}║", row);
            }
            println!("╚{}╝", "═".repeat(24));
            println!("{}", text);
            println!(
                "Ваши жизни: {}   Здоровье монстра: {}",
                self.lives, self.monsters[i].health
            );

            let answer = loop {
                println!("a - отскочить, w - перепрыгнуть, f - ударить, s - отступить и ждать");
                println!("Твой ход: ");
                let mut input = String::new();
                if io::stdin().read_line(&mut input).expect("fail") == 0 {
                    std::process::exit(0);
                }
                match input.trim() {
                    "stop" => std::process::exit(0),
                    cmd @ ("a" | "w" | "f" | "s") => break cmd.to_string(),
                    _ => println!("В бою можно только a, w, f, s или stop."),
                }
            };

            if answer == right {
                if answer == "f" {
                    self.monsters[i].health -= 1;
                    println!("Точный удар!");
                    if self.monsters[i].health == 0 {
                        self.monsters.remove(i);
                        println!("Монстр повержен!");
                        return;
                    }
                } else {
                    println!("Вы увернулись.");
                }
            } else if answer == "s" {
                println!("Вы отступили. Ничего не произошло.");
            } else {
                self.lives -= 1;
                println!("Ошибка! Монстр вас ранил.");
                if kind == Kind::Coward && self.lives > 0 {
                    self.flee(i);
                    return;
                }
            }
        }

        println!("Жизни кончились. Игра окончена.");
    }

    // Трус прячется в случайной клетке подальше от игрока
    fn flee(&mut self, i: usize) {
        let (px, py) = (self.player.x, self.player.y);
        let mut places = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if self.grid[y][x] == Tile::Floor && x.abs_diff(px) + y.abs_diff(py) >= 8 {
                    places.push((x, y));
                }
            }
        }
        let (x, y) = places[self.random(places.len())];
        let m = &mut self.monsters[i];
        m.x = x;
        m.y = y;
        m.home = (x, y);
        println!("Трус захихикал и убежал прятаться!");
    }
}
