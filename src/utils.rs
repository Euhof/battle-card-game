use std::io::{self, Write};

pub fn read_input(text: &str) -> String {
    print!("{}", text);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Error to read input!");

    input.trim().to_string()
}