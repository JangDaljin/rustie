fn main() {

    let mut s = String::from("Hello World");

    let a = &s[0..10];
    let b= &s[..];
    let c = &s;


    let lit = "Hello world";
    let a = &lit[0..6];
    let a = &lit[0..6];
    let a = &lit[..];
    let a = &lit;

}

fn first_word(s : &String) -> &str {

    let bytes = s.as_bytes();

    for (i , &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }

    &s[..]
}