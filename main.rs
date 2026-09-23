use std::io;

struct Player {
    x: usize,
    y: usize,
    d: i32,
}

impl Player {
    fn handle_input(&mut self, command: &str, map: &[usize]) {
        let old_x = self.x;
        let old_y = self.y;

        match command {
            "w" => {
                match self.d {
                    0 => self.y += 1,
                    1 => self.x += 1,
                    2 => if self.y > 0 { self.y -= 1; },
                    3 => if self.x > 0 { self.x -= 1; },
                    _ => {}
                }
                println!("вы прошли вперед");
            }
            "s" => {
                match self.d {
                    0 => if self.y > 0 { self.y -= 1; },
                    1 => if self.x > 0 { self.x -= 1; },
                    2 => self.y += 1,
                    3 => self.x += 1,
                    _ => {}
                }
                println!("вы прошли назад");
            }
            "a" => {
                match self.d {
                    0 => if self.x > 0 { self.x -= 1; },
                    1 => self.y += 1,
                    2 => self.x += 1,
                    3 => if self.y > 0 { self.y -= 1; },
                    _ => {}
                }
                println!("вы прошли налево");
            }
            "d" => {
                match self.d {
                    0 => self.x += 1,
                    1 => if self.y > 0 { self.y -= 1; },
                    2 => if self.x > 0 { self.x -= 1; },
                    3 => self.y += 1,
                    _ => {}
                }
                println!("вы прошли направо");
            }
            "q" => {
                self.d -= 1;
                if self.d < 0 {
                    self.d = 3;
                }
                println!("вы повернулись налево d = {}", self.d);
                return;
            }
            "e" => {
                self.d += 1;
                if self.d > 3 {
                    self.d = 0;
                }
                println!("вы повернулись направо d = {}", self.d);
                return;
            }
            _ => {
                println!("{}", command);
                return;
            }
        }

        if self.x > 5 || self.y > 5 {
            println!("Там край карты! Шаг отменен.");
            self.x = old_x;
            self.y = old_y;
        } else {
            let index = self.y * 6 + self.x;
            if map[index] == 1 {
                println!("Там стена! Шаг отменен.");
                self.x = old_x;
                self.y = old_y;
            }
        }
    }
}

fn print_map(player: &Player, map: &[usize]) {
    println!("\n--- КАРТА ---");
    for y in (0..6).rev() {
        for x in 0..6 {
            if x == player.x && y == player.y {
                print!("P ");
            } else {
                let index = y * 6 + x;
                if map[index] == 1 {
                    print!("# ");
                } else {
                    print!(". ");
                }
            }
        }
        println!();
    }
    println!("-------------\n");
}

fn main() {
    let mut player = Player { x: 0, y: 0, d: 0 };

    let map = [
        0, 0, 0, 0, 0, 0,
        1, 1, 0, 1, 1, 1,
        0, 0, 0, 0, 1, 0,
        0, 1, 1, 0, 1, 0,
        0, 1, 0, 0, 0, 0,
        1, 1, 1, 1, 1, 1,
    ];

    loop {
        print_map(&player, &map);
        
        println!("текущие координаты: {} {}", player.x, player.y);

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("ошибка");

        player.handle_input(input.trim(), &map);
    }
}
