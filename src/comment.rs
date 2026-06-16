use crate::token;

#[derive(Debug)]
pub enum Comment<'a> {
    Inline(token::InlineComment<'a>),
    MultilineStart(token::MultilineCommentStart<'a>),
    Multiline(token::MultilineComment<'a>),
    MultilineEnd(token::MultilineCommentEnd<'a>),
    DocComment(token::DocComment<'a>),
    Comment(token::Comment<'a>),
}

pub enum CommentKind {
    /// `/**/`
    C,
    /// `//`
    CC,
}

use crate::{PErr, PErrKind};
use crate::token::Token;
use crate::lexer::ctx::{LCtx, CommentCtx};

pub(crate) trait UseComment<'a>: Sized {
    /// NOTE: this is after the first '/' is known to be taken
    const USE_COMMENT: bool = false;

    fn take_comment(data: &'a str) -> Result<(Self, usize), PErr<'a>> {
        let (comment, len) = match data.chars().next() {
            Some('/') => Self::take_cc_comment(&data[1..]),
            Some('*') => Self::take_c_comment(&data[1..], true),
            Some(ch) => return Err(PErr::new_err(0, None, PErrKind::UnexpectedChar(ch))),
            _ => return Err(PErr::new_err(0, None, PErrKind::MissingData)),
        }?;
        Ok((comment, len + 1))
    }
    fn take_comment_with_kind(data: &'a str) -> Result<(Self, usize, CommentKind), PErr<'a>> {
        let ((comment, len), kind) = match data.chars().next() {
            Some('/') => (Self::take_cc_comment(&data[1..])?, CommentKind::CC),
            Some('*') => (Self::take_c_comment(&data[1..], true)?, CommentKind::C),
            Some(ch) => return Err(PErr::new_err(0, None, PErrKind::UnexpectedChar(ch))),
            _ => return Err(PErr::new_err(0, None, PErrKind::MissingData)),
        };
        Ok((comment, len + 1, kind))
    }

    fn try_take_comment(data: &'a str) -> Result<Option<(Self, usize)>, PErr<'a>> {
        let (comment, len) = match data.chars().next() {
            Some('/') => Self::take_cc_comment(&data[1..]),
            Some('*') => Self::take_c_comment(&data[1..], true),
            _ => return Ok(None),
        }?;
        Ok(Some((comment, len + 1)))
    }

    fn into_token(self) -> Token<'a> {
        unreachable!()
    }

    fn into_token_with_ctx(
        self,
        lctx: &mut LCtx<'a>,
        lenient: bool,
    ) -> Result<Token<'a>, PErr<'a>> {
        unreachable!()
    }
    fn into_token_with_comment_ctx(
        self,
        lctx: &mut LCtx<'a>,
        cctx: CommentCtx<'a>,
        lenient: bool,
    ) -> Result<Token<'a>, PErr<'a>> {
        unreachable!()
    }

    ///parse a comment like '/* */'
    fn take_c_comment(data: &'a str, start: bool) -> Result<(Self, usize), PErr<'a>>;
    ///parse a comment like '//'
    fn take_cc_comment(data: &'a str) -> Result<(Self, usize), PErr<'a>>;
}

impl<'a> UseComment<'a> for Comment<'a> {
    const USE_COMMENT: bool = true;
    fn take_c_comment(data: &'a str, starting: bool) -> Result<(Self, usize), PErr<'a>> {
        let mut current_index = 0;
        let mut has_end = false;
        let mut has_asterisk = false;

        let mut start = None;
        let mut end = None;

        let mut only_whitespace = true;
        let mut asterisk_offset = false;

        for ch in data.chars() {
            match ch {
                '*' => {
                    has_asterisk = true;

                    if asterisk_offset && start.is_none() {
                        start = Some(current_index);
                    }

                    if only_whitespace {
                        only_whitespace = false;
                        asterisk_offset = true;
                    }
                }
                '/' if has_asterisk => {
                    if only_whitespace {
                        asterisk_offset = false;
                    }
                    has_end = true;
                    break;
                }
                '\n' => break,
                ch => {
                    if !ch.is_whitespace() {
                        only_whitespace = false;
                        if start.is_none() {
                            start = Some(current_index);
                        }
                        end = Some(current_index + 1);
                    }
                    has_asterisk = false;
                }
            }
            current_index += ch.len_utf8();
        }

        let start = start.unwrap_or(current_index);
        let end = end.unwrap_or(current_index);

        let comment = match (has_end, starting) {
            (true, true) => Comment::Inline(token::Comment::new(&data[start..end])),
            (true, false) => Comment::MultilineEnd(token::Comment::new(&data[start..end])),
            (false, true) => Comment::MultilineStart(token::Comment::new(&data[start..end])),
            (false, false) => Comment::Multiline(token::Comment::new(&data[start..end])),
        };

        Ok((comment, current_index + 1))
    }

    fn take_cc_comment(data: &'a str) -> Result<(Self, usize), PErr<'a>> {
        let leading_slashes = crate::lexer::lex::take_while(data, |c| c == '/')?;
        let comment = (&data[leading_slashes.len()..])
            .lines()
            .next()
            .unwrap_or("");

        let trimmed = comment.trim();

        let len = leading_slashes.len() + comment.len();

        let comment = if leading_slashes.len() == 1 {
            Comment::DocComment(token::Comment::new(trimmed))
        } else {
            Comment::Comment(token::Comment::new(trimmed))
        };
        Ok((comment, len))
    }

    fn into_token(self) -> Token<'a> {
        match self {
            Self::Inline(i) => Token::InlineComment(i),
            Self::MultilineStart(m) => Token::MultilineCommentStart(m),
            Self::Multiline(m) => Token::MultilineComment(m),
            Self::MultilineEnd(m) => Token::MultilineCommentEnd(m),
            Self::DocComment(d) => Token::DocComment(d),
            Self::Comment(c) => Token::Comment(c),
        }
    }

    fn into_token_with_comment_ctx(
        self,
        lctx: &mut LCtx<'a>,
        cctx: CommentCtx<'a>,
        lenient: bool,
    ) -> Result<Token<'a>, PErr<'a>> {
        Ok(match self {
            Self::Inline(i) => {
                lctx.into_inline_comment_ctx(cctx, lenient)?;
                Token::InlineComment(i)
            }
            Self::MultilineStart(m) => {
                lctx.into_multiline_comment_ctx(Some(cctx), lenient)?;
                Token::MultilineCommentStart(m)
            }
            Self::Comment(c) => Token::Comment(c),
            Self::DocComment(c) => Token::DocComment(c),
            _ => {
                return Err(PErr::new_err(
                    0,
                    None,
                    PErrKind::BadCtx(core::mem::take(lctx)),
                ))
            }
        })
    }

    fn into_token_with_ctx(
        self,
        lctx: &mut LCtx<'a>,
        lenient: bool,
    ) -> Result<Token<'a>, PErr<'a>> {
        Ok(match self {
            Self::Inline(i) => Token::InlineComment(i),
            Self::MultilineStart(m) => {
                lctx.into_multiline_comment_ctx(None, lenient)?;
                Token::MultilineCommentStart(m)
            }
            Self::Multiline(m) => Token::MultilineComment(m),
            Self::MultilineEnd(m) => {
                lctx.from_multiline_comment_ctx(lenient)?;
                Token::MultilineCommentEnd(m)
            }
            Self::Comment(c) => Token::Comment(c),
            Self::DocComment(c) => Token::DocComment(c),
            c => unreachable!("{c:?}"),
        })
    }
}

impl<'a> UseComment<'a> for () {
    fn take_c_comment(data: &'a str, _: bool) -> Result<(Self, usize), PErr<'a>> {
        let mut current_index = 0;

        let mut has_asterisk = false;
        let mut has_end = false;

        for ch in data.chars() {
            match ch {
                '*' => has_asterisk = true,
                '/' if has_asterisk => {
                    has_end = true;
                    break;
                }
                _ => {
                    has_asterisk = false;
                }
            }
            current_index += ch.len_utf8();
        }

        if !has_end {
            return Err(PErr::new_err(0, None, PErrKind::MissingCommentEnd));
        }

        Ok(((), current_index + 1))
    }

    fn take_cc_comment(data: &'a str) -> Result<(Self, usize), PErr<'a>> {
        let len = data.lines().next().unwrap_or("").len();
        Ok(((), len + 4))
    }
}
