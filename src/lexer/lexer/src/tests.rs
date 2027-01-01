use super::*;
use super::Tokens::*;

fn soorten(source: &str) -> Vec<Tokens> {
    lex(source).unwrap().into_iter().map(|t| t.token).collect()
}

fn naam(s: &str) -> Tokens {
    Naam(s.to_string())
}

fn tekst(s: &str) -> Tokens {
    AanhalingsTekenTekst(s.to_string())
}

#[test]
fn sleutelwoorden_zijn_geen_namen() {
    assert_eq!(
        soorten("laat functie zeg als anders voor tot einde of en waar onwaar alsof"),
        vec![Laat, Functie, Zeg, Als, Anders, Voor, Tot, Einde, Of, En, Waar, Onwaar, naam("alsof")]
    );
}

#[test]
fn dubbele_operatoren_zijn_een_token() {
    assert_eq!(soorten("== != <= >="), vec![IsGelijk, NietGelijk, KleinerGelijk, GroterGelijk]);
    // Zonder spaties mag het teken erna niet verdwijnen.
    assert_eq!(soorten("x<3"), vec![naam("x"), Kleiner, Getal(3)]);
    assert_eq!(soorten("x=3"), vec![naam("x"), Gelijk, Getal(3)]);
}

#[test]
fn aanroep_met_komma() {
    assert_eq!(
        soorten("f(a, 2)"),
        vec![naam("f"), HaakjeOpen, naam("a"), Komma, Getal(2), HaakjeDicht]
    );
}

#[test]
fn tekst_blijft_heel_en_commentaar_verdwijnt() {
    assert_eq!(soorten("zeg \"a, # b!\" # hoi\n"), vec![Zeg, tekst("a, # b!"), NieuweRegel]);
}

#[test]
fn tabs_openen_en_sluiten_blokken() {
    assert_eq!(
        soorten("als x:\n\tals y:\n\t\tzeg x\nzeg y"),
        vec![
            Als, naam("x"), DubbelePunt, NieuweRegel,
            Inspring, Als, naam("y"), DubbelePunt, NieuweRegel,
            Inspring, Zeg, naam("x"), NieuweRegel,
            Uitspring, Uitspring, Zeg, naam("y"),
        ]
    );
}

#[test]
fn lege_regel_sluit_blok_niet_en_bestandseinde_wel() {
    assert_eq!(
        soorten("als x:\n\tzeg a\n\n# hoi\n\tzeg b"),
        vec![
            Als, naam("x"), DubbelePunt, NieuweRegel,
            Inspring, Zeg, naam("a"), NieuweRegel, NieuweRegel, NieuweRegel,
            Zeg, naam("b"), Uitspring,
        ]
    );
    // Dit liet de lexer eerder eindeloos doorlopen.
    assert_eq!(soorten("zeg x\n\t"), vec![Zeg, naam("x"), NieuweRegel]);
}

#[test]
fn fouten_noemen_de_juiste_regel() {
    assert_eq!(lex("zeg x\n$"), Err(LexerError::UnexpectedCharacter('$', 2)));
    assert_eq!(lex("zeg x\n\"hallo\n"), Err(LexerError::TekstNietAfgesloten(2)));
    assert_eq!(lex("\n5abc"), Err(LexerError::OngeldigGetal("5abc".to_string(), 2)));
    assert!(matches!(lex("99999999999999999999"), Err(LexerError::OngeldigGetal(_, 1))));
    assert_eq!(lex("als x:\n\t\tzeg x"), Err(LexerError::VerkeerdeInspringing(2)));
    assert_eq!(lex("als x:\n    zeg x"), Err(LexerError::VerkeerdeInspringing(2)));
}

#[test]
fn windows_regeleinden_werken() {
    assert_eq!(soorten("zeg x\r\nzeg y"), soorten("zeg x\nzeg y"));
}
