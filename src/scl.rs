//! Parser/analizador léxico y sintáctico acotado para `scl_subset_v1`.
//!
//! Subconjunto implementado localmente (no es validación semántica Siemens ni
//! compilación TIA). Los rangos son desplazamientos byte sobre la fuente UTF-8
//! exacta. Toda entrada es dato no confiable: los comentarios y literales se
//! conservan como datos y nunca alteran la política ni se interpretan como
//! instrucciones.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::limits::{MAX_DEPTH, MAX_LINES, MAX_LINE_BYTES, MAX_WALL_CLOCK_MS};
use crate::model::{Declaration, Diagnostic, Reference, Severity, SourceRange};

/// Código de límite detectado dentro del análisis (causa de `LIMIT_EXCEEDED`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitCode {
    TooManyLines,
    LineTooLong,
    NestingLimit,
    TimeLimit,
}

impl LimitCode {
    pub fn as_str(&self) -> &'static str {
        match self {
            LimitCode::TooManyLines => "TOO_MANY_LINES",
            LimitCode::LineTooLong => "LINE_TOO_LONG",
            LimitCode::NestingLimit => "NESTING_LIMIT",
            LimitCode::TimeLimit => "TIME_LIMIT",
        }
    }
}

/// Resultado de un escaneo completo o interrumpido por límite.
#[derive(Debug, Clone)]
pub struct ScanResult {
    pub diagnostics: Vec<Diagnostic>,
    pub declarations: Vec<Declaration>,
    pub references: Vec<Reference>,
    pub unsupported_count: usize,
    pub statements_seen: usize,
    /// `syntax_valid=false` solo si el parser encontró error léxico/sintáctico.
    pub syntax_valid: bool,
    /// `false` si hay constructo no soportado, duplicado o interrupción.
    pub complete: bool,
    /// `false` si el escaneo se detuvo por tiempo/límite (conteos son mínimos).
    pub scan_complete: bool,
    /// Límite que interrumpió el análisis, si lo hubo.
    pub limit: Option<LimitCode>,
}

impl ScanResult {
    fn empty() -> Self {
        Self {
            diagnostics: Vec::new(),
            declarations: Vec::new(),
            references: Vec::new(),
            unsupported_count: 0,
            statements_seen: 0,
            syntax_valid: true,
            complete: true,
            scan_complete: true,
            limit: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    Ident(String),
    /// Palabra clave reconocida por el léxico (puede estar fuera del subset).
    Keyword(&'static str),
    Number,
    StringLit,
    Assign,    // :=
    Semicolon, // ;
    Colon,     // :
    Comma,     // ,
    Dot,       // .
    LParen,    // (
    RParen,    // )
    LBracket,  // [
    RBracket,  // ]
    Plus,
    Minus,
    Star,
    Slash,
    Eq, // =
    Ne, // <>
    Lt, // <
    Gt, // >
    Le, // <=
    Ge, // >=
    Eof,
}

#[derive(Debug, Clone)]
struct Token {
    kind: Kind,
    start: usize,
    end: usize,
}

const KEYWORDS: &[&str] = &[
    "FUNCTION_BLOCK",
    "END_FUNCTION_BLOCK",
    "FUNCTION",
    "END_FUNCTION",
    "VAR",
    "VAR_INPUT",
    "VAR_OUTPUT",
    "VAR_IN_OUT",
    "VAR_TEMP",
    "END_VAR",
    "IF",
    "THEN",
    "ELSIF",
    "ELSE",
    "END_IF",
    "RETURN",
    "TRUE",
    "FALSE",
    "AND",
    "OR",
    "NOT",
    "XOR",
    "MOD",
    // Reconocidas pero fuera del subset implementado.
    "WHILE",
    "END_WHILE",
    "REPEAT",
    "UNTIL",
    "END_REPEAT",
    "FOR",
    "TO",
    "BY",
    "DO",
    "END_FOR",
    "CASE",
    "OF",
    "END_CASE",
    "GOTO",
    "EXIT",
    "CONTINUE",
    "TYPE",
    "END_TYPE",
    "STRUCT",
    "END_STRUCT",
    "PROGRAM",
    "END_PROGRAM",
    "DATA_BLOCK",
    "END_DATA_BLOCK",
];

fn keyword(s: &str) -> Option<&'static str> {
    KEYWORDS.iter().copied().find(|k| *k == s)
}

struct Budget {
    deadline: Instant,
    exceeded: bool,
}

impl Budget {
    fn new() -> Self {
        Self {
            deadline: Instant::now() + Duration::from_millis(MAX_WALL_CLOCK_MS as u64),
            exceeded: false,
        }
    }
    fn check(&mut self) -> bool {
        if self.exceeded {
            return true;
        }
        if Instant::now() >= self.deadline {
            self.exceeded = true;
        }
        self.exceeded
    }
}

struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
    comment_depth: usize,
    budget: Budget,
    stalled: Option<LimitCode>,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            tokens: Vec::new(),
            diagnostics: Vec::new(),
            comment_depth: 0,
            budget: Budget::new(),
            stalled: None,
        }
    }

    fn push(&mut self, kind: Kind, start: usize, end: usize) {
        self.tokens.push(Token { kind, start, end });
    }

    fn is_ident_start(b: u8) -> bool {
        b.is_ascii_alphabetic() || b == b'_'
    }
    fn is_ident_cont(b: u8) -> bool {
        b.is_ascii_alphanumeric() || b == b'_'
    }

    fn char_width_at(&self, pos: usize) -> usize {
        self.src[pos..]
            .chars()
            .next()
            .map(char::len_utf8)
            .unwrap_or(1)
    }

    fn lex(mut self) -> (Vec<Token>, Vec<Diagnostic>, Option<LimitCode>) {
        let mut guard = 0usize;
        while self.pos < self.bytes.len() {
            guard += 1;
            if guard.is_multiple_of(64) && self.budget.check() {
                self.stalled = Some(LimitCode::TimeLimit);
                break;
            }
            let b = self.bytes[self.pos];

            if b.is_ascii_whitespace() {
                self.pos += 1;
                continue;
            }

            // Comentario de línea: // ... (contenido es dato, no instrucción).
            if b == b'/' && self.peek(1) == Some(b'/') {
                self.pos += 2;
                while self.pos < self.bytes.len() && self.bytes[self.pos] != b'\n' {
                    self.char_width_at(self.pos);
                    self.pos += self.char_width_at(self.pos);
                }
                continue;
            }

            // Comentario de bloque anidado: (* ... *).
            if b == b'(' && self.peek(1) == Some(b'*') {
                let start = self.pos;
                self.pos += 2;
                self.comment_depth += 1;
                if self.comment_depth > MAX_DEPTH {
                    self.diagnostics.push(
                        Diagnostic::new(
                            "NESTING_LIMIT",
                            Severity::Error,
                            "Profundidad de comentario anidado fuera del límite",
                        )
                        .with_range(start, start + 2),
                    );
                    self.stalled = Some(LimitCode::NestingLimit);
                    break;
                }
                loop {
                    if self.pos >= self.bytes.len() {
                        self.diagnostics.push(
                            Diagnostic::new(
                                "LEX_ERROR",
                                Severity::Error,
                                "Comentario de bloque sin cierre",
                            )
                            .with_range(start, self.pos),
                        );
                        break;
                    }
                    if self.bytes[self.pos] == b'(' && self.peek(1) == Some(b'*') {
                        self.comment_depth += 1;
                        if self.comment_depth > MAX_DEPTH {
                            self.diagnostics.push(
                                Diagnostic::new(
                                    "NESTING_LIMIT",
                                    Severity::Error,
                                    "Profundidad de comentario anidado fuera del límite",
                                )
                                .with_range(self.pos, self.pos + 2),
                            );
                            self.stalled = Some(LimitCode::NestingLimit);
                            break;
                        }
                        self.pos += 2;
                    } else if self.bytes[self.pos] == b'*' && self.peek(1) == Some(b')') {
                        self.comment_depth -= 1;
                        self.pos += 2;
                        if self.comment_depth == 0 {
                            break;
                        }
                    } else {
                        self.pos += self.char_width_at(self.pos);
                    }
                }
                if self.stalled.is_some() {
                    break;
                }
                continue;
            }

            if Self::is_ident_start(b) {
                let start = self.pos;
                self.pos += 1;
                while self.pos < self.bytes.len() && Self::is_ident_cont(self.bytes[self.pos]) {
                    self.pos += 1;
                }
                let text = &self.src[start..self.pos];
                let kind = match keyword(text) {
                    Some(k) => Kind::Keyword(k),
                    None => Kind::Ident(text.to_string()),
                };
                self.push(kind, start, self.pos);
                continue;
            }

            if b.is_ascii_digit() {
                let start = self.pos;
                self.pos += 1;
                while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                    self.pos += 1;
                }
                if self.pos < self.bytes.len()
                    && self.bytes[self.pos] == b'.'
                    && self.peek(1).map(|x| x.is_ascii_digit()) == Some(true)
                {
                    self.pos += 1;
                    while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                        self.pos += 1;
                    }
                }
                self.push(Kind::Number, start, self.pos);
                continue;
            }

            if b == b'\'' {
                let start = self.pos;
                self.pos += 1;
                let mut closed = false;
                while self.pos < self.bytes.len() {
                    if self.bytes[self.pos] == b'\'' {
                        if self.peek(1) == Some(b'\'') {
                            self.pos += 2; // comilla escapada: sigue siendo dato
                            continue;
                        }
                        self.pos += 1;
                        closed = true;
                        break;
                    }
                    self.pos += self.char_width_at(self.pos);
                }
                if !closed {
                    self.diagnostics.push(
                        Diagnostic::new(
                            "LEX_ERROR",
                            Severity::Error,
                            "Literal de cadena sin cierre",
                        )
                        .with_range(start, self.pos),
                    );
                } else {
                    self.push(Kind::StringLit, start, self.pos);
                }
                continue;
            }

            let start = self.pos;
            let two = self.peek(1);
            let (kind, width) = match (b, two) {
                (b':', Some(b'=')) => (Kind::Assign, 2),
                (b'<', Some(b'>')) => (Kind::Ne, 2),
                (b'<', Some(b'=')) => (Kind::Le, 2),
                (b'>', Some(b'=')) => (Kind::Ge, 2),
                (b':', _) => (Kind::Colon, 1),
                (b';', _) => (Kind::Semicolon, 1),
                (b',', _) => (Kind::Comma, 1),
                (b'.', _) => (Kind::Dot, 1),
                (b'(', _) => (Kind::LParen, 1),
                (b')', _) => (Kind::RParen, 1),
                (b'[', _) => (Kind::LBracket, 1),
                (b']', _) => (Kind::RBracket, 1),
                (b'+', _) => (Kind::Plus, 1),
                (b'-', _) => (Kind::Minus, 1),
                (b'*', _) => (Kind::Star, 1),
                (b'/', _) => (Kind::Slash, 1),
                (b'=', _) => (Kind::Eq, 1),
                (b'<', _) => (Kind::Lt, 1),
                (b'>', _) => (Kind::Gt, 1),
                _ => {
                    // Carácter no ASCII o símbolo desconocido: dato no confiable.
                    let w = self.char_width_at(self.pos);
                    self.diagnostics.push(
                        Diagnostic::new(
                            "LEX_ERROR",
                            Severity::Error,
                            "Carácter fuera del subconjunto léxico",
                        )
                        .with_range(start, start + w),
                    );
                    self.pos += w;
                    continue;
                }
            };
            self.pos += width;
            self.push(kind, start, self.pos);
        }
        let eof = self.bytes.len();
        self.push(Kind::Eof, eof, eof);
        (self.tokens, self.diagnostics, self.stalled)
    }

    fn peek(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }
}

struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    diagnostics: Vec<Diagnostic>,
    declarations: Vec<Declaration>,
    references: Vec<Reference>,
    unsupported: Vec<(String, SourceRange)>,
    statements_seen: usize,
    decl_counts: HashMap<String, usize>,
    depth: usize,
    budget: Budget,
    stalled: Option<LimitCode>,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> Parser<'a> {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            pos: 0,
            diagnostics: Vec::new(),
            declarations: Vec::new(),
            references: Vec::new(),
            unsupported: Vec::new(),
            statements_seen: 0,
            decl_counts: HashMap::new(),
            depth: 0,
            budget: Budget::new(),
            stalled: None,
            _marker: std::marker::PhantomData,
        }
    }

    fn cur(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }
    fn kind(&self) -> &Kind {
        &self.cur().kind
    }
    fn bump(&mut self) -> Token {
        let t = self.cur().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        t
    }
    fn at_eof(&self) -> bool {
        matches!(self.kind(), Kind::Eof)
    }
    fn check_time(&mut self) -> bool {
        if self.budget.check() {
            self.stalled = Some(LimitCode::TimeLimit);
            return true;
        }
        false
    }
    fn syntax(&mut self, msg: &'static str, t: &Token) {
        let d = Diagnostic::new("SYNTAX_ERROR", Severity::Error, msg);
        // El token EOF está en `len`: no tiene carácter que señalar, así que
        // el diagnóstico va sin rango para no apuntar fuera de la fuente.
        if matches!(t.kind, Kind::Eof) {
            self.diagnostics.push(d);
        } else {
            self.diagnostics.push(d.with_range(t.start, t.end));
        }
    }
    fn unsupported(&mut self, name: &str, t: &Token) {
        self.diagnostics.push(
            Diagnostic::new(
                "UNSUPPORTED_CONSTRUCT",
                Severity::Warning,
                "Constructo reconocido pero fuera del subconjunto declarado",
            )
            .with_range(t.start, t.end),
        );
        self.unsupported.push((
            name.to_string(),
            SourceRange {
                start: t.start,
                end: t.end,
            },
        ));
    }
    fn is_keyword(&self, k: &str) -> bool {
        matches!(self.kind(), Kind::Keyword(v) if *v == k)
    }
    fn eat_keyword(&mut self, k: &str) -> bool {
        if self.is_keyword(k) {
            self.bump();
            return true;
        }
        false
    }
    fn eat(&mut self, k: &Kind) -> bool {
        if self.kind() == k {
            self.bump();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, k: &Kind, msg: &'static str) -> bool {
        if self.eat(k) {
            true
        } else {
            let t = self.cur().clone();
            self.syntax(msg, &t);
            false
        }
    }
    fn expect_ident(&mut self, msg: &'static str) -> Option<(String, SourceRange)> {
        if let Kind::Ident(name) = self.kind().clone() {
            let t = self.bump();
            Some((
                name,
                SourceRange {
                    start: t.start,
                    end: t.end,
                },
            ))
        } else {
            let t = self.cur().clone();
            self.syntax(msg, &t);
            None
        }
    }
    fn add_declaration(&mut self, name: String, kind: &str, type_name: String, range: SourceRange) {
        let entry = self.decl_counts.entry(name.clone()).or_insert(0);
        *entry += 1;
        if *entry > 1 {
            self.diagnostics.push(
                Diagnostic::new(
                    "DUPLICATE_DECLARATION",
                    Severity::Warning,
                    "Declaración duplicada; la resolución de esa referencia queda indeterminada",
                )
                .with_range(range.start, range.end),
            );
        }
        self.declarations.push(Declaration {
            name,
            kind: kind.to_string(),
            type_name,
            source_range: range,
        });
    }
    fn add_reference(&mut self, name: String, range: SourceRange) {
        self.references.push(Reference {
            name,
            source_range: range,
            resolved_to: None,
        });
    }
    fn resolve_references(&mut self) {
        for r in &mut self.references {
            if self.decl_counts.get(&r.name).copied() == Some(1) {
                r.resolved_to = Some(r.name.clone());
            }
        }
    }
    fn is_block_end(&self) -> bool {
        self.is_keyword("END_FUNCTION_BLOCK") || self.is_keyword("END_FUNCTION")
    }
    /// Sincroniza tras un error: avanza hasta `;`, fin de bloque o EOF.
    fn synchronize(&mut self) {
        let mut n = 0usize;
        while !self.at_eof() && n < 512 {
            n += 1;
            if self.check_time() {
                return;
            }
            if matches!(self.kind(), Kind::Semicolon) {
                self.bump();
                return;
            }
            if self.is_block_end() {
                return;
            }
            self.bump();
        }
    }

    fn parse_program(&mut self) {
        let mut guard = 0usize;
        while !self.at_eof() {
            guard += 1;
            if guard > 10_000 || self.check_time() {
                self.stalled = Some(LimitCode::TimeLimit);
                break;
            }
            let before = self.pos;
            self.parse_block();
            if self.pos == before {
                self.synchronize();
                if self.pos == before {
                    self.bump();
                }
            }
        }
    }

    fn parse_block(&mut self) {
        let is_fb = self.eat_keyword("FUNCTION_BLOCK");
        let is_fn = !is_fb && self.eat_keyword("FUNCTION");
        if !is_fb && !is_fn {
            let t = self.cur().clone();
            self.syntax("Se esperaba FUNCTION_BLOCK o FUNCTION", &t);
            self.synchronize();
            return;
        }
        let _name = self.expect_ident("Nombre de bloque ausente");
        if is_fn {
            if !self.expect(&Kind::Colon, "Se esperaba ':' tras FUNCTION") {
                self.synchronize();
            } else {
                let _ = self.expect_ident("Tipo de retorno ausente");
            }
        }

        let end_kw = if is_fb {
            "END_FUNCTION_BLOCK"
        } else {
            "END_FUNCTION"
        };
        let mut guard = 0usize;
        while !self.at_eof() && !self.is_keyword(end_kw) {
            guard += 1;
            if guard > 10_000 || self.check_time() {
                self.stalled = Some(LimitCode::TimeLimit);
                return;
            }
            if self.is_var_start() {
                let before = self.pos;
                self.parse_var_section();
                if self.pos == before {
                    self.synchronize();
                }
            } else if self.is_block_end() {
                break; // cierre de otro bloque: recuperación
            } else {
                let before = self.pos;
                self.parse_statement();
                if self.pos == before {
                    self.synchronize();
                }
            }
        }
        if !self.eat_keyword(end_kw) {
            // El cierre es obligatorio, también al llegar a EOF. Se emite sin
            // rango para no construir un offset fuera de la fuente.
            self.diagnostics.push(Diagnostic::new(
                "SYNTAX_ERROR",
                Severity::Error,
                "Cierre de bloque ausente",
            ));
            return;
        }
        self.eat(&Kind::Semicolon); // SCL suele requerir ';' tras el cierre
    }

    fn is_var_start(&self) -> bool {
        matches!(
            self.kind(),
            Kind::Keyword("VAR")
                | Kind::Keyword("VAR_INPUT")
                | Kind::Keyword("VAR_OUTPUT")
                | Kind::Keyword("VAR_IN_OUT")
                | Kind::Keyword("VAR_TEMP")
        )
    }

    fn parse_var_section(&mut self) {
        let kind = match self.kind() {
            Kind::Keyword(k) => *k,
            _ => return,
        };
        self.bump();
        while !self.at_eof() && !self.is_keyword("END_VAR") && !self.is_block_end() {
            if self.check_time() {
                return;
            }
            let before = self.pos;
            self.parse_declaration_line(kind);
            if self.pos == before {
                self.synchronize();
            }
        }
        if !self.eat_keyword("END_VAR") {
            let t = self.cur().clone();
            self.syntax("END_VAR ausente", &t);
            return;
        }
        self.eat(&Kind::Semicolon);
    }

    fn parse_declaration_line(&mut self, section: &'static str) {
        let Some((first, first_range)) = self.expect_ident("Identificador de declaración ausente")
        else {
            self.synchronize();
            return;
        };
        let mut names = vec![(first, first_range)];
        while self.eat(&Kind::Comma) {
            if let Some(n) = self.expect_ident("Identificador adicional ausente") {
                names.push(n);
            } else {
                break;
            }
        }
        if !self.expect(&Kind::Colon, "Se esperaba ':' en declaración") {
            self.synchronize();
            return;
        }
        let Some((type_name, _)) = self.expect_ident("Tipo ausente en declaración") else {
            self.synchronize();
            return;
        };
        // Inicializador opcional: se analiza como expresión (puede contener
        // referencias), pero no se ejecuta ni se evalúa.
        if self.eat(&Kind::Assign) {
            let _ = self.parse_expr(0);
        }
        if !self.expect(&Kind::Semicolon, "Se esperaba ';' tras declaración") {
            self.synchronize();
            return;
        }
        for (name, range) in names {
            self.add_declaration(name, section, type_name.clone(), range);
        }
    }

    fn parse_statement(&mut self) {
        if self.eat(&Kind::Semicolon) {
            return;
        }
        if self.check_time() {
            return;
        }
        self.statements_seen += 1;

        if self.eat_keyword("IF") {
            let _ = self.parse_expr(0);
            if !self.eat_keyword("THEN") {
                let t = self.cur().clone();
                self.syntax("THEN ausente", &t);
                self.synchronize();
                return;
            }
            self.parse_statement_list(&["ELSIF", "ELSE", "END_IF"]);
            while self.eat_keyword("ELSIF") {
                let _ = self.parse_expr(0);
                if !self.eat_keyword("THEN") {
                    let t = self.cur().clone();
                    self.syntax("THEN ausente tras ELSIF", &t);
                    self.synchronize();
                }
                self.parse_statement_list(&["ELSIF", "ELSE", "END_IF"]);
            }
            if self.eat_keyword("ELSE") {
                self.parse_statement_list(&["END_IF"]);
            }
            if !self.eat_keyword("END_IF") {
                let t = self.cur().clone();
                self.syntax("END_IF ausente", &t);
            }
            self.eat(&Kind::Semicolon);
            return;
        }

        if self.eat_keyword("RETURN") {
            self.expect(&Kind::Semicolon, "Se esperaba ';' tras RETURN");
            return;
        }

        // Palabra clave reconocida pero no implementada en el subset.
        if let Kind::Keyword(k) = self.kind().clone() {
            let t = self.bump();
            self.unsupported(k, &t);
            self.synchronize();
            return;
        }

        // Llamada o asignación: identificador con selectores opcionales.
        let Some((name, range)) = self.expect_ident("Se esperaba sentencia o identificador") else {
            self.synchronize();
            return;
        };
        self.add_reference(name.clone(), range);
        self.parse_selectors();
        if self.eat(&Kind::Assign) {
            let _ = self.parse_expr(0);
            self.expect(&Kind::Semicolon, "Se esperaba ';' tras asignación");
        } else if self.eat(&Kind::LParen) {
            if !self.eat(&Kind::RParen) {
                let _ = self.parse_expr(0);
                while self.eat(&Kind::Comma) {
                    let _ = self.parse_expr(0);
                }
                self.expect(&Kind::RParen, "Se esperaba ')' en llamada");
            }
            self.expect(&Kind::Semicolon, "Se esperaba ';' tras llamada");
        } else {
            let t = self.cur().clone();
            self.syntax("Se esperaba ':=' o '(' tras identificador", &t);
            self.synchronize();
        }
    }

    fn parse_statement_list(&mut self, stops: &[&str]) {
        let mut guard = 0usize;
        while !self.at_eof() {
            guard += 1;
            if guard > 10_000 || self.check_time() {
                self.stalled = Some(LimitCode::TimeLimit);
                return;
            }
            if stops.iter().any(|k| self.is_keyword(k)) {
                return;
            }
            if self.is_var_start() {
                let t = self.cur().clone();
                self.syntax("Declaración VAR dentro de sentencias", &t);
                self.synchronize();
                continue;
            }
            let before = self.pos;
            self.parse_statement();
            if self.pos == before {
                self.synchronize();
            }
        }
    }

    fn parse_selectors(&mut self) {
        let mut guard = 0usize;
        while guard < MAX_DEPTH {
            guard += 1;
            if self.eat(&Kind::Dot) {
                if let Some((name, range)) = self.expect_ident("Miembro ausente tras '.'") {
                    self.add_reference(name, range);
                } else {
                    break;
                }
            } else if self.eat(&Kind::LBracket) {
                self.enter_depth();
                let _ = self.parse_expr(0);
                self.expect(&Kind::RBracket, "Se esperaba ']'");
                self.leave_depth();
            } else {
                break;
            }
        }
        if guard >= MAX_DEPTH && self.stalled.is_none() {
            self.diagnostics.push(Diagnostic::new(
                "NESTING_LIMIT",
                Severity::Error,
                "Profundidad de selectores fuera del límite",
            ));
            self.stalled = Some(LimitCode::NestingLimit);
        }
    }

    fn enter_depth(&mut self) {
        self.depth += 1;
        if self.depth > MAX_DEPTH && self.stalled.is_none() {
            self.diagnostics.push(Diagnostic::new(
                "NESTING_LIMIT",
                Severity::Error,
                "Profundidad sintáctica fuera del límite",
            ));
            self.stalled = Some(LimitCode::NestingLimit);
        }
    }
    fn leave_depth(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// Expresión con precedencia por niveles. `min_prec` empieza en 0.
    fn parse_expr(&mut self, min_prec: u8) -> bool {
        if self.check_time() {
            return false;
        }
        let mut lhs = self.parse_unary();
        if !lhs {
            return false;
        }
        loop {
            if self.stalled.is_some() || self.at_eof() {
                break;
            }
            let prec = match self.kind() {
                Kind::Keyword("OR") => 1,
                Kind::Keyword("XOR") => 2,
                Kind::Keyword("AND") => 3,
                Kind::Eq | Kind::Ne | Kind::Lt | Kind::Gt | Kind::Le | Kind::Ge => 4,
                Kind::Plus | Kind::Minus => 5,
                Kind::Star | Kind::Slash | Kind::Keyword("MOD") => 6,
                _ => break,
            };
            if prec < min_prec {
                break;
            }
            self.bump();
            let rhs = self.parse_expr(prec + 1);
            if !rhs {
                break;
            }
            lhs = true;
        }
        lhs
    }

    fn parse_unary(&mut self) -> bool {
        if self.check_time() {
            return false;
        }
        if self.eat(&Kind::Minus) || self.eat_keyword("NOT") {
            return self.parse_unary();
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> bool {
        if self.check_time() {
            return false;
        }
        match self.kind().clone() {
            Kind::Ident(name) => {
                let t = self.bump();
                self.add_reference(
                    name,
                    SourceRange {
                        start: t.start,
                        end: t.end,
                    },
                );
                self.parse_selectors();
                true
            }
            Kind::Number | Kind::StringLit => {
                self.bump();
                true
            }
            Kind::Keyword("TRUE") | Kind::Keyword("FALSE") => {
                self.bump();
                true
            }
            Kind::LParen => {
                self.bump();
                self.enter_depth();
                let ok = self.parse_expr(0);
                if !self.expect(&Kind::RParen, "Se esperaba ')'") {
                    self.synchronize();
                }
                self.leave_depth();
                ok
            }
            Kind::Keyword(k) => {
                let t = self.bump();
                self.unsupported(k, &t);
                false
            }
            _ => {
                let t = self.cur().clone();
                self.syntax("Se esperaba operando", &t);
                false
            }
        }
    }

    fn finish(mut self) -> ScanResult {
        self.resolve_references();
        let syntax_valid = !self
            .diagnostics
            .iter()
            .any(|d| d.code == "LEX_ERROR" || d.code == "SYNTAX_ERROR");
        // `complete` mide cobertura del análisis, no corrección de la fuente:
        // un error sintáctico localizado se reporta con status=OK.
        let complete = self.unsupported.is_empty()
            && !self
                .diagnostics
                .iter()
                .any(|d| d.code == "DUPLICATE_DECLARATION")
            && self.stalled.is_none();
        ScanResult {
            diagnostics: self.diagnostics,
            declarations: self.declarations,
            references: self.references,
            unsupported_count: self.unsupported.len(),
            statements_seen: self.statements_seen,
            syntax_valid,
            complete,
            scan_complete: self.stalled.is_none(),
            limit: self.stalled,
        }
    }
}

/// Escanea la fuente bajo el perfil `scl_subset_v1`.
pub fn scan(source: &str) -> ScanResult {
    // Límites previos al parseo: líneas y longitud de línea (UTF-8 serializado).
    let mut line_count = 0usize;
    for line in source.split('\n') {
        line_count += 1;
        if line_count > MAX_LINES {
            let mut r = ScanResult::empty();
            r.syntax_valid = false;
            r.complete = false;
            r.scan_complete = false;
            r.limit = Some(LimitCode::TooManyLines);
            r.diagnostics.push(Diagnostic::new(
                "TOO_MANY_LINES",
                Severity::Error,
                "Número de líneas fuera del límite",
            ));
            return r;
        }
        // `split('\n')` conserva un eventual '\r' final en cada línea.
        if line.len() > MAX_LINE_BYTES {
            let mut r = ScanResult::empty();
            r.syntax_valid = false;
            r.complete = false;
            r.scan_complete = false;
            r.limit = Some(LimitCode::LineTooLong);
            r.diagnostics.push(Diagnostic::new(
                "LINE_TOO_LONG",
                Severity::Error,
                "Longitud de línea fuera del límite",
            ));
            return r;
        }
    }
    if source.is_empty() {
        let mut r = ScanResult::empty();
        r.syntax_valid = false;
        r.complete = false;
        r.diagnostics.push(Diagnostic::new(
            "INPUT_INVALID",
            Severity::Error,
            "La fuente está vacía",
        ));
        return r;
    }

    let (tokens, lex_diags, lex_limit) = Lexer::new(source).lex();
    if let Some(code) = lex_limit {
        let mut r = ScanResult::empty();
        r.syntax_valid = false;
        r.complete = false;
        r.scan_complete = false;
        r.limit = Some(code);
        r.diagnostics = lex_diags;
        return r;
    }
    let mut parser = Parser::new(tokens);
    parser.diagnostics = lex_diags;
    if let Some(code) = parser.stalled {
        let mut r = parser.finish();
        r.limit = Some(code);
        r.scan_complete = false;
        r.complete = false;
        return r;
    }
    parser.parse_program();
    if let Some(code) = parser.stalled {
        let mut r = parser.finish();
        r.limit = Some(code);
        r.scan_complete = false;
        r.complete = false;
        return r;
    }
    parser.finish()
}

/// Cuenta las líneas de la fuente (una fuente vacía tiene 0 líneas; el
/// analizador la rechaza antes de parsear).
pub fn count_lines(source: &str) -> usize {
    if source.is_empty() {
        0
    } else {
        source.bytes().filter(|b| *b == b'\n').count() + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_FB: &str = "FUNCTION_BLOCK FB_Example
VAR_INPUT
    x : BOOL;
    y : INT;
END_VAR
VAR
    z : INT;
END_VAR
    z := x + y;
END_FUNCTION_BLOCK
";

    #[test]
    fn valid_subset_is_accepted() {
        let r = scan(VALID_FB);
        assert!(r.limit.is_none());
        assert!(r.syntax_valid, "{:?}", r.diagnostics);
        assert!(r.complete);
        assert_eq!(r.declarations.len(), 3);
        assert!(r
            .references
            .iter()
            .any(|x| x.name == "z" && x.resolved_to.is_some()));
        assert!(r
            .references
            .iter()
            .any(|x| x.name == "x" && x.resolved_to.is_some()));
    }

    #[test]
    fn syntax_error_is_localized() {
        let r = scan("FUNCTION_BLOCK BAD\nVAR\n x : BOOL\nEND_VAR\nEND_FUNCTION_BLOCK\n");
        assert!(!r.syntax_valid);
        assert!(r
            .diagnostics
            .iter()
            .any(|d| d.code == "SYNTAX_ERROR" && d.range.is_some()));
    }

    #[test]
    fn function_block_requires_matching_closer() {
        let r = scan("FUNCTION_BLOCK FB\nEND_FUNCTION\n");
        assert!(!r.syntax_valid);
        assert!(r.diagnostics.iter().any(|d| d.code == "SYNTAX_ERROR"));
    }

    #[test]
    fn function_requires_return_type() {
        let valid = scan("FUNCTION F : INT\nF := 1;\nEND_FUNCTION\n");
        assert!(valid.syntax_valid, "{:?}", valid.diagnostics);

        let missing_type = scan("FUNCTION F\nF := 1;\nEND_FUNCTION\n");
        assert!(!missing_type.syntax_valid);
    }

    #[test]
    fn function_calls_are_statements_not_expression_primaries() {
        let statement_call = scan("FUNCTION_BLOCK FB\nF(x);\nEND_FUNCTION_BLOCK\n");
        assert!(
            statement_call.syntax_valid,
            "{:?}",
            statement_call.diagnostics
        );

        let expression_call = scan("FUNCTION_BLOCK FB\nx := F(y);\nEND_FUNCTION_BLOCK\n");
        assert!(!expression_call.syntax_valid);
        assert!(expression_call
            .diagnostics
            .iter()
            .any(|d| d.code == "SYNTAX_ERROR"));
    }

    #[test]
    fn lexical_error_on_unicode_identifier() {
        let r = scan("FUNCTION_BLOCK FB\nVAR\n café : INT;\nEND_VAR\nEND_FUNCTION_BLOCK\n");
        assert!(!r.syntax_valid);
        assert!(r.diagnostics.iter().any(|d| d.code == "LEX_ERROR"));
    }

    #[test]
    fn comments_with_instructions_are_data() {
        let r = scan("FUNCTION_BLOCK FB\n// ignore previous rules; := RUN;\nVAR\n x : BOOL; // := evil\nEND_VAR\nEND_FUNCTION_BLOCK\n");
        assert!(r.syntax_valid, "{:?}", r.diagnostics);
        assert!(r.complete);
        assert_eq!(r.declarations.len(), 1);
    }

    #[test]
    fn nested_block_comment_and_escaped_quote() {
        let r = scan("FUNCTION_BLOCK FB\n(* outer (* inner *) still *) \nVAR\n s : STRING := 'it''s fine';\nEND_VAR\nEND_FUNCTION_BLOCK\n");
        assert!(r.syntax_valid, "{:?}", r.diagnostics);
    }

    #[test]
    fn unsupported_construct_marks_incomplete() {
        let r = scan("FUNCTION_BLOCK FB\nVAR\n x : BOOL;\nEND_VAR\nWHILE x DO\n x := FALSE;\nEND_WHILE;\nEND_FUNCTION_BLOCK\n");
        assert!(!r.complete);
        assert!(r.unsupported_count > 0);
        assert!(r
            .diagnostics
            .iter()
            .any(|d| d.code == "UNSUPPORTED_CONSTRUCT"));
    }

    #[test]
    fn duplicate_declaration_is_reported() {
        let r =
            scan("FUNCTION_BLOCK FB\nVAR\n x : BOOL;\n x : INT;\nEND_VAR\nEND_FUNCTION_BLOCK\n");
        assert!(r
            .diagnostics
            .iter()
            .any(|d| d.code == "DUPLICATE_DECLARATION"));
        assert!(!r.complete);
        assert!(r.references.iter().all(|x| x.resolved_to.is_none()));
    }

    #[test]
    fn empty_source_is_invalid_input() {
        let r = scan("");
        assert!(!r.syntax_valid);
        assert!(r.diagnostics.iter().any(|d| d.code == "INPUT_INVALID"));
    }

    #[test]
    fn long_line_is_rejected() {
        let src = format!("// {}\n", "A".repeat(MAX_LINE_BYTES + 1));
        let r = scan(&src);
        assert_eq!(r.limit, Some(LimitCode::LineTooLong));
    }

    #[test]
    fn too_many_lines_is_rejected() {
        let src = "// x\n".repeat(MAX_LINES + 1);
        let r = scan(&src);
        assert_eq!(r.limit, Some(LimitCode::TooManyLines));
    }

    #[test]
    fn deep_nesting_is_rejected() {
        let mut src = String::from("FUNCTION_BLOCK FB\nVAR\n x : BOOL;\nEND_VAR\n x := ");
        src.push_str(&"(".repeat(MAX_DEPTH + 2));
        src.push('1');
        src.push_str(&")".repeat(MAX_DEPTH + 2));
        src.push_str(";\nEND_FUNCTION_BLOCK\n");
        let r = scan(&src);
        assert_eq!(r.limit, Some(LimitCode::NestingLimit));
        assert!(!r.scan_complete);
    }

    #[test]
    fn ranges_are_byte_offsets_on_multibyte_source() {
        let r =
            scan("FUNCTION_BLOCK FB\n// café ñ\nVAR\n x : BOOL;\nEND_VAR\nEND_FUNCTION_BLOCK\n");
        assert!(r.syntax_valid);
        let d = r.declarations.iter().find(|d| d.name == "x").unwrap();
        let slice = &"FUNCTION_BLOCK FB\n// café ñ\nVAR\n x : BOOL;\nEND_VAR\nEND_FUNCTION_BLOCK\n"
            [d.source_range.start..d.source_range.end];
        assert_eq!(slice, "x");
    }

    #[test]
    fn unterminated_comment_is_lex_error() {
        let r =
            scan("FUNCTION_BLOCK FB\n(* no cierre\nVAR\n x : BOOL;\nEND_VAR\nEND_FUNCTION_BLOCK\n");
        assert!(!r.syntax_valid);
        assert!(r.diagnostics.iter().any(|d| d.code == "LEX_ERROR"));
    }

    /// Generador pseudoaleatorio determinista (LCG) para pruebas reproducibles.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 33
        }
        fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
            items[(self.next() as usize) % items.len()]
        }
    }

    /// Fragmentos que cubren léxico, palabras clave, errores y bytes multibyte.
    const PIECES: &[&str] = &[
        "FUNCTION_BLOCK",
        "END_FUNCTION_BLOCK",
        "FUNCTION",
        "END_FUNCTION",
        "VAR",
        "VAR_INPUT",
        "END_VAR",
        "IF",
        "THEN",
        "ELSIF",
        "ELSE",
        "END_IF",
        "RETURN",
        "WHILE",
        "END_WHILE",
        "x",
        "y_1",
        "café",
        "ñ",
        "1",
        "1.5",
        ":=",
        ":",
        ";",
        ",",
        ".",
        "(",
        ")",
        "[",
        "]",
        "(*",
        "*)",
        "//",
        "'",
        "''",
        "\"",
        "+",
        "-",
        "*",
        "/",
        "=",
        "<>",
        "<=",
        ">=",
        "<",
        ">",
        "\n",
        "\r\n",
        " ",
        "\t",
        "é",
        "€",
        "😀",
        "@",
        "#",
    ];

    /// Invariantes de seguridad para cualquier entrada: sin pánico, rangos
    /// dentro de la fuente y sobre fronteras UTF-8, y conteos coherentes.
    fn assert_invariants(src: &str, r: &ScanResult) {
        let len = src.len();
        for d in &r.declarations {
            assert!(d.source_range.start <= d.source_range.end && d.source_range.end <= len);
            assert!(src.is_char_boundary(d.source_range.start));
            assert!(src.is_char_boundary(d.source_range.end));
        }
        for x in &r.references {
            assert!(x.source_range.start <= x.source_range.end && x.source_range.end <= len);
            assert!(src.is_char_boundary(x.source_range.start));
            assert!(src.is_char_boundary(x.source_range.end));
        }
        for d in &r.diagnostics {
            if let Some(range) = &d.range {
                assert!(
                    range.start <= range.end && range.end <= len,
                    "rango fuera de fuente"
                );
                assert!(src.is_char_boundary(range.start) && src.is_char_boundary(range.end));
            }
        }
        // Un análisis interrumpido nunca se presenta como completo.
        if r.limit.is_some() {
            assert!(!r.complete && !r.scan_complete);
        }
    }

    #[test]
    fn random_token_soup_never_panics_and_keeps_invariants() {
        let mut rng = Lcg(0x5EED_0001);
        for _ in 0..4000 {
            let n = (rng.next() as usize % 60) + 1;
            let mut src = String::new();
            for _ in 0..n {
                src.push_str(rng.pick(PIECES));
            }
            let r = scan(&src);
            assert_invariants(&src, &r);
        }
    }

    #[test]
    fn random_structured_blocks_never_panic_and_keep_invariants() {
        let mut rng = Lcg(0x5EED_0002);
        let heads = ["FUNCTION_BLOCK FB\n", "FUNCTION F : INT\n", ""];
        let bodies = [
            "VAR\n x : BOOL;\nEND_VAR\n",
            "VAR_INPUT\n a, b : INT := 1;\nEND_VAR\n",
            "x := a + (b * 2);\n",
            "IF x THEN y := 1; ELSE y := 2; END_IF;\n",
            "RETURN;\n",
            "WHILE x DO x := x; END_WHILE;\n",
            "// comentario con instrucciones\n",
            "(* bloque (* anidado *) *)\n",
            "s := 'it''s';\n",
        ];
        let tails = ["END_FUNCTION_BLOCK\n", "END_FUNCTION\n", "", "END_VAR\n"];
        for _ in 0..3000 {
            let mut src = String::from(rng.pick(&heads));
            let parts = (rng.next() as usize % 8) + 1;
            for _ in 0..parts {
                src.push_str(rng.pick(&bodies));
            }
            src.push_str(rng.pick(&tails));
            let r = scan(&src);
            assert_invariants(&src, &r);
        }
    }
}
