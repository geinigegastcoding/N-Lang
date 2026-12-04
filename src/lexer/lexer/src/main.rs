#[derive(Debug)]
enum Tokens {
    Laat,
    Gelijk,
    Kleiner,
    Groter,
    Percentage,
    Dakje,
    Naam(String),
    Getal(i64),
    Zeg,
    Functie,
    Als,
    Voor,
    Tot,
    Einde,
    Plus,
    Min,
    Keer,
    HaakjeOpen,
    HaakjeDicht,
    DubbelePunt,
    Of,
    NieuweRegel,
    Inspring,
    Uitspring,
    Niet,
    Comment,
    Slash,
    VierkantHaakjeOpen,
    VierkantHaakjeDicht,
    AanhalingsTeken,

}
#[derive(Debug)]
struct Token {
    token: Tokens,
    regels: usize,
}
#[derive(Debug)]
enum LexerError{
    UnexpectedCharacter(char),

}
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
    let source = source.replace("\r\n", "\n");
    match lex(&source) {
        Ok(tokens) => println!("{tokens:#?}"),
        Err(error) => eprintln!("Lexer error: {error:?}"),
    }
}


fn is_operator(chars: char) -> bool{
    matches!(chars, '=' | '!'| '$' | '%' | '^' | '&' | '*' | '(' | ')' | '-' | '+' | '[' | ']' | '{' | '}' | '|' | ';' | ':' | '"' | '\'' | ',' | '<' | '.' | '>'| '?' | '/'  | '\n' | '\t')}
fn lex(source: &str) -> Result<Vec<Token>, LexerError> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut chars = source.chars().peekable();
    let mut regel = 1;

    loop {
        if chars.peek() == None {
            return Ok(tokens)
        }
        if let Some(&c) = chars.peek() {
            if c == ' ' {
                chars.next();
                continue
            }
            if c == '\n' {
                chars.next();
                regel +=1;
                continue

            }
            if c.is_alphabetic() {
                let mut naam = String::new();
                let token_regel = regel;
                let mut letter = c;

                loop {
                    if chars.peek() == None {
                        break
                    }
                    if let Some(&x) = chars.peek() {
                        if x.is_alphabetic() || x.is_digit(10) || x == '_' {
                            letter = x;
                            naam.push(letter);
                            chars.next();
                        } else {
                            break
                        }
                    }
                }

                let str_token = match naam.as_str() {
                    "als" => Tokens::Als,
                    "voor" => Tokens::Voor,
                    "laat" => Tokens::Laat,
                    "functie" => Tokens::Functie,
                    "tot" => Tokens::Tot,
                    "einde" => Tokens::Einde,
                    "of" => Tokens::Of,
                    "zeg" => Tokens::Zeg,
                    _ => Tokens::Naam(naam),
                };
                tokens.push(Token {
                    token: str_token,
                    regels: regel,

                });

                continue
            }
            if c.is_digit(10) {
                let mut getal_string = String::new();
                let mut is_getal = true;
                loop {
                    if chars.peek() == None {
                        if is_getal == true {
                            let getal = getal_string.parse::<i64>().unwrap();
                            tokens.push(Token {
                                token: Tokens::Getal(getal),
                                regels: regel,
                            })
                        }
                        else {
                            tokens.push(Token {
                                token: Tokens::Naam(getal_string),
                                regels: regel,
                            })
                        }
                        return Ok(tokens);
                    }
                    if let Some(&z) = chars.peek() {
                        if z.is_digit(10) {
                            getal_string.push(z);
                            chars.next();
                        } else if z.is_alphabetic() {
                            is_getal = false;
                            getal_string.push(z);
                            chars.next();
                        } else {
                            break
                        }
                    }
                }

                if is_getal == true {
                    let getal = getal_string.parse::<i64>().unwrap();
                    tokens.push(Token {
                        token: Tokens::Getal(getal),
                        regels: regel,
                    })
                }
                else {
                    tokens.push(Token {
                        token: Tokens::Naam(getal_string),
                        regels: regel,
                    })
                }
                continue
            }


            if is_operator(c) {
                if c == '\n' {
                    regel += 1
                }
                }
                let op_token = match c {
                    '=' => Tokens::Gelijk,
                    '!' => Tokens::Niet,
                    '#' => Tokens::Comment,
                    '%' => Tokens::Percentage,
                    '^' => Tokens::Dakje,
                    '*' => Tokens::Keer,
                    '(' => Tokens::HaakjeOpen,
                    ')' => Tokens::HaakjeDicht,
                    '-' => Tokens::Min,
                    '_' => return Err(LexerError::UnexpectedCharacter(c)),
                    '+' => Tokens::Plus,
                    ':' => Tokens::DubbelePunt,
                    '/' => Tokens::Slash,
                    '[' => Tokens::VierkantHaakjeOpen,
                    ']' => Tokens::VierkantHaakjeDicht,
                    '<' => Tokens::Kleiner,
                    '>' => Tokens::Groter,
                    '\t' => Tokens::Inspring,
                    '"' => Tokens::AanhalingsTeken,
                    _ => return Err(LexerError::UnexpectedCharacter(c)),


                };
                tokens.push(Token {
                    token: op_token,
                    regels: regel,
                })
            }

            chars.next();
            }

        }

