fn main() {
    let mut x = 0;
    let mut y = 0;
    let mut dir = "север";
    println!("Введите w,a,s,d для продолжения, либо 'выйти'");
    loop{
    let mut text: String = String::new();
    std::io::stdin().read_line(&mut text).expect("Ошибка ввода");
       if text.trim() == "выйти" { 
            println!("выход");
            break;
       }
    println!("<<{}>>", text.trim() );

        match text.trim() {
        "w" => {
            println!("вперед"); 
                match dir{
                    "север" => y += 1,
                    "юг" => y -= 1,
                    "восток" => x += 1,
                    "запад" => x -= 1,
                    _ => {}
                }
            
        }
        "a" => {
            println!("влево"); 
                match dir{
                    "север" => "запад",
                    "запад" => "юг",
                    "юг" => "восток",
                    "восток" => "север",
                    _ => dir,
                };
            
        }
        "s" => {
            println!("назад");
                match dir{
                    "север" => y -= 1,
                    "юг" => y += 1,
                    "восток" => x -= 1,
                    "запад" => x += 1,
                    _ => {}
                }
            
        }
        "d" => {
            println!("вправо");
                match dir{
                    "север" => "восток",
                    "восток" => "юг",
                    "юг" => "запад",
                    "запад" => "север",
                    _ => dir
                };
            
        }
        _ => {
            println!("неверный ввод, введите w, a, s, d");
        }
    }
    println!("{x},{y},{dir}")
    }
}

