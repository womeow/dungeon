fn main() {
    println!("Введите w,a,s,d для продолжения, либо 'выйти'");
    loop{
    let mut text: String = String::new();
    std::io::stdin().read_line(&mut text).expect("Ошибка ввода");
       if text.trim() == "выйти" { 
            println!("выход");
            break;
       }
    println!("<<{}>>", text.trim() );
    }
}
