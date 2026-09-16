use std::io;

fn main() {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut d = 0;
    
   loop {
        println!("текущие координаты: {} {}", x, y);
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("ошибка");
        
        match input.trim() {
            "w" => {
                match d {
                    0 => y += 1,
                    1 => x += 1,
                    2 => y -= 1,
                    3 => x -= 1,
                    _ => {}
                    }
            println!("вы прошли вперед");
        }    
            "s" => {
                match d {
                    0 => y -= 1,
                    1 => x -= 1,
                    2 => y += 1,
                    3 => x += 1,
                    _ => {}
                    }
            println!("вы прошли назад");
        }
            "a" => {
                match d {
                    0 => x -= 1,
                    1 => y += 1,
                    2 => x += 1,
                    3 => y -= 1,
                    _ => {}
                    }
            println!("вы прошли налево");
        }
            "d" => {
                match d {
                    0 => x += 1,
                    1 => y -= 1,
                    2 => x -= 1,
                    3 => y += 1,
                    _ => {}
                    }
            println!("вы прошли направо");
        }
            "q" => {
                println!("вы развернулись на лево d = {}", d);
                d -= 1;
                if d < 0 {
                    d = 3;
                    }
                }    
            "e" => {
            println!("вы развернулись на право d = {}", d);
             d += 1;
                if d < 0 {
                    d = 3;
                    }
                }
            _ => println!("{}", input.trim()),
        }
        
    }
}
