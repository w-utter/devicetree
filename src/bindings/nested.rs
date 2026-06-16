use super::token::{Indent, Token};
use super::lexer::{Lexer, UseComment};

//handles lexing yaml at various indents as to not skip over items which would otherwise be
//missed
pub trait NestedLexer<'a> {
    type Indented<'s>: NestedLexer<'a> where Self: 's;
    fn indented(&mut self, indent: Indent) -> Self::Indented<'_>;

    fn lexer(&mut self) -> &mut Lexer<'a>;

    fn stack_items(&self) -> (Indent, Option<Indent>);

    fn next_token(&mut self) -> Result<Option<Token<'a>>, ()>;
    fn peek_token(&mut self) -> Result<Option<&Token<'a>>, ()>;
    fn pop_saved_token(&mut self) -> Option<Token<'a>>;
    fn next_token_with_ctx<T: UseComment<'a>>(&mut self) -> Result<Option<Token<'a>>, ()>;
    fn peek_token_with_ctx<T: UseComment<'a>>(&mut self) -> Result<Option<&Token<'a>>, ()>;

    fn skip_token(&mut self) -> Result<(), ()>;

    fn erase_stored(&mut self);
}

const PRINT_TOKENS: bool = false;

impl <'a> NestedLexer<'a> for Lexer<'a> {
    type Indented<'s> = IndentedLexer<&'s mut Self> where 'a: 's;
    fn indented(&mut self, indent: Indent) -> Self::Indented<'_> {
        IndentedLexer::new(self, indent)
    }

    fn lexer(&mut self) -> &mut Lexer<'a> {
        self
    }

    fn stack_items(&self) -> (Indent, Option<Indent>) {
        (Indent::EMPTY, None)
    }

    fn next_token(&mut self) -> Result<Option<Token<'a>>, ()> {
        let t = self.next_token_()?;
        if PRINT_TOKENS {
            println!("{t:?}");
        }
        Ok(t)
    }
    fn peek_token(&mut self) -> Result<Option<&Token<'a>>, ()> {
        let p = self.peek_token_();
        if PRINT_TOKENS {
            println!("{p:?}");
        }
        p
    }
    fn pop_saved_token(&mut self) -> Option<Token<'a>> {
        self.pop_saved_token_()
    }
    fn next_token_with_ctx<U: UseComment<'a>>(&mut self) -> Result<Option<Token<'a>>, ()> {
        self.next_token_with_ctx_::<U>()
    }
    fn peek_token_with_ctx<U: UseComment<'a>>(&mut self) -> Result<Option<&Token<'a>>, ()> {
        self.peek_token_with_ctx_::<U>()
    }

    fn skip_token(&mut self) -> Result<(), ()> {
        let _ = self.next_token()?;
        self.skipped_any_token = true;
        Ok(())
    }

    fn erase_stored(&mut self) {}
}

impl <'a, 'b, T: NestedLexer<'a>> NestedLexer<'a> for IndentedLexer<&'b mut T> {
    type Indented<'s> = IndentedLexer<&'s mut Self> where Self: 's,;
    fn indented(&mut self, indent: Indent) -> Self::Indented<'_> {
        IndentedLexer::new(self, indent)
    }

    fn lexer(&mut self) -> &mut Lexer<'a> {
        self.inner.lexer()
    }

    fn stack_items(&self) -> (Indent, Option<Indent>) {
        (self.indent.clone(), self.stored_indent.as_ref().map(|i| i.clone()))
    }

    fn next_token(&mut self) -> Result<Option<Token<'a>>, ()> {
        let tok = if self.peek_token()?.is_some() {
            self.pop_saved_token()
        } else {
            None
        };
        Ok(tok)
    }

    fn peek_token(&mut self) -> Result<Option<&Token<'a>>, ()> {
        let ind = self.indent();
        Ok(match self.inner.peek_token()? {
            Some(tok) if tok.indent() > ind => Some(tok),
            _ => None,
        })
    }

    fn pop_saved_token(&mut self) -> Option<Token<'a>> {
        self.inner.pop_saved_token()
    }

    fn next_token_with_ctx<U: UseComment<'a>>(&mut self) -> Result<Option<Token<'a>>, ()> {
        Ok(if self.peek_token_with_ctx::<U>()?.is_some() {
            self.pop_saved_token()
        } else {
            None
        })
    }

    fn peek_token_with_ctx<U: UseComment<'a>>(&mut self) -> Result<Option<&Token<'a>>, ()> {
        let ind = self.indent();
        Ok(match self.inner.peek_token_with_ctx::<U>()? {
            Some(tok) if tok.indent() > ind => Some(tok),
            _ => None,
        })
    }

    fn skip_token(&mut self) -> Result<(), ()> {
        self.inner.skip_token()
    }

    fn erase_stored(&mut self) {
        self.stored_indent = None;
    }
}

impl <'a, 'b, 'c, T: NestedLexer<'a>> NestedLexer<'a> for super::noder::Noder<'a, 'b, T> {
    type Indented<'s> = super::noder::Noder<'a, 'b, T::Indented<'s>> where Self: 's;
    fn indented(&mut self, indent: Indent) -> Self::Indented<'_> {
        let indented = self.lex.indented(indent);
        super::noder::Noder {
            lex: indented,
            bump: self.bump,
            _p: core::marker::PhantomData,
        }
    }

    fn lexer(&mut self) -> &mut Lexer<'a> {
        self.lex.lexer()
    }

    fn stack_items(&self) -> (Indent, Option<Indent>) {
        self.lex.stack_items()
    }

    fn next_token(&mut self) -> Result<Option<Token<'a>>, ()> {
        self.lex.next_token()
    }
    fn peek_token(&mut self) -> Result<Option<&Token<'a>>, ()> {
        self.lex.peek_token()
    }
    fn pop_saved_token(&mut self) -> Option<Token<'a>> {
        self.lex.pop_saved_token()
    }
    fn next_token_with_ctx<U: UseComment<'a>>(&mut self) -> Result<Option<Token<'a>>, ()> {
        self.lex.next_token_with_ctx::<U>()
    }
    fn peek_token_with_ctx<U: UseComment<'a>>(&mut self) -> Result<Option<&Token<'a>>, ()> {
        self.lex.peek_token_with_ctx::<U>()
    }

    fn skip_token(&mut self) -> Result<(), ()> {
        self.lex.skip_token()
    }

    fn erase_stored(&mut self) {
        self.lex.erase_stored()
    }
}

impl <T> IndentedLexer<T> {
    pub(crate) fn new(lex: T, indent: Indent) -> Self {
        Self {
            inner: lex,
            indent,
            stored_indent: None,
        }
    }

    fn indent(&self) -> Indent {
        self.stored_indent.as_ref().unwrap_or(&self.indent).clone()
    }
}

pub struct IndentedLexer<T> {
    indent: Indent,
    stored_indent: Option<Indent>,
    inner: T,
}

#[derive(Debug)]
pub struct FlattenedLexer<'a, 'b> {
    indent: Indent,
    stored_indent: Option<Indent>,
    lex: &'b mut Lexer<'a>,
}

impl <'a, 'b> FlattenedLexer<'a, 'b> {
    fn indent(&self) -> Indent {
        self.stored_indent.as_ref().unwrap_or(&self.indent).clone()
    }

    pub fn new(lex: &'b mut Lexer<'a>, indent: Indent, stored_indent: Option<Indent>) -> Self {
        Self {
            indent,
            stored_indent,
            lex
        }
    }

    pub fn set_stored(&mut self, indent: Indent) {
        self.stored_indent = Some(indent)
    }
}

impl <'a, 'b> NestedLexer<'a> for FlattenedLexer<'a, 'b> {
    type Indented<'s> = IndentedLexer<&'s mut Self> where Self: 's,;
    fn indented(&mut self, indent: Indent) -> Self::Indented<'_> {
        IndentedLexer::new(self, indent)
    }

    fn lexer(&mut self) -> &mut Lexer<'a> {
        self.lex
    }

    fn stack_items(&self) -> (Indent, Option<Indent>) {
        (self.indent.clone(), self.stored_indent.as_ref().map(|i| i.clone()))
    }

    fn next_token(&mut self) -> Result<Option<Token<'a>>, ()> {
        let tok = if self.peek_token()?.is_some() {
            self.pop_saved_token()
        } else {
            None
        };

        Ok(tok)
    }

    //the indent is the non-item value, but the stored one is the item full one
    fn peek_token(&mut self) -> Result<Option<&Token<'a>>, ()> {
        {
            let tok = self.lex.peek_token()?;
            match (tok, self.stored_indent.as_ref()) {
                (Some(t), Some(r)) if t.indent() > *r && t.indent() != Indent::MAX => {
                    println!("skipping token: {tok:?}");
                    self.skip_token();
                    return Ok(None);
                }
                _ => (),
            }
        }
        let tok = self.lex.peek_token()?;

        let tok = match tok {
            Some(tok) => {
                let b = if let Some(stored) = self.stored_indent.as_ref() {
                    if tok.indent() == *stored || tok.indent() == Indent::MAX {
                        Some(tok)
                    } else {
                        None
                    }
                } else if tok.indent() > self.indent || (tok.indent() >= self.indent && matches!(tok, Token::ItemSpecifier(_))) {
                    let bad_item_indenting = matches!(tok, Token::ItemSpecifier(_)) && tok.indent() == self.indent;

                    if bad_item_indenting {
                        println!("FIXME: indent the items")
                    }

                    if tok.indent() != Indent::MAX && !bad_item_indenting {
                        self.stored_indent = Some(tok.indent());
                    }
                    Some(tok)
                } else {
                    None
                };
                b
            }
            None => None,
        };
        Ok(tok)
    }

    fn pop_saved_token(&mut self) -> Option<Token<'a>> {
        self.lex.pop_saved_token()
    }

    fn next_token_with_ctx<U: UseComment<'a>>(&mut self) -> Result<Option<Token<'a>>, ()> {
        Ok(if self.peek_token_with_ctx::<U>()?.is_some() {
            self.pop_saved_token()
        } else {
            None
        })
    }

    fn peek_token_with_ctx<U: UseComment<'a>>(&mut self) -> Result<Option<&Token<'a>>, ()> {
        let ind = self.indent();
        Ok(match self.lex.peek_token_with_ctx::<U>()? {
            Some(tok) if tok.indent() > ind => Some(tok),
            _ => None,
        })
    }

    fn skip_token(&mut self) -> Result<(), ()> {
        while let Some(t) = self.lex.peek_token()? {
            if t.indent() > self.indent {
                println!("{:?}, {:?}", t.indent(), self.indent);
                println!("skipping nested token: {t:?}");
                self.lex.skip_token()?;
            } else {
                break;
            }
        }
        Ok(())
    }

    fn erase_stored(&mut self) {
        self.stored_indent = None;
    }
}
