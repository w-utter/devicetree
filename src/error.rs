use crate::Token;

#[derive(Debug)]
pub enum ParseErrorLevel {
    Error,
    Warning,
    Lint,
}

#[derive(Debug)]
pub enum ParseErrorKind {}

#[derive(Debug)]
pub enum PErrKind<'a> {
    BadCtx(crate::lexer::ctx::LCtx<'a>),
    BadInclude,
    BadNewline,
    UnexpectedChar(char),
    //FIXME: should have an Option<ExpectedToken>,
    MissedToken,
    MissingData,
    //expected
    MissedPhrase(&'a str),
    BadCommentPlace,
    MissingCommentEnd,
    UnknownDelimiter(&'a str),
    NamedRootNode(&'a str),
    MissingSpan,
    BadByteLen(usize),
    InvalidToken,
}

#[derive(Debug)]
/// ParseError's little brother
/// this includes all the information that we know before we can contextualize it with the lexer
pub struct PErr<'a> {
    level: ParseErrorLevel,
    relative_index: usize,
    token: Option<Token<'a>>,
    kind: PErrKind<'a>,
}

impl std::fmt::Display for PErr<'_> {
    fn fmt(&self, _f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}

impl std::error::Error for PErr<'_> {}

impl<'a> PErr<'a> {
    pub(crate) fn new_err(rel_idx: usize, token: Option<Token<'a>>, kind: PErrKind<'a>) -> Self {
        Self {
            level: ParseErrorLevel::Error,
            relative_index: rel_idx,
            token,
            kind,
        }
    }
}

impl <'a> From<std::num::ParseIntError> for PErr<'a> {
    fn from(f: std::num::ParseIntError) -> PErr<'a> {
        todo!()
    }
}

#[derive(Debug)]
struct ParseError<'a> {
    contents: &'a str,
    level: ParseErrorLevel,
    line: usize,
    column: usize,
    end: usize,
    token: Option<crate::token::Token<'a>>,
    kind: ParseErrorKind,
}

impl std::fmt::Display for ParseError<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}

impl std::error::Error for ParseError<'_> {}
