#[derive(Debug, PartialEq)]
pub enum Tokens {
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
    Slash,
    VierkantHaakjeOpen,
    VierkantHaakjeDicht,
    AanhalingsTekenTekst(String),
    IsGelijk,
    NietGelijk,
    KleinerGelijk,
    GroterGelijk,
    Komma,
    En,
    Anders,
    Waar,
    Onwaar


}
#[derive(Debug, PartialEq)]
pub struct Token {
    pub token: Tokens,
    pub regels: usize,
}
#[derive(Debug, PartialEq)]
pub enum LexerError{
    UnexpectedCharacter(char, usize),
    OngeldigGetal(String, usize),
    TekstNietAfgesloten(usize),
    VerkeerdeInspringing(usize),

}

fn is_operator(chars: char) -> bool{
    matches!(chars, '=' | '#' | '!'| '$' | '%' | '^' | '&' | '*' | '(' | ')' | '-' | '+' | '[' | ']' | '{' | '}' | '|' | ';' | ':' | '"' | '\'' | ',' | '<' | '.' | '>'| '?' | '/'  | '\n' | '\t')}
pub fn lex(source: &str) -> Result<Vec<Token>, LexerError> {
    let source = source.replace("\r\n", "\n");
    let mut tokens: Vec<Token> = Vec::new();
    let mut chars = source.chars().peekable();
    let mut regel = 1;
    let mut diepte = 0;
    let mut begin_regel = true;

    loop {
        if chars.peek() == None {
            while diepte > 0 {
                diepte -= 1;
                tokens.push(Token {token: Tokens::Uitspring, regels: regel})
            }
            return Ok(tokens)
        }
        if let Some(&c) = chars.peek() {
            if begin_regel == true {
                let mut regel_tab_counter = 0;
                loop {
                    if chars.peek() == None {
                        break
                    }
                    if let Some(&x) = chars.peek(){
                        if x == '\t' {
                            regel_tab_counter += 1;
                            chars.next();
                        } else {
                            break
                        }

                    }

                }
                begin_regel = false;
                let mut spaties = false;
                while chars.next_if(|x| *x == ' ' || *x == '\t').is_some() {
                    spaties = true;
                }
                // Lege regels en commentaarregels veranderen de diepte niet.
                if matches!(chars.peek(), None | Some('\n') | Some('#')) {
                    continue
                }
                if spaties || regel_tab_counter > diepte + 1 {
                    return Err(LexerError::VerkeerdeInspringing(regel))
                }
                while regel_tab_counter > diepte{
                    diepte += 1;
                    tokens.push(Token {token: Tokens::Inspring, regels: regel})
                }
                while regel_tab_counter < diepte{
                    diepte -=1;
                    tokens.push(Token {token: Tokens::Uitspring, regels: regel})
                }
                continue
            }
            if c == ' ' || c == '\t' {
                chars.next();
                begin_regel = false;
                continue
            }
            if c == '\n' {
                chars.next();
                tokens.push(Token{
                    token: Tokens::NieuweRegel,
                    regels: regel,
                }
                );
                regel +=1;
                begin_regel = true;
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
                            begin_regel = false;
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
                    "en" => Tokens::En,
                    "anders" => Tokens::Anders,
                    "waar" => Tokens::Waar,
                    "onwaar" => Tokens::Onwaar,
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
                loop {
                    if chars.peek() == None {
                        break
                    }
                    if let Some(&z) = chars.peek() {
                        if z.is_alphabetic() || z.is_digit(10) || z == '_' {
                            getal_string.push(z);
                            chars.next();
                            begin_regel = false;
                        } else {
                            break
                        }
                    }
                }

                match getal_string.parse::<i64>() {
                    Ok(getal) => tokens.push(Token {
                        token: Tokens::Getal(getal),
                        regels: regel,
                    }),
                    Err(_) => return Err(LexerError::OngeldigGetal(getal_string, regel)),
                }
                continue
            }


            if is_operator(c) {
                if c == '"' {
                    let mut naam = String::new();
                    chars.next();
                    begin_regel = false;
                    loop {
                        if chars.peek() == None {
                            return Err(LexerError::TekstNietAfgesloten(regel))
                        }

                        if let Some(&x) = chars.peek() {
                            if x == '"'{
                                break
                            }
                            if x == '\n' {
                                return Err(LexerError::TekstNietAfgesloten(regel))
                            }
                            naam.push(x);
                            chars.next();
                            begin_regel = false;
                        }
                    }
                    tokens.push(Token { token: Tokens::AanhalingsTekenTekst(naam), regels: regel });
                    chars.next();
                    begin_regel = false;
                    continue

                }
                if c == '#' {
                    loop {
                        if chars.peek() == None {
                            break
                        }
                        if let Some(&x) = chars.peek() {
                            if x == '\n' {
                                break
                            }
                            chars.next();
                            begin_regel = false;
                        }
                    }
                    continue
                }
            }
            chars.next();
            begin_regel = false;
            let op_token = match c {
                '=' if chars.next_if_eq(&'=').is_some() => Tokens::IsGelijk,
                '=' => Tokens::Gelijk,
                '!' if chars.next_if_eq(&'=').is_some() => Tokens::NietGelijk,
                '!' => Tokens::Niet,
                '%' => Tokens::Percentage,
                '^' => Tokens::Dakje,
                '*' => Tokens::Keer,
                '(' => Tokens::HaakjeOpen,
                ')' => Tokens::HaakjeDicht,
                '-' => Tokens::Min,
                '_' => return Err(LexerError::UnexpectedCharacter(c, regel)),
                '+' => Tokens::Plus,
                ':' => Tokens::DubbelePunt,
                ',' => Tokens::Komma,
                '/' => Tokens::Slash,
                '[' => Tokens::VierkantHaakjeOpen,
                ']' => Tokens::VierkantHaakjeDicht,
                '<' if chars.next_if_eq(&'=').is_some() => Tokens::KleinerGelijk,
                '<' => Tokens::Kleiner,
                '>' if chars.next_if_eq(&'=').is_some() => Tokens::GroterGelijk,
                '>' => Tokens::Groter,
                _ => return Err(LexerError::UnexpectedCharacter(c, regel)),


            };
            tokens.push(Token {
                token: op_token,
                regels: regel,
            })
        }
    }

}

#[cfg(test)]
mod tests;
