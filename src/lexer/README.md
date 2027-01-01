# Lexer

**Status: bruikbaar voor de parser.** De crate in `lexer/` bevat de lexer in `src/lib.rs`, een klein invoerprogramma in `src/main.rs` en tests in `src/tests.rs`. Draai de tests met `cargo test` in `lexer/`.

Lees broncode en lever tokens met bronlocaties, regelovergangen en inspringing.

Begin met één getal, één sleutelwoord en één toewijzing. Leg vast hoe UTF-8, CRLF, lege regels en EOF behandeld worden.

Geen naamcontrole, VM-uitvoering of platform-I/O.

Zie de [architectuur](../../docs/ontwikkeling/architectuur.md), [taalspecificatie](../../docs/taal/syntaxis.md) en het [testplan](../../tests/README.md).
