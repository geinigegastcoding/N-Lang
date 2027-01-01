use lexer::lex;

fn main() {
    match lex("laat x = 5\nals x > 3:\n\tzeg \"groot\"\n") {
        Ok(tokens) => {
            for token in tokens {
                println!("regel {}: {:?}", token.regels, token.token);
            }
        }
        Err(error) => eprintln!("Lexer error: {error:?}"),
    }
}
