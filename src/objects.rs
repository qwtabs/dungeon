// Картинки для расстояний 1, 2 и 3 клетки. top - строка экрана, с которой рисовать
pub struct Art {
    pub top: usize,
    pub rows: &'static [&'static str],
}

pub const MONSTER: [Art; 3] = [
    Art { top: 4, rows: &[
        r"  /\    /\  ",
        r" /  \__/  \ ",
        r"|  (o)(o)  |",
        r"|  \vvvv/  |",
        r" \  ^^^^  / ",
        r"  /_/  \_\  ",
    ] },
    Art { top: 5, rows: &[
        r" /\__/\ ",
        r"( o  o )",
        r" /_vv_\ ",
    ] },
    Art { top: 5, rows: &[r"{oo}", r" /\ "] },
];

pub const CHEST: [Art; 3] = [
    Art { top: 5, rows: &[
        r"  __________  ",
        r" /__________\ ",
        r"|====[##]====|",
        r"|            |",
        r"|____________|",
    ] },
    Art { top: 5, rows: &[
        r" ______ ",
        r"|_[##]_|",
        r"|______|",
    ] },
    Art { top: 6, rows: &[r"[==]"] },
];

pub const DOOR: [Art; 3] = [
    Art { top: 2, rows: &[
        r" ________ ",
        r"| ВЫХОД  |",
        r"|        |",
        r"|        |",
        r"|      o |",
        r"|        |",
        r"|        |",
        r"|        |",
    ] },
    Art { top: 4, rows: &[
        r" ____ ",
        r"|EXIT|",
        r"|   o|",
        r"|    |",
    ] },
    Art { top: 5, rows: &[r"EXIT"] },
];
