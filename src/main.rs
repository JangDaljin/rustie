enum Coin {
    Dime,
    Quater,
}

fn main() {
    
    println!("Value : {}" , test(Coin::Quater))

}


fn test(c : Coin) -> u32 {
    match c {
        Coin::Dime => {
            30
        }
        w => {
            match w {
                Coin::Quater => {wrong(25)}
                _ => 30
            }
        }
    }
}

fn wrong(v : u32) -> u32 {
    if v == 0 {
        return 100
    }
    0
}

