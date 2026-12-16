use std::io;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Napravlenie {
    Север,
    Восток,
    Юг,
    Запад,
}

const MAP: [[usize; 9]; 7] = [
    [0, 1, 0, 1, 0, 0, 0, 0, 0],
    [0, 1, 0, 0, 0, 1, 0, 1, 0],
    [0, 1, 1, 1, 0, 1, 0, 1, 0],
    [0, 0, 0, 0, 0, 1, 0, 1, 0],
    [0, 1, 0, 1, 1, 1, 0, 1, 0],
    [0, 1, 0, 0, 0, 0, 0, 1, 0],
    [0, 1, 1, 1, 1, 0, 1, 1, 0],
];

const TEMPLATES: [&str; 13] = [
    include_str!("../templates/A.txt"),
    include_str!("../templates/B.txt"),
    include_str!("../templates/C.txt"),
    include_str!("../templates/D.txt"),
    include_str!("../templates/E.txt"),
    include_str!("../templates/F.txt"),
    include_str!("../templates/G.txt"),
    include_str!("../templates/H.txt"),
    include_str!("../templates/I.txt"),
    include_str!("../templates/J.txt"),
    include_str!("../templates/K.txt"),
    include_str!("../templates/L.txt"),
    include_str!("../templates/M.txt"),
];

const DOOR_TEMPLATES: [[&str; 13]; 4] = [
    [
        include_str!("../dver/AN.txt"),
        include_str!("../dver/BN.txt"),
        include_str!("../dver/CN.txt"),
        include_str!("../dver/DN.txt"),
        include_str!("../dver/EN.txt"),
        include_str!("../dver/FN.txt"),
        include_str!("../dver/GN.txt"),
        include_str!("../dver/HN.txt"),
        include_str!("../dver/IN.txt"),
        include_str!("../dver/JN.txt"),
        include_str!("../dver/KN.txt"),
        include_str!("../dver/LN.txt"),
        include_str!("../dver/MN.txt"),
    ],
    [
        include_str!("../dver/AE.txt"),
        include_str!("../dver/BE.txt"),
        include_str!("../dver/CE.txt"),
        include_str!("../dver/DE.txt"),
        include_str!("../dver/EE.txt"),
        include_str!("../dver/FE.txt"),
        include_str!("../dver/GE.txt"),
        include_str!("../dver/HE.txt"),
        include_str!("../dver/IE.txt"),
        include_str!("../dver/JE.txt"),
        include_str!("../dver/KE.txt"),
        include_str!("../dver/LE.txt"),
        include_str!("../dver/ME.txt"),
    ],
    [
        include_str!("../dver/AS.txt"),
        include_str!("../dver/BS.txt"),
        include_str!("../dver/CS.txt"),
        include_str!("../dver/DS.txt"),
        include_str!("../dver/ES.txt"),
        include_str!("../dver/FS.txt"),
        include_str!("../dver/GS.txt"),
        include_str!("../dver/HS.txt"),
        include_str!("../dver/IS.txt"),
        include_str!("../dver/JS.txt"),
        include_str!("../dver/KS.txt"),
        include_str!("../dver/LS.txt"),
        include_str!("../dver/MS.txt"),
    ],
    [
        include_str!("../dver/AW.txt"),
        include_str!("../dver/BW.txt"),
        include_str!("../dver/CW.txt"),
        include_str!("../dver/DW.txt"),
        include_str!("../dver/EW.txt"),
        include_str!("../dver/FW.txt"),
        include_str!("../dver/GW.txt"),
        include_str!("../dver/HW.txt"),
        include_str!("../dver/IW.txt"),
        include_str!("../dver/JW.txt"),
        include_str!("../dver/KW.txt"),
        include_str!("../dver/LW.txt"),
        include_str!("../dver/MW.txt"),
    ],
];

const WIN_SCREEN: &str = "\
╔════════════════════════╗
║                        ║
║      *   ПОБЕДА!   *     ║
║                        ║
║     \\o/   \\o/   \\o/     ║
║      |     |     |      ║
║     / \\   / \\   / \\     ║
║                        ║
║   Вы вышли наружу и    ║
║   победили в лабиринте! ║
║                        ║
╚════════════════════════╝";

const CHEST_CLOSED: [&str; 9] = [
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````______````````\n",
        "`````````/______\\```````\n",
        "`````````|  []  |```````\n",
        "`````````|______|```````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````______``````````````\n",
        "```/______\\`````````````\n",
        "```|  []  |`````````````\n",
        "```|______|`````````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````````______````\n",
        "`````````````/______\\```\n",
        "`````````````|  []  |```\n",
        "`````````````|______|```\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "```````````____`````````\n",
        "``````````/____\\````````\n",
        "``````````|____|````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````____``````````````\n",
        "`````/____\\`````````````\n",
        "`````|____|`````````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````````____``````\n",
        "`````````````/____\\`````\n",
        "`````````````|____|`````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "```````````.__.`````````\n",
        "```````````|__|`````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````.__.````````````\n",
        "````````|__|````````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````````.__.``````\n",
        "``````````````|__|``````\n",
        "````````````````````````",
    ),
];

const CHEST_OPEN_KEY: [&str; 9] = [
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````/____\\````````\n",
        "`````````/  o   \\```````\n",
        "`````````| [__] |```````\n",
        "`````````|______|```````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````/____\\``````````````\n",
        "```/  o   \\`````````````\n",
        "```| [__] |`````````````\n",
        "```|______|`````````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````````/____\\````\n",
        "`````````````/  o   \\```\n",
        "`````````````| [__] |```\n",
        "`````````````|______|```\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "```````````/__\\`````````\n",
        "``````````/ o  \\````````\n",
        "``````````|____|````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````/__\\``````````````\n",
        "`````/ o  \\`````````````\n",
        "`````|____|`````````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````````/__\\``````\n",
        "`````````````/ o  \\`````\n",
        "`````````````|____|`````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "```````````/o\\``````````\n",
        "```````````|_|``````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````/o\\`````````````\n",
        "````````|_|`````````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````````/o\\```````\n",
        "``````````````|_|```````\n",
        "````````````````````````",
    ),
];

const CHEST_OPEN_EMPTY: [&str; 9] = [
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````/____\\````````\n",
        "`````````/      \\```````\n",
        "`````````|      |```````\n",
        "`````````|______|```````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````/____\\``````````````\n",
        "```/      \\`````````````\n",
        "```|      |`````````````\n",
        "```|______|`````````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````````/____\\````\n",
        "`````````````/      \\```\n",
        "`````````````|      |```\n",
        "`````````````|______|```\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "```````````/__\\`````````\n",
        "``````````/    \\````````\n",
        "``````````|____|````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````/__\\``````````````\n",
        "`````/    \\`````````````\n",
        "`````|____|`````````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````````/__\\``````\n",
        "`````````````/    \\`````\n",
        "`````````````|____|`````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "```````````.__.`````````\n",
        "```````````|__|`````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````.__.````````````\n",
        "````````|__|````````````\n",
        "````````````````````````",
    ),
    concat!(
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "````````````````````````\n",
        "``````````````.__.``````\n",
        "``````````````|__|``````\n",
        "````````````````````````",
    ),
];

const BLOCKS: [(isize, isize); 13] = [
    (-2, 3),
    (2, 3),
    (-1, 3),
    (1, 3),
    (0, 3),
    (-1, 2),
    (1, 2),
    (0, 2),
    (-1, 1),
    (1, 1),
    (0, 1),
    (-1, 0),
    (1, 0),
];

const DOOR_Y: isize = 0;
const DOOR_X: isize = 2;
const DOOR_FACING: Napravlenie = Napravlenie::Юг;

const CHEST_Y: isize = 0;
const CHEST_X: isize = 8;

struct Person {
    y: usize,
    x: usize,
    dir: Napravlenie,
    key: bool,
    chest_opened: bool,
    won: bool,
}

fn ask_chest_riddle() -> bool {
    println!("На сундуке высечена загадка:");
    println!("\"У меня есть зубья, но я не кусаюсь, открываю двери, но не сдаюсь. Кто я?\"");
    print!("Ваш ответ: ");

    let mut answer = String::new();
    if io::stdin().read_line(&mut answer).is_err() {
        return false;
    }

    let normalized = answer.trim().to_lowercase();
    matches!(normalized.as_str(), "ключ" | "ключи" | "ключик")
}

impl Person {
    fn new() -> Self {
        Self {
            y: 6,
            x: 5,
            dir: Napravlenie::Север,
            key: false,
            chest_opened: false,
            won: false,
        }
    }

    fn vpered(&mut self) {
        match self.dir {
            Napravlenie::Север => self.move_to(0, -1),
            Napravlenie::Юг => self.move_to(0, 1),
            Napravlenie::Восток => self.move_to(1, 0),
            Napravlenie::Запад => self.move_to(-1, 0),
        }
    }

    fn vlevo(&mut self) {
        match self.dir {
            Napravlenie::Север => self.move_to(-1, 0),
            Napravlenie::Юг => self.move_to(1, 0),
            Napravlenie::Восток => self.move_to(0, -1),
            Napravlenie::Запад => self.move_to(0, 1),
        }
    }

    fn nazad(&mut self) {
        match self.dir {
            Napravlenie::Север => self.move_to(0, 1),
            Napravlenie::Юг => self.move_to(0, -1),
            Napravlenie::Восток => self.move_to(-1, 0),
            Napravlenie::Запад => self.move_to(1, 0),
        }
    }

    fn vpravo(&mut self) {
        match self.dir {
            Napravlenie::Север => self.move_to(1, 0),
            Napravlenie::Юг => self.move_to(-1, 0),
            Napravlenie::Восток => self.move_to(0, 1),
            Napravlenie::Запад => self.move_to(0, -1),
        }
    }

    fn move_to(&mut self, dx: isize, dy: isize) {
        let x = self.x as isize + dx;
        let y = self.y as isize + dy;

        if x < 0 || x >= 9 || y < 0 || y >= 7 {
            println!("Нельзя выйти за границы карты");
            self.info();
            return;
        }

        if MAP[y as usize][x as usize] == 1 {
            println!("Здесь стена");
            self.info();
            return;
        }

        if Self::is_door(x, y) && !self.key {
            println!("Вы нашли выход, но он закрыт. Сначала нужно найти ключ.");
            self.info();
            return;
        }

        self.x = x as usize;
        self.y = y as usize;

        if Self::is_chest(self.x as isize, self.y as isize) {
            if !self.chest_opened {
                if ask_chest_riddle() {
                    self.chest_opened = true;
                    self.key = true;
                    println!("Верно! Замок щёлкнул, сундук открылся, и вы получили ключ!");
                } else {
                    println!("Неверно! Замок сундука не поддался.");
                }
            } else if !self.key {
                self.key = true;
                println!("Вы подобрали ключ из сундука!");
            }
        }

        if self.y as isize == DOOR_Y && self.x as isize == DOOR_X {
            self.won = true;
            println!("Вы нашли выход! У вас есть ключ. Выход открыт!");
            self.info();
            return;
        }

        self.info();
    }

    fn povorot_levo(&mut self) {
        self.dir = match self.dir {
            Napravlenie::Север => Napravlenie::Запад,
            Napravlenie::Запад => Napravlenie::Юг,
            Napravlenie::Юг => Napravlenie::Восток,
            Napravlenie::Восток => Napravlenie::Север,
        };

        self.info();
    }

    fn povorot_pravo(&mut self) {
        self.dir = match self.dir {
            Napravlenie::Север => Napravlenie::Восток,
            Napravlenie::Восток => Napravlenie::Юг,
            Napravlenie::Юг => Napravlenie::Запад,
            Napravlenie::Запад => Napravlenie::Север,
        };

        self.info();
    }

    fn is_wall(x: isize, y: isize) -> bool {
        if x < 0 || x >= 9 || y < 0 || y >= 7 {
            return true;
        }

        MAP[y as usize][x as usize] == 1
    }

    fn world_at(&self, side: isize, forward: isize) -> (isize, isize) {
        let (fx, fy, rx, ry) = match self.dir {
            Napravlenie::Север => (0, -1, 1, 0),
            Napravlenie::Юг => (0, 1, -1, 0),
            Napravlenie::Восток => (1, 0, 0, 1),
            Napravlenie::Запад => (-1, 0, 0, -1),
        };

        (
            self.x as isize + fx * forward + rx * side,
            self.y as isize + fy * forward + ry * side,
        )
    }

    fn is_door(x: isize, y: isize) -> bool {
        x == DOOR_X && y == DOOR_Y
    }

    fn is_chest(x: isize, y: isize) -> bool {
        x == CHEST_X && y == CHEST_Y
    }

    fn chest_variant_index(side: isize, forward: isize) -> usize {
        let dist_offset = if forward >= 3 {
            6
        } else if forward == 2 {
            3
        } else {
            0
        };

        let side_offset = if side < 0 {
            1
        } else if side > 0 {
            2
        } else {
            0
        };

        dist_offset + side_offset
    }

    fn can_see_chest(&self, side: isize, forward: isize, x: isize, y: isize) -> bool {
        if !Self::is_chest(x, y) || forward < 1 {
            return false;
        }

        if self.x as isize == CHEST_X && self.y as isize == CHEST_Y {
            return false;
        }

        let dx = CHEST_X - self.x as isize;
        let dy = CHEST_Y - self.y as isize;

        let (fx, fy) = match self.dir {
            Napravlenie::Север => (0, -1),
            Napravlenie::Юг => (0, 1),
            Napravlenie::Восток => (1, 0),
            Napravlenie::Запад => (-1, 0),
        };

        if dx * fx + dy * fy <= 0 {
            return false;
        }

        side.abs() <= 1
    }

    fn direction_index(&self, door_dir: Napravlenie) -> usize {
        let player = match self.dir {
            Napravlenie::Север => 0,
            Napravlenie::Восток => 1,
            Napravlenie::Юг => 2,
            Napravlenie::Запад => 3,
        };
        let door = match door_dir {
            Napravlenie::Север => 0,
            Napravlenie::Восток => 1,
            Napravlenie::Юг => 2,
            Napravlenie::Запад => 3,
        };
        (door + 6 - player) % 4
    }

    fn draw_template(result: &mut [Vec<char>], template_text: &str) {
        for (y, line) in template_text.lines().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                if ch == '`' {
                    continue;
                }
                if y < result.len() && x < result[y].len() {
                    result[y][x] = ch;
                }
            }
        }
    }

    fn pole_zreniya(&self) {
        if self.won {
            println!("{}", WIN_SCREEN);
            return;
        }

        let mut result: Vec<Vec<char>> = Vec::new();

        result.push("╔════════════════════════╗".chars().collect());

        for _ in 0..12 {
            let mut line: Vec<char> = "║".chars().collect();
            line.extend(std::iter::repeat('`').take(24));
            line.push('║');
            result.push(line);
        }

        result.push("╚════════════════════════╝".chars().collect());

        for (i, &(side, forward)) in BLOCKS.iter().enumerate() {
            let (x, y) = self.world_at(side, forward);

            if Self::is_door(x, y) {
                let idx = self.direction_index(DOOR_FACING);
                Self::draw_template(&mut result, DOOR_TEMPLATES[idx][i]);
            } else if Self::is_wall(x, y) {
                Self::draw_template(&mut result, TEMPLATES[i]);
            }

            if self.can_see_chest(side, forward, x, y) {
                let idx = Self::chest_variant_index(side, forward);
                if !self.chest_opened {
                    Self::draw_template(&mut result, CHEST_CLOSED[idx]);
                } else if !self.key {
                    Self::draw_template(&mut result, CHEST_OPEN_KEY[idx]);
                } else {
                    Self::draw_template(&mut result, CHEST_OPEN_EMPTY[idx]);
                }
            }
        }

        for line in result {
            println!("{}", line.iter().collect::<String>());
        }
    }

    fn info(&self) {
        let direction = match self.dir {
            Napravlenie::Север => "Север",
            Napravlenie::Юг => "Юг",
            Napravlenie::Восток => "Восток",
            Napravlenie::Запад => "Запад",
        };

        println!("Координаты: ({}, {})", self.x + 1, self.y + 1);
        println!("Направление: {}", direction);
        println!();

        self.pole_zreniya();

        println!();
    }
}

fn main() {
    let mut person = Person::new();

    person.info();

    loop {
        if person.won {
            println!("Поздравляем с победой! Игра завершена.");
            break;
        }

        let mut text = String::new();

        io::stdin().read_line(&mut text).unwrap();

        match text.trim() {
            "w" => person.vpered(),
            "a" => person.vlevo(),
            "s" => person.nazad(),
            "d" => person.vpravo(),
            "q" => person.povorot_levo(),
            "e" => person.povorot_pravo(),

            "выйти" => {
                println!("Игра завершена.");
                break;
            }

            _ => {
                println!("Неверная команда.");
            }
        }
    }
}