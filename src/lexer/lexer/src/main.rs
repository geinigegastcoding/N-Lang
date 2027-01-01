use lexer::lex;
use std::io::{self, Write};
fn main() {
    println!("N-Lang Lexer");
    println!("Plak je code en typ :run om te lexen.\n");

    let mut source = String::new();

    loop {
        let mut line = String::new();

        io::stdout().flush().unwrap();
        let bytes = io::stdin().read_line(&mut line).unwrap();

        if bytes == 0 || line.trim() == ":run" {
            break;
        }

        source.push_str(&line);
    }
    match lex(&source) {
        Ok(tokens) => println!("{tokens:#?}"),
        Err(error) => eprintln!("Lexer error: {error:?}"),
    }
}

