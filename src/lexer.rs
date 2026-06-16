use crate::{PErr, PErrKind};
pub(crate) use ctx::LCtx;
use crate::token::*;
use crate::comment::{Comment, UseComment};
use ctx::*;

pub struct Lexer<'a> {
    saved_token: Option<Token<'a>>,
    contents: &'a str,
    index: usize,
    ctx: LCtx<'a>,
    ignore_comment: bool,
    lenient: bool,
}

use lex::*;

impl<'a> Lexer<'a> {
    pub fn new(filename: &str, include_path: &str) {
        //let a = File::open(filename).unwrap();
    }

    pub fn from_str(str: &'a str) -> Self {
        Self {
            contents: str,
            saved_token: None,
            index: 0,
            ctx: LCtx::Empty,
            ignore_comment: true,
            lenient: false,
        }
    }

    pub fn with_comments(mut self) -> Self {
        self.ignore_comment = false;
        self
    }

    pub fn lenient(mut self) -> Self {
        self.lenient = true;
        self
    }

    /* TODO
    fn contextualize(&self, err: PErr<'a>) -> ParseError<'a> {
        todo!()
    }
    */

    pub fn pop_saved_token(&mut self) -> Option<Token<'a>> {
        core::mem::take(&mut self.saved_token)
    }

    pub fn peek_token(&mut self) -> Result<Option<&Token<'a>>, PErr<'a>> {
        if self.saved_token.is_none() {
            self.saved_token = self.next_token()?;
        }

        Ok(self.saved_token.as_ref())
    }

    pub fn expect_token(&mut self, token: Token<'a>) -> Result<(), PErr<'a>> {
        match self.next_token()?{
            Some(t) if t == token => {
                Ok(())
            }
            o => Err(PErr::new_err(0, Some(token), PErrKind::UnexpectedChar(' ')))
        }
    }

    pub fn next_token_with_ctx<T: UseComment<'a>>(
        &mut self,
    ) -> Result<Option<Token<'a>>, PErr<'a>> {
        if let Some(t) = core::mem::take(&mut self.saved_token) {
            return Ok(Some(t));
        }

        if self.index >= self.contents.len() {
            return Ok(None);
        }

        match &mut self.ctx {
            LCtx::Empty => {
                let token = match self.contents[self.index..].chars().next() {
                    Some('/') => {
                        match take_slashed(&self.contents[self.index + 1..])? {
                            ("", EndChar::ForwardSlash) => {
                                //comment!
                                let (comment, len) =
                                    T::take_cc_comment(&self.contents[self.index + 2..])?;

                                self.index += "//".len() + len;

                                if !T::USE_COMMENT {
                                    return self.next_token_with_ctx::<T>();
                                }

                                comment.into_token_with_ctx(&mut self.ctx, self.lenient)?
                            }
                            ("delete-node", EndChar::ForwardSlash) => {
                                let mut kind = None;
                                let (doc, len) = take_deletenode::<T>(
                                    &self.contents[self.index + 1 + "delete-node".len() + 1..],
                                    &mut kind,
                                )?;

                                self.index += "/delete-node/".len() + len;

                                match doc {
                                    NameReferenceNodePathOrComment::Name(n) => {
                                        Token::DeleteNode(DeleteNode::NodeName(n))
                                    }
                                    NameReferenceNodePathOrComment::Reference(r) => {
                                        Token::DeleteNode(DeleteNode::Reference(r))
                                    }
                                    NameReferenceNodePathOrComment::NodePath(p) => {
                                        Token::DeleteNode(DeleteNode::NodePath(p))
                                    }
                                    NameReferenceNodePathOrComment::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            return self.next_token_with_ctx::<T>();
                                        }
                                        c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                    }
                                }
                            }
                            ("include", EndChar::ForwardSlash) => {
                                let (poc, len) = take_include_path::<T>(
                                    &self.contents[self.index + "/include/".len()..],
                                    IncludeKind::Slash,
                                )?;

                                self.index += "/include/".len() + len;

                                match poc {
                                    IncludeOrComment::Include(i) => Token::Include(i),
                                    IncludeOrComment::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            self.ctx.into_inline_comment_ctx(
                                                CommentCtx::Include(IncludeCtx::Slash),
                                                self.lenient,
                                            )?;
                                            return self.next_token_with_ctx::<T>();
                                        }
                                        c.into_token_with_comment_ctx(
                                            &mut self.ctx,
                                            CommentCtx::Include(IncludeCtx::Slash),
                                            self.lenient,
                                        )?
                                    }
                                }
                            }
                            ("dts-v1", EndChar::ForwardSlash) => {
                                self.index += "/dts-v1/".len();
                                Token::DtsV1
                            }
                            ("memreserve", EndChar::ForwardSlash) => {
                                let mut addr = MemreserveCtx::Empty;
                                let (moc, len) = take_memreserve::<T>(
                                    &self.contents[self.index + "memreserve".len() + 2..],
                                    &mut addr,
                                )?;
                                self.index += "/memreserve/".len() + len;

                                match moc {
                                    MemReserveOrComment::MemReserve(m) => Token::MemReserve(m),
                                    MemReserveOrComment::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            self.ctx.into_inline_comment_ctx(
                                                CommentCtx::Memreserve(addr),
                                                self.lenient,
                                            )?;
                                            return self.next_token_with_ctx::<T>();
                                        }
                                        c.into_token_with_comment_ctx(
                                            &mut self.ctx,
                                            CommentCtx::Memreserve(addr),
                                            self.lenient,
                                        )?
                                    }
                                }
                            }
                            ("plugin", EndChar::ForwardSlash) => {
                                self.index += "/plugin/".len();
                                Token::Plugin
                            }
                            ("omit-if-no-ref", EndChar::ForwardSlash) => {
                                self.index += "/omit-if-no-ref/".len();
                                Token::OmitIfNoRef
                            }
                            (str, EndChar::ForwardSlash) => {
                                let delim = str.trim();

                                if delim.len() != 0 {
                                    return Err(PErr::new_err(
                                        1,
                                        None,
                                        PErrKind::UnknownDelimiter(delim),
                                    ));
                                }

                                let (comment, len, kind) = T::take_comment_with_kind(
                                    &self.contents[self.index + 1 + str.len() + 1..],
                                )?;

                                if !matches!(kind, CommentKind::C) {
                                    return Err(PErr::new_err(
                                        1 + str.len() + 1,
                                        None,
                                        PErrKind::BadCommentPlace,
                                    ));
                                }

                                self.index += 1 + str.len() + 1 + len;

                                if !T::USE_COMMENT {
                                    self.ctx.into_inline_comment_ctx(
                                        CommentCtx::Node(None, None),
                                        self.lenient,
                                    )?;
                                    return self.next_token_with_ctx::<T>();
                                }

                                comment.into_token_with_comment_ctx(
                                    &mut self.ctx,
                                    CommentCtx::Node(None, None),
                                    self.lenient,
                                )?
                            }
                            (name, EndChar::Bracket) => {
                                let trimmed = name.trim();

                                if trimmed != "" {
                                    return Err(PErr::new_err(
                                        1,
                                        None,
                                        PErrKind::NamedRootNode(trimmed),
                                    ));
                                }

                                self.ctx.push_subnode(self.lenient)?;
                                self.index += name.len() + 1;
                                Token::RootNode
                            }
                            ("", EndChar::Asterisk) => {
                                //multiline comment!

                                let (comment, len) =
                                    T::take_c_comment(&self.contents[self.index + 2..], true)?;

                                self.index += "/*".len() + len;

                                if !T::USE_COMMENT {
                                    return self.next_token_with_ctx::<T>();
                                }

                                comment.into_token_with_ctx(&mut self.ctx, self.lenient)?
                            }

                            (delim, _) => {
                                return Err(PErr::new_err(
                                    0,
                                    None,
                                    PErrKind::UnknownDelimiter(delim),
                                ))
                            }
                        }
                    }
                    Some('&') => {
                        let mut node_path = RefPathCtx::Empty;
                        let (roc, len, push) = take_reference_path::<T>(
                            &self.contents[self.index + 1..],
                            &mut node_path,
                        )?;

                        if push {
                            self.ctx.push_subnode(self.lenient)?;
                        }

                        self.index += len + 1;

                        match roc {
                            ReferenceNodePathOrComment::Reference(r) => {
                                let node_name = r.refr;
                                Token::NodeRef(NodeRef::new(node_name))
                            }
                            ReferenceNodePathOrComment::NodePath(p) => Token::NodePath(p),
                            ReferenceNodePathOrComment::Comment(c) => {
                                if !T::USE_COMMENT {
                                    self.ctx.into_inline_comment_ctx(
                                        CommentCtx::Reference(RefCtx::NodePath(node_path)),
                                        self.lenient,
                                    )?;
                                    return self.next_token_with_ctx::<T>();
                                }
                                c.into_token_with_comment_ctx(
                                    &mut self.ctx,
                                    CommentCtx::Reference(RefCtx::NodePath(node_path)),
                                    self.lenient,
                                )?
                            }
                        }
                    }
                    Some('#') => {
                        let mut dir_ctx = DirectiveCtx::new();
                        let (doc, len) = take_directive_property::<T>(
                            &self.contents[self.index..],
                            &mut dir_ctx,
                        )?;
                        self.index += len;

                        match doc {
                            IncludeLineDirectivePropertyOrComment::LineDirective(l) => Token::LineDirective(l),
                            IncludeLineDirectivePropertyOrComment::Property(p) => Token::Property(p),
                            IncludeLineDirectivePropertyOrComment::Comment(c) => {
                                if !T::USE_COMMENT {
                                    self.ctx.into_inline_comment_ctx(
                                        CommentCtx::Directive(dir_ctx),
                                        self.lenient,
                                    )?;
                                    return self.next_token_with_ctx::<T>();
                                }
                                c.into_token_with_comment_ctx(
                                    &mut self.ctx,
                                    CommentCtx::Directive(dir_ctx),
                                    self.lenient,
                                )?
                            }
                            IncludeLineDirectivePropertyOrComment::Include(i) => Token::Include(i),
                        }
                    }
                    Some('}') => {
                        if self.lenient {
                            self.index += 1;
                            Token::CurlyBraceR
                        } else {
                            return Err(PErr::new_err(0, None, PErrKind::UnexpectedChar('}')));
                        }
                    }
                    Some(';') => {
                        self.index += 1;
                        Token::Semicolon
                    }
                    Some(ch) if ch.is_whitespace() => {
                        let whitespace_len = take_whitespace(&self.contents[self.index + 1..]);
                        self.index += whitespace_len + 1;
                        return self.next_token_with_ctx::<T>();
                    }
                    Some(ch) => {
                        let mut uncertain = None;
                        let mut memaddr = None;

                        let (sop, len) = take_subnode_or_prop::<T>(
                            &self.contents[self.index..],
                            &mut uncertain,
                            &mut memaddr,
                        )?;

                        self.index += len;

                        match sop {
                            SubnodePropertyLabelOrComment::Subnode(n) => {
                                self.ctx.push_subnode(self.lenient)?;
                                Token::Subnode(n)
                            }
                            SubnodePropertyLabelOrComment::Property(p) => {
                                if p.values {
                                    self.ctx.push_property(self.lenient)?;
                                }
                                Token::Property(p)
                            }
                            SubnodePropertyLabelOrComment::Label(l) => Token::Label(l),
                            SubnodePropertyLabelOrComment::Comment(c) => {
                                if !T::USE_COMMENT {
                                    self.ctx.into_inline_comment_ctx(
                                        CommentCtx::NodeLabelOrProperty(uncertain, memaddr),
                                        self.lenient,
                                    )?;
                                    return self.next_token_with_ctx::<T>();
                                }
                                c.into_token_with_comment_ctx(
                                    &mut self.ctx,
                                    CommentCtx::NodeLabelOrProperty(uncertain, memaddr),
                                    self.lenient,
                                )?
                            }
                        }
                    }
                    None => return Err(PErr::new_err(0, None, PErrKind::MissingData)),
                };
                Ok(Some(token))
            }
            LCtx::Root | LCtx::Subnode(_) => {
                let token = match self.contents[self.index..].chars().next() {
                    Some('{') => {
                        self.index += 1;
                        Token::CurlyBraceL
                    }
                    Some('=') => {
                        //NOTE: this should only happen if theres an include directive followed by
                        // properties, eg: `/include/ "path" = <>` or /incbin/ ("path") = `<>`
                        self.index += 1;
                        self.ctx.push_property(self.lenient)?;
                        Token::Equals
                    }
                    Some('}') => {
                        self.ctx.pop_subnode(self.lenient)?;
                        self.index += 1;
                        Token::CurlyBraceR
                    }
                    Some('&') => {
                        let mut node_path = RefPathCtx::Empty;
                        let (roc, len, push) = take_reference_path::<T>(
                            &self.contents[self.index + 1..],
                            &mut node_path,
                        )?;

                        if push {
                            self.ctx.push_subnode(self.lenient)?;
                        }

                        self.index += len + 1;

                        match roc {
                            ReferenceNodePathOrComment::Reference(r) => {
                                let node_name = r.refr;
                                Token::NodeRef(NodeRef::new(node_name))
                            }
                            ReferenceNodePathOrComment::NodePath(p) => Token::NodePath(p),
                            ReferenceNodePathOrComment::Comment(c) => {
                                if !T::USE_COMMENT {
                                    self.ctx.into_inline_comment_ctx(
                                        CommentCtx::Reference(RefCtx::NodePath(node_path)),
                                        self.lenient,
                                    )?;
                                    return self.next_token_with_ctx::<T>();
                                }
                                c.into_token_with_comment_ctx(
                                    &mut self.ctx,
                                    CommentCtx::Reference(RefCtx::NodePath(node_path)),
                                    self.lenient,
                                )?
                            }
                        }
                    }
                    Some(';') => {
                        self.index += 1;
                        Token::Semicolon
                    }
                    Some(ch) if ch.is_whitespace() => {
                        let whitespace_len = take_whitespace(&self.contents[self.index + 1..]);
                        self.index += whitespace_len + 1;
                        return self.next_token_with_ctx::<T>();
                    }
                    Some('#') => {
                        let mut dctx = DirectiveCtx::new();
                        let (dpc, len) = take_directive_property::<T>(
                            &self.contents[self.index..],
                            &mut dctx,
                        )?;

                        self.index += len;
                        match dpc {
                            IncludeLineDirectivePropertyOrComment::Include(i) => Token::Include(i),
                            IncludeLineDirectivePropertyOrComment::LineDirective(l) => Token::LineDirective(l),
                            IncludeLineDirectivePropertyOrComment::Property(p) => Token::Property(p),
                            IncludeLineDirectivePropertyOrComment::Comment(c) => {
                                if !T::USE_COMMENT {
                                    self.ctx.into_inline_comment_ctx(
                                        CommentCtx::Directive(dctx),
                                        self.lenient,
                                    )?;
                                    return self.next_token_with_ctx::<T>();
                                }
                                c.into_token_with_comment_ctx(
                                    &mut self.ctx,
                                    CommentCtx::Directive(dctx),
                                    self.lenient,
                                )?
                            }
                        }
                    }
                    Some('/') => {
                        let got = take_slashed(&self.contents[self.index + 1..])?;

                        match got {
                            ("delete-node", EndChar::ForwardSlash) => {
                                let mut kind = None;
                                let (doc, len) = take_deletenode::<T>(
                                    &self.contents[self.index + "/delete-node/".len()..],
                                    &mut kind,
                                )?;
                                self.index += "/delete-node/".len() + len;

                                match doc {
                                    NameReferenceNodePathOrComment::Name(n) => {
                                        Token::DeleteNode(DeleteNode::NodeName(n))
                                    }
                                    NameReferenceNodePathOrComment::Reference(r) => {
                                        Token::DeleteNode(DeleteNode::Reference(r))
                                    }
                                    NameReferenceNodePathOrComment::NodePath(p) => {
                                        Token::DeleteNode(DeleteNode::NodePath(p))
                                    }
                                    NameReferenceNodePathOrComment::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            self.ctx.into_inline_comment_ctx(
                                                CommentCtx::DeleteNode(kind),
                                                self.lenient,
                                            )?;
                                            return self.next_token_with_ctx::<T>();
                                        }
                                        c.into_token_with_comment_ctx(
                                            &mut self.ctx,
                                            CommentCtx::DeleteNode(kind),
                                            self.lenient,
                                        )?
                                    }
                                }
                            }
                            ("delete-property", EndChar::ForwardSlash) => {
                                let (doc, len) = take_deleteproperty::<T>(
                                    &self.contents[self.index + "/delete-property/".len()..],
                                )?;
                                self.index += "/delete-property/".len() + len;

                                match doc {
                                    NameOrComment::Name(n) => {
                                        Token::DeleteProperty(n)
                                    }
                                    NameOrComment::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            self.ctx.into_inline_comment_ctx(
                                                CommentCtx::DeleteProperty,
                                                self.lenient,
                                            )?;
                                            return self.next_token_with_ctx::<T>();
                                        }
                                        c.into_token_with_comment_ctx(
                                            &mut self.ctx,
                                            CommentCtx::DeleteProperty,
                                            self.lenient,
                                        )?
                                    }
                                }
                            }
                            ("omit-if-no-ref", EndChar::ForwardSlash) => {
                                self.index += 1 + "omit-if-no-ref".len() + 1;
                                Token::OmitIfNoRef
                            }
                            ("", EndChar::ForwardSlash) => {
                                let (comment, len) =
                                    T::take_cc_comment(&self.contents[self.index + "//".len()..])?;
                                self.index += "//".len() + len;

                                if !T::USE_COMMENT {
                                    return self.next_token_with_ctx::<T>();
                                }
                                comment.into_token_with_ctx(&mut self.ctx, self.lenient)?
                            }
                            ("", EndChar::Asterisk) => {
                                let (comment, len) = T::take_c_comment(
                                    &self.contents[self.index + "/*".len()..],
                                    true,
                                )?;
                                self.index += "/*".len() + len;

                                if !T::USE_COMMENT {
                                    return self.next_token_with_ctx::<T>();
                                }
                                comment.into_token_with_ctx(&mut self.ctx, self.lenient)?
                            }
                            ("include", EndChar::ForwardSlash) => {
                                let (poc, len) = take_include_path::<T>(
                                    &self.contents[self.index + "/include/".len()..],
                                    IncludeKind::Slash,
                                )?;

                                self.index += "/include/".len() + len;

                                match poc {
                                    IncludeOrComment::Include(i) => Token::Include(i),
                                    IncludeOrComment::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            self.ctx.into_inline_comment_ctx(
                                                CommentCtx::Include(IncludeCtx::Slash),
                                                self.lenient,
                                            )?;
                                            return self.next_token_with_ctx::<T>();
                                        }
                                        c.into_token_with_comment_ctx(
                                            &mut self.ctx,
                                            CommentCtx::Include(IncludeCtx::Slash),
                                            self.lenient,
                                        )?
                                    }
                                }
                            }
                            ("incbin", EndChar::ForwardSlash) => {
                                let mut ib_ctx = IncbinCtx::Paren(false);

                                let (ioc, len) = take_incbin::<T>(
                                    &self.contents[self.index + "/incbin/".len()..],
                                    &mut ib_ctx,
                                )?;

                                self.index += "/incbin/".len() + len;

                                match ioc {
                                    IncBinOrComment::IncBin(i) => Token::IncBin(i),
                                    IncBinOrComment::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            self.ctx.into_inline_comment_ctx(
                                                CommentCtx::IncBin(ib_ctx),
                                                self.lenient,
                                            )?;
                                            return self.next_token_with_ctx::<T>();
                                        }
                                        c.into_token_with_comment_ctx(
                                            &mut self.ctx,
                                            CommentCtx::IncBin(ib_ctx),
                                            self.lenient,
                                        )?
                                    }
                                }
                            }
                            (delim, _) => {
                                return Err(PErr::new_err(
                                    0,
                                    None,
                                    PErrKind::UnknownDelimiter(delim),
                                ))
                            }
                        }
                    }
                    Some(_) => {
                        let mut uncertain = None;
                        let mut saved_memaddr = None;

                        let (spl, len) = take_subnode_or_prop::<T>(
                            &self.contents[self.index..],
                            &mut uncertain,
                            &mut saved_memaddr,
                        )?;

                        self.index += len;

                        match spl {
                            SubnodePropertyLabelOrComment::Label(label) => Token::Label(label),
                            SubnodePropertyLabelOrComment::Subnode(node) => {
                                self.ctx.push_subnode(self.lenient)?;
                                Token::Subnode(node)
                            }
                            SubnodePropertyLabelOrComment::Property(prop) => {
                                if prop.values {
                                    self.ctx.push_property(self.lenient)?;
                                }
                                Token::Property(prop)
                            }
                            SubnodePropertyLabelOrComment::Comment(comment) => {
                                if !T::USE_COMMENT {
                                    self.ctx.into_inline_comment_ctx(
                                        CommentCtx::NodeLabelOrProperty(uncertain, saved_memaddr),
                                        self.lenient,
                                    )?;
                                    return self.next_token_with_ctx::<T>();
                                }
                                comment.into_token_with_comment_ctx(
                                    &mut self.ctx,
                                    CommentCtx::NodeLabelOrProperty(uncertain, saved_memaddr),
                                    self.lenient,
                                )?
                            }
                        }
                    }
                    _ => return Err(PErr::new_err(0, None, PErrKind::MissingData)),
                };
                Ok(Some(token))
            }
            LCtx::Property(depth) => {
                let token = match self.contents[self.index..].chars().next() {
                    Some(';') => {
                        self.ctx.pop_property(self.lenient)?;
                        self.index += 1;
                        Token::Semicolon
                    }
                    Some('"') => {
                        let str = take_string(&self.contents[self.index + 1..])?;

                        self.index += 1 + str.len() + 1;
                        Token::PropertyValue(PropertyValue::String(str))
                    }
                    Some('<') => {
                        self.index += 1;
                        self.ctx.push_property_value(
                            ValueKind::AngleBracket { paren_depth: 0 },
                            self.lenient,
                        )?;
                        Token::AngleBracketL
                    }
                    Some('[') => {
                        self.index += 1;
                        self.ctx.push_property_value(
                            ValueKind::Bracket { size_hint: None },
                            self.lenient,
                        )?;
                        Token::BracketL
                    }
                    Some('=') => {
                        self.index += 1;
                        Token::Equals
                    }
                    Some(ch) if ch.is_whitespace() => {
                        let whitespace_len = take_whitespace(&self.contents[self.index + 1..]);
                        self.index += whitespace_len + 1;
                        return self.next_token_with_ctx::<T>();
                    }
                    Some(',') => {
                        self.index += 1;
                        Token::Comma
                    }
                    Some('&') => {
                        let mut node_path = RefPathCtx::Empty;

                        let (roc, len, push) = take_reference_path::<T>(
                            &self.contents[self.index + 1..],
                            &mut node_path,
                        )?;

                        if push {
                            self.ctx.push_subnode(self.lenient)?;
                        }

                        self.index += len + 1;

                        match roc {
                            ReferenceNodePathOrComment::Reference(r) => {
                                let node_name = r.refr;
                                Token::NodeRef(NodeRef::new(node_name))
                            }
                            ReferenceNodePathOrComment::NodePath(p) => Token::NodePath(p),
                            ReferenceNodePathOrComment::Comment(c) => {
                                if !T::USE_COMMENT {
                                    self.ctx.into_inline_comment_ctx(
                                        CommentCtx::Reference(RefCtx::NodePath(node_path)),
                                        self.lenient,
                                    )?;
                                    return self.next_token_with_ctx::<T>();
                                }

                                c.into_token_with_comment_ctx(
                                    &mut self.ctx,
                                    CommentCtx::Reference(RefCtx::NodePath(node_path)),
                                    self.lenient,
                                )?
                            }
                        }
                    }
                    Some('/') => {
                        if self.contents.len() > self.index + "/incbin/".len()
                            && &self.contents[self.index..self.index + "/incbin/".len()]
                                == "/incbin/"
                        {
                            let mut ib_ctx = IncbinCtx::new();

                            let (ioc, len) = take_incbin::<T>(
                                &self.contents[self.index + "/incbin/".len()..],
                                &mut ib_ctx,
                            )?;
                            self.index += "/incbin/".len() + len;

                            match ioc {
                                IncBinOrComment::IncBin(i) => Token::IncBin(i),
                                IncBinOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        self.ctx.into_inline_comment_ctx(
                                            CommentCtx::IncBin(ib_ctx),
                                            self.lenient,
                                        )?;
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_comment_ctx(
                                        &mut self.ctx,
                                        CommentCtx::IncBin(ib_ctx),
                                        self.lenient,
                                    )?
                                }
                            }
                        } else if self.contents.len() > self.index + "/include/".len()
                            && &self.contents[self.index..self.index + "/include/".len()]
                                == "/include/"
                        {
                            let (poc, len) = take_include_path::<T>(
                                &self.contents[self.index + "/include/".len()..],
                                IncludeKind::Slash,
                            )?;

                            self.index += "/include/".len() + len;

                            match poc {
                                IncludeOrComment::Include(i) => Token::Include(i),
                                IncludeOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        self.ctx.into_inline_comment_ctx(
                                            CommentCtx::Include(IncludeCtx::Slash),
                                            self.lenient,
                                        )?;
                                        return self.next_token_with_ctx::<T>();
                                    }

                                    c.into_token_with_comment_ctx(
                                        &mut self.ctx,
                                        CommentCtx::Include(IncludeCtx::Slash),
                                        self.lenient,
                                    )?
                                }
                            }
                        } else if self.contents.len() > self.index + "/bits/".len()
                            && &self.contents[self.index..self.index + "/bits/".len()] == "/bits/"
                        {
                            let (boc, len) =
                                take_bits::<T>(&self.contents[self.index + "/bits/".len()..])?;
                            self.index += "/bits/".len() + len;
                            match boc {
                                BitsOrComment::Bits(b) => Token::Bits(b),
                                BitsOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        self.ctx.into_inline_comment_ctx(
                                            CommentCtx::Bits,
                                            self.lenient,
                                        )?;
                                        return self.next_token_with_ctx::<T>();
                                    }

                                    c.into_token_with_comment_ctx(
                                        &mut self.ctx,
                                        CommentCtx::Bits,
                                        self.lenient,
                                    )?
                                }
                            }
                        } else {
                            let (comment, len) = T::take_comment(&self.contents[self.index + 1..])?;

                            self.index += 1 + len;

                            if !T::USE_COMMENT {
                                return self.next_token_with_ctx::<T>();
                            }
                            comment.into_token_with_ctx(&mut self.ctx, self.lenient)?
                        }
                    }
                    Some(_) => {
                        let (label, len) = take_label(&self.contents[self.index..])?;
                        self.index += len;
                        Token::Label(label)
                    }
                    _ => return Err(PErr::new_err(0, None, PErrKind::MissingData)),
                };
                Ok(Some(token))
            }
            LCtx::PropertyValue(depth, ValueKind::AngleBracket { paren_depth }) => {
                self.index += take_whitespace(&self.contents[self.index..]);
                if *paren_depth > 0 {
                    if let Some(res) = maybe_take_op::<T>(&self.contents[self.index..]) {
                        match res {
                            OperandOrComment::Op(op) => {
                                self.index += op.size();
                                return Ok(Some(Token::Operand(op)));
                            }
                            OperandOrComment::Comment(comment, len) => {
                                self.index += len;
                                if !T::USE_COMMENT {
                                    return self.next_token_with_ctx::<T>();
                                }
                                let token =
                                    comment.into_token_with_ctx(&mut self.ctx, self.lenient)?;
                                return Ok(Some(token));
                            }
                        }
                    }
                }

                let token = match self.contents[self.index..].chars().next() {
                    Some(')') => {
                        if let Some(dec) = paren_depth.checked_sub(1) {
                            *paren_depth = dec;
                            self.index += 1;
                            Token::ParenthesisR
                        } else {
                            //uh oh uneven amt of parenthesis
                            return Err(PErr::new_err(
                                0,
                                None,
                                PErrKind::BadCtx(core::mem::take(&mut self.ctx)),
                            ));
                        }
                    }
                    Some('/') => {
                        if self.contents.len() > self.index + "/incbin/".len()
                            && &self.contents[self.index..self.index + "/incbin/".len()]
                                == "/incbin/"
                        {
                            let mut ib_ctx = IncbinCtx::new();

                            let (ioc, len) = take_incbin::<T>(
                                &self.contents[self.index + "/incbin/".len()..],
                                &mut ib_ctx,
                            )?;

                            self.index += "/incbin/".len() + len;

                            match ioc {
                                IncBinOrComment::IncBin(i) => Token::IncBin(i),
                                IncBinOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        self.ctx.into_inline_comment_ctx(
                                            CommentCtx::IncBin(ib_ctx),
                                            self.lenient,
                                        )?;
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_comment_ctx(
                                        &mut self.ctx,
                                        CommentCtx::IncBin(ib_ctx),
                                        self.lenient,
                                    )?
                                }
                            }
                        } else if self.contents.len() > self.index + "/include/".len()
                            && &self.contents[self.index..self.index + "/include/".len()]
                                == "/include/"
                        {
                            let (poc, len) = take_include_path::<T>(
                                &self.contents[self.index + "/include/".len()..],
                                IncludeKind::Slash,
                            )?;

                            self.index += "/include/".len() + len;

                            match poc {
                                IncludeOrComment::Include(i) => Token::Include(i),
                                IncludeOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        self.ctx.into_inline_comment_ctx(
                                            CommentCtx::Include(IncludeCtx::Slash),
                                            self.lenient,
                                        )?;
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_comment_ctx(
                                        &mut self.ctx,
                                        CommentCtx::Include(IncludeCtx::Slash),
                                        self.lenient,
                                    )?
                                }
                            }
                        } else {
                            let (comment, len) = T::take_comment(&self.contents[self.index + 1..])?;

                            self.index += 1 + len;
                            if !T::USE_COMMENT {
                                return self.next_token_with_ctx::<T>();
                            }

                            comment.into_token_with_ctx(&mut self.ctx, self.lenient)?
                        }
                    }
                    Some('(') => {
                        *paren_depth += 1;
                        self.index += 1;
                        Token::ParenthesisL
                    }
                    Some('\'') => {
                        let lit = take_char_literal(&self.contents[self.index + 1..])?;
                        self.index += 1 + lit.len() + 1;
                        Token::PropertyValue(PropertyValue::Char(lit))
                    }
                    Some('>') => {
                        self.ctx.pop_property_value(self.lenient)?;
                        self.index += 1;
                        Token::AngleBracketR
                    }
                    Some(_) => {
                        let mut stored = None;
                        let mut kind = LPVKind::Unknown;

                        let (res, len) = take_label_phandle_path_literal::<T>(
                            &self.contents[self.index..],
                            *paren_depth > 0,
                            &mut stored,
                            &mut kind,
                        )?;
                        self.index += len;
                        match res {
                            LabelPhandleValue::Label(l) => Token::Label(l),
                            LabelPhandleValue::PHandle(p) => {
                                Token::PropertyValue(PropertyValue::PHandle(p))
                            }
                            LabelPhandleValue::NodePath(p) => {
                                Token::PropertyValue(PropertyValue::NodePath(p))
                            }
                            LabelPhandleValue::Literal(l) => {
                                Token::PropertyValue(PropertyValue::Int(l))
                            }
                            LabelPhandleValue::Comment(c) => {
                                if !T::USE_COMMENT {
                                    self.ctx.into_inline_comment_ctx(
                                        CommentCtx::LabelPhandleValuePath(stored, kind),
                                        self.lenient,
                                    )?;
                                    return self.next_token_with_ctx::<T>();
                                }

                                c.into_token_with_comment_ctx(
                                    &mut self.ctx,
                                    CommentCtx::LabelPhandleValuePath(stored, kind),
                                    self.lenient,
                                )?
                            }
                        }
                    }
                    None => return Err(PErr::new_err(0, None, PErrKind::MissingData)),
                };
                Ok(Some(token))
            }
            LCtx::PropertyValue(depth, ValueKind::Bracket { size_hint }) => {
                //if the bytes are smushed together, we need to check through that entire thing
                //anyway to see if its a label or not, so this allows to save a
                //previously parsed value without having to iterate through it
                //each time
                let token = if let Some((known_bytes_left, end_idx)) = size_hint.as_mut() {
                    let idx = *end_idx - *known_bytes_left;
                    let byte = &self.contents[idx..idx + 2];

                    *known_bytes_left -= 2;

                    if *known_bytes_left == 0 {
                        *size_hint = None;
                    }

                    Token::PropertyValue(PropertyValue::Byte(byte))
                } else {
                    self.index += take_whitespace(&self.contents[self.index..]);

                    match self.contents[self.index..].chars().next() {
                        Some(']') => {
                            self.ctx.pop_property_value(self.lenient)?;
                            self.index += 1;
                            Token::BracketR
                        }
                        Some('/') => {
                            if self.contents.len() > self.index + "/incbin/".len()
                                && &self.contents[self.index..self.index + "/incbin/".len()]
                                    == "/incbin/"
                            {
                                let mut ib_ctx = IncbinCtx::new();

                                let (ioc, len) = take_incbin::<T>(
                                    &self.contents[self.index + "/incbin/".len()..],
                                    &mut ib_ctx,
                                )?;

                                self.index += "/incbin/".len() + len;

                                match ioc {
                                    IncBinOrComment::IncBin(i) => Token::IncBin(i),
                                    IncBinOrComment::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            self.ctx.into_inline_comment_ctx(
                                                CommentCtx::IncBin(ib_ctx),
                                                self.lenient,
                                            )?;
                                            return self.next_token_with_ctx::<T>();
                                        }

                                        c.into_token_with_comment_ctx(
                                            &mut self.ctx,
                                            CommentCtx::IncBin(ib_ctx),
                                            self.lenient,
                                        )?
                                    }
                                }
                            } else if self.contents.len() > self.index + "/include/".len()
                                && &self.contents[self.index..self.index + "/include/".len()]
                                    == "/include/"
                            {
                                let (poc, len) = take_include_path::<T>(
                                    &self.contents[self.index + "/include/".len()..],
                                    IncludeKind::Slash,
                                )?;
                                self.index += "/include/".len() + len;

                                match poc {
                                    IncludeOrComment::Include(i) => Token::Include(i),
                                    IncludeOrComment::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            self.ctx.into_inline_comment_ctx(
                                                CommentCtx::Include(IncludeCtx::Slash),
                                                self.lenient,
                                            )?;
                                            return self.next_token_with_ctx::<T>();
                                        }

                                        c.into_token_with_comment_ctx(
                                            &mut self.ctx,
                                            CommentCtx::Include(IncludeCtx::Slash),
                                            self.lenient,
                                        )?
                                    }
                                }
                            } else {
                                let (bol, len) = take_byte_or_label::<T>(
                                    &self.contents[self.index..],
                                    size_hint,
                                    self.index,
                                )?;

                                self.index += len;

                                match bol {
                                    ByteOrLabel::Byte(b) => {
                                        Token::PropertyValue(PropertyValue::Byte(b))
                                    }
                                    ByteOrLabel::Label(l) => Token::Label(l),
                                    ByteOrLabel::Comment(c) => {
                                        if !T::USE_COMMENT {
                                            return self.next_token_with_ctx::<T>();
                                        }

                                        c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                    }
                                }
                            }
                        }
                        Some(_) => {
                            let (bol, len) = take_byte_or_label::<T>(
                                &self.contents[self.index..],
                                size_hint,
                                self.index,
                            )?;

                            self.index += len;

                            match bol {
                                ByteOrLabel::Byte(b) => Token::PropertyValue(PropertyValue::Byte(b)),
                                ByteOrLabel::Label(l) => Token::Label(l),
                                ByteOrLabel::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        return self.next_token_with_ctx::<T>();
                                    }

                                    c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                }
                            }
                        }
                        _ => return Err(PErr::new_err(0, None, PErrKind::MissingData)),
                    }
                };

                Ok(Some(token))
            }
            LCtx::MultilineComment { .. } => {
                let (comment, len) = T::take_c_comment(&self.contents[self.index..], false)?;
                self.index += len;

                if !T::USE_COMMENT {
                    return self.next_token_with_ctx::<T>();
                }
                Ok(Some(
                    comment.into_token_with_ctx(&mut self.ctx, self.lenient)?,
                ))
            }
            LCtx::InlineComment { cctx, .. } => match cctx {
                CommentCtx::Include(inc_ctx) => {
                    let token = match inc_ctx {
                        IncludeCtx::C(true) | IncludeCtx::Slash => {
                            let kind = match inc_ctx {
                                IncludeCtx::C(_) => IncludeKind::C,
                                IncludeCtx::Slash => IncludeKind::Slash,
                            };

                            let (ioc, len) = take_include_path::<T>(
                                &self.contents[self.index..],
                                kind,
                            )?;
                            self.index += len;

                            match ioc {
                                IncludeOrComment::Include(i) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::Include(i)
                                }
                                IncludeOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                }
                            }
                        }
                        IncludeCtx::C(post) => {
                            let (ioc, len) =
                                take_include::<T>(&self.contents[self.index..], post)?;
                            self.index += len;

                            match ioc {
                                IncludeOrComment::Include(i) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::Include(i)
                                }
                                IncludeOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                }
                            }
                        }
                    };
                    Ok(Some(token))
                }
                CommentCtx::Memreserve(ctx) => {
                    let token = match ctx {
                        MemreserveCtx::Include => {
                            let (ioc, len) = take_include_path::<T>(
                                &self.contents[self.index..],
                                IncludeKind::Slash,
                            )?;
                            self.index += len;

                            match ioc {
                                IncludeOrComment::Include(i) => {
                                    Token::MemReserve(MemReserve::new_include(i))
                                }
                                IncludeOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                }
                            }
                        }
                        MemreserveCtx::Incbin(ib_ctx) => {
                            let (ioc, len) =
                                take_incbin::<T>(&self.contents[self.index..], ib_ctx)?;
                            self.index += len;

                            match ioc {
                                IncBinOrComment::IncBin(i) => {
                                    Token::MemReserve(MemReserve::new_incbin(i))
                                }
                                IncBinOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                }
                            }
                        }
                        mrsctx => {
                            let (moc, len) =
                                take_memreserve::<T>(&self.contents[self.index..], mrsctx)?;
                            self.index += len;
                            match moc {
                                MemReserveOrComment::MemReserve(m) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::MemReserve(m)
                                }
                                MemReserveOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                }
                            }
                        }
                    };
                    Ok(Some(token))
                }
                CommentCtx::DeleteProperty => {
                    let (doc, len) =
                        take_deleteproperty::<T>(&self.contents[self.index..])?;
                    self.index += len;
                    let token = match doc {
                        NameOrComment::Name(p) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::DeleteProperty(p)
                        }
                        NameOrComment::Comment(c) => {
                            if !T::USE_COMMENT {
                                return self.next_token_with_ctx::<T>();
                            }
                            c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                        }
                    };
                    Ok(Some(token))
                }
                CommentCtx::DeleteNode(kind) => {
                    let (doc, len) =
                        take_deletenode::<T>(&self.contents[self.index..], kind)?;
                    self.index += len;

                    let token = match doc {
                        NameReferenceNodePathOrComment::Reference(r) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::DeleteNode(DeleteNode::Reference(r))
                        }
                        NameReferenceNodePathOrComment::Name(n) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::DeleteNode(DeleteNode::NodeName(n))
                        }
                        NameReferenceNodePathOrComment::NodePath(p) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::DeleteNode(DeleteNode::NodePath(p))
                        }
                        NameReferenceNodePathOrComment::Comment(c) => {
                            if !T::USE_COMMENT {
                                return self.next_token_with_ctx::<T>();
                            }
                            c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                        }
                    };
                    Ok(Some(token))
                }
                CommentCtx::Node(name, memaddr) => {
                    let (noc, len) =
                        take_node::<T>(&self.contents[self.index..], name, memaddr)?;
                    self.index += len;
                    let token = match noc {
                        NodeOrComment::Node(subnode) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            self.ctx.push_subnode(self.lenient)?;

                            Token::Subnode(subnode)
                        }
                        NodeOrComment::Root => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            self.ctx.push_subnode(self.lenient)?;

                            Token::RootNode
                        }
                        NodeOrComment::Comment(c) => {
                            if !T::USE_COMMENT {
                                return self.next_token_with_ctx::<T>();
                            }
                            c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                        }
                    };
                    Ok(Some(token))
                }
                CommentCtx::NodeLabelOrProperty(uncertain, saved_memaddr) => {
                    let (snp, len) = take_subnode_or_prop::<T>(
                        &self.contents[self.index..],
                        uncertain,
                        saved_memaddr,
                    )?;
                    self.index += len;
                    let token = match snp {
                        SubnodePropertyLabelOrComment::Subnode(n) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            self.ctx.push_subnode(self.lenient)?;

                            Token::Subnode(n)
                        }
                        SubnodePropertyLabelOrComment::Property(p) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            self.ctx.push_property(self.lenient)?;

                            Token::Property(p)
                        }
                        SubnodePropertyLabelOrComment::Label(l) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;

                            Token::Label(l)
                        }
                        SubnodePropertyLabelOrComment::Comment(c) => {
                            if !T::USE_COMMENT {
                                return self.next_token_with_ctx::<T>();
                            }
                            c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                        }
                    };
                    Ok(Some(token))
                }
                CommentCtx::Reference(rc) => match rc {
                    RefCtx::NodeRef => {
                        let (roc, len) = take_reference::<T>(
                            &self.contents[self.index + 1..],
                            Some('{'),
                        )?;
                        self.index += len;

                        let token = match roc {
                            ReferenceOrComment::Reference(r) => {
                                let node_name = r.refr;
                                self.ctx.from_inline_comment_ctx(self.lenient)?;
                                self.ctx.push_subnode(self.lenient)?;

                                Token::NodeRef(NodeRef::new(node_name))
                            }
                            ReferenceOrComment::Comment(c) => {
                                if !T::USE_COMMENT {
                                    return self.next_token_with_ctx::<T>();
                                }
                                c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                            }
                        };
                        return Ok(Some(token));
                    }
                    RefCtx::PropertyValue => {
                        let (roc, len) = take_reference::<T>(
                            &self.contents[self.index + 1..],
                            Some(';'),
                        )?;
                        self.index += len;
                        let token = match roc {
                            ReferenceOrComment::Reference(r) => {
                                self.ctx.from_inline_comment_ctx(self.lenient)?;
                                Token::PropertyValue(PropertyValue::Reference(r))
                            }
                            ReferenceOrComment::Comment(c) => {
                                if !T::USE_COMMENT {
                                    return self.next_token_with_ctx::<T>();
                                }
                                c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                            }
                        };
                        return Ok(Some(token));
                    }
                    RefCtx::NodePath(node_path) => {
                        let (roc, len, push) = take_reference_path::<T>(
                            &self.contents[self.index + 1..],
                            node_path,
                        )?;

                        self.index += len;

                        if push {
                            self.ctx.push_subnode(self.lenient)?;
                        }

                        let token = match roc {
                            ReferenceNodePathOrComment::Reference(r) => {
                                let node_name = r.refr;
                                self.ctx.from_inline_comment_ctx(self.lenient)?;
                                Token::NodeRef(NodeRef::new(node_name))
                            }
                            ReferenceNodePathOrComment::NodePath(p) => {
                                self.ctx.from_inline_comment_ctx(self.lenient)?;
                                Token::NodePath(p)
                            }
                            ReferenceNodePathOrComment::Comment(c) => {
                                if !T::USE_COMMENT {
                                    return self.next_token_with_ctx::<T>();
                                }
                                c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                            }
                        };
                        Ok(Some(token))
                    }
                },
                CommentCtx::LabelPhandleValuePath(stored, kind) => {
                    let (res, len) = take_label_phandle_path_literal::<T>(
                        &self.contents[self.index..],
                        false,
                        stored,
                        kind,
                    )?;
                    self.index += len;

                    let token = match res {
                        LabelPhandleValue::Label(l) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::Label(l)
                        }
                        LabelPhandleValue::PHandle(p) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::PropertyValue(PropertyValue::PHandle(p))
                        }
                        LabelPhandleValue::NodePath(p) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::PropertyValue(PropertyValue::NodePath(p))
                        }
                        LabelPhandleValue::Literal(l) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::PropertyValue(PropertyValue::Int(l))
                        }
                        LabelPhandleValue::Comment(c) => {
                            if !T::USE_COMMENT {
                                return self.next_token_with_ctx::<T>();
                            }
                            c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                        }
                    };
                    Ok(Some(token))
                }
                CommentCtx::IncBin(state) => {
                    let (ioc, len) = take_incbin::<T>(&self.contents[self.index..], state)?;
                    self.index += len;
                    let token = match ioc {
                        IncBinOrComment::IncBin(i) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::IncBin(i)
                        }
                        IncBinOrComment::Comment(c) => {
                            if !T::USE_COMMENT {
                                return self.next_token_with_ctx::<T>();
                            }
                            c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                        }
                    };
                    Ok(Some(token))
                }
                CommentCtx::Bits => {
                    let (ioc, len) = take_bits::<T>(&self.contents[self.index..])?;
                    self.index += len;
                    let token = match ioc {
                        BitsOrComment::Bits(b) => {
                            self.ctx.from_inline_comment_ctx(self.lenient)?;
                            Token::Bits(b)
                        }
                        BitsOrComment::Comment(c) => {
                            if !T::USE_COMMENT {
                                return self.next_token_with_ctx::<T>();
                            }
                            c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                        }
                    };
                    Ok(Some(token))
                }
                CommentCtx::Directive(dctx) => {
                    let token = match dctx {
                        DirectiveCtx::Unknown { .. } => {
                            let (doc, len) = take_directive_property::<T>(
                                &self.contents[self.index..],
                                dctx,
                            )?;
                            self.index += len;

                            match doc {
                                IncludeLineDirectivePropertyOrComment::LineDirective(l) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::LineDirective(l)
                                }
                                IncludeLineDirectivePropertyOrComment::Include(i) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::Include(i)
                                }
                                IncludeLineDirectivePropertyOrComment::Property(p) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::Property(p)
                                }
                                IncludeLineDirectivePropertyOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                }
                            }
                        }
                        DirectiveCtx::Line(ctx) => {
                            let (doc, len) = take_directive_property::<T>(
                                &self.contents[self.index..],
                                dctx,
                            )?;
                            self.index += len;

                            match doc {
                                IncludeLineDirectivePropertyOrComment::LineDirective(l) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::LineDirective(l)
                                }
                                IncludeLineDirectivePropertyOrComment::Include(i) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::Include(i)
                                }
                                IncludeLineDirectivePropertyOrComment::Property(p) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::Property(p)
                                }
                                IncludeLineDirectivePropertyOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                }
                            }
                        }
                        DirectiveCtx::Include(i) => {
                            let (poc, len) = take_include_path::<T>(
                                &self.contents[self.index..],
                                IncludeKind::C,
                            )?;
                            self.index += len;
                            let token = match poc {
                                IncludeOrComment::Include(i) => {
                                    self.ctx.from_inline_comment_ctx(self.lenient)?;
                                    Token::Include(i)
                                }
                                IncludeOrComment::Comment(c) => {
                                    if !T::USE_COMMENT {
                                        return self.next_token_with_ctx::<T>();
                                    }
                                    c.into_token_with_ctx(&mut self.ctx, self.lenient)?
                                }
                            };
                            token
                        }
                    };
                    Ok(Some(token))
                }
            },
        }
    }

    pub fn next_token(&mut self) -> Result<Option<Token<'a>>, PErr<'a>> {
        if self.ignore_comment {
            self.next_token_with_ctx::<()>()
        } else {
            self.next_token_with_ctx::<Comment>()
        }
    }
}

pub(crate) mod ctx {
    use crate::{PErr, PErrKind};

    #[derive(Default, Debug)]
    pub enum LCtx<'a> {
        #[default]
        Empty,
        Root,
        Subnode(usize),
        Property(usize),
        PropertyValue(usize, ValueKind),
        MultilineComment {
            lctx: LCtxNoComment,
            cctx: Option<CommentCtx<'a>>,
        },
        InlineComment {
            lctx: LCtxNoComment,
            cctx: CommentCtx<'a>,
        },
    }

    impl<'a> LCtx<'a> {
        pub fn is_empty(&self) -> bool {
            matches!(self, Self::Empty)
        }

        pub fn is_root(&self) -> bool {
            matches!(self, Self::Root)
        }

        pub(crate) fn push_subnode(&mut self, lenient: bool) -> Result<(), PErr<'a>> {
            match self {
                Self::Empty => *self = Self::Root,
                Self::Root => *self = Self::Subnode(1),
                Self::Subnode(depth) => *depth += 1,
                Self::InlineComment { lctx, .. } => {
                    if lctx.push_subnode(lenient) {
                        return Err(PErr::new_err(
                            0,
                            None,
                            PErrKind::BadCtx(core::mem::take(self)),
                        ));
                    }
                }
                _ if lenient => (),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            }
            Ok(())
        }

        pub(crate) fn pop_subnode(&mut self, lenient: bool) -> Result<(), PErr<'a>> {
            match self {
                Self::Root => *self = Self::Empty,
                Self::Subnode(1) => *self = Self::Root,
                Self::Subnode(depth) => *depth -= 1,
                _ if lenient => (),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            }
            Ok(())
        }

        pub(crate) fn push_property(&mut self, lenient: bool) -> Result<(), PErr<'a>> {
            match self {
                Self::Root => *self = Self::Property(0),
                Self::Subnode(depth) => *self = Self::Property(*depth),
                _ if lenient => (),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            }
            Ok(())
        }

        pub(crate) fn pop_property(&mut self, lenient: bool) -> Result<(), PErr<'a>> {
            match self {
                Self::Property(depth) => {
                    *self = match *depth {
                        0 => Self::Root,
                        s => Self::Subnode(s),
                    };
                }
                _ if lenient => (),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            }
            Ok(())
        }

        pub(crate) fn push_property_value(&mut self, kind: ValueKind, lenient: bool) -> Result<(), PErr<'a>> {
            match self {
                Self::Property(d) => *self = Self::PropertyValue(*d, kind),
                _ if lenient => (),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            }
            Ok(())
        }

        pub(crate) fn pop_property_value(&mut self, lenient: bool) -> Result<(), PErr<'a>> {
            match self {
                Self::PropertyValue(d, _) => *self = Self::Property(*d),
                _ if lenient => (),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            }
            Ok(())
        }

        pub(crate) fn into_inline_comment_ctx(
            &mut self,
            comment_ctx: CommentCtx<'a>,
            lenient: bool,
        ) -> Result<(), PErr<'a>> {
            *self = match self {
                Self::Empty => Self::InlineComment {
                    lctx: LCtxNoComment::Empty,
                    cctx: comment_ctx,
                },
                Self::Root => Self::InlineComment {
                    lctx: LCtxNoComment::Root,
                    cctx: comment_ctx,
                },
                Self::Subnode(d) => Self::InlineComment {
                    lctx: LCtxNoComment::Subnode(*d),
                    cctx: comment_ctx,
                },
                Self::Property(d) => Self::InlineComment {
                    lctx: LCtxNoComment::Property(*d),
                    cctx: comment_ctx,
                },
                Self::PropertyValue(d, kind) => Self::InlineComment {
                    lctx: LCtxNoComment::PropertyValue(*d, *kind),
                    cctx: comment_ctx,
                },
                _ if lenient => return Ok(()),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            };
            Ok(())
        }

        pub(crate) fn from_inline_comment_ctx(&mut self, lenient: bool) -> Result<(), PErr<'a>> {
            *self = match self {
                Self::InlineComment {
                    lctx: LCtxNoComment::Empty,
                    ..
                } => Self::Empty,
                Self::InlineComment {
                    lctx: LCtxNoComment::Root,
                    ..
                } => Self::Root,
                Self::InlineComment {
                    lctx: LCtxNoComment::Subnode(d),
                    ..
                } => Self::Subnode(*d),
                Self::InlineComment {
                    lctx: LCtxNoComment::Property(d),
                    ..
                } => Self::Property(*d),
                Self::InlineComment {
                    lctx: LCtxNoComment::PropertyValue(d, kind),
                    ..
                } => Self::PropertyValue(*d, *kind),
                _ if lenient => return Ok(()),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            };
            Ok(())
        }

        pub(crate) fn into_multiline_comment_ctx(
            &mut self,
            comment_ctx: Option<CommentCtx<'a>>,
            lenient: bool,
        ) -> Result<(), PErr<'a>> {
            *self = match self {
                Self::Empty => Self::MultilineComment {
                    lctx: LCtxNoComment::Empty,
                    cctx: comment_ctx,
                },
                Self::Root => Self::MultilineComment {
                    lctx: LCtxNoComment::Root,
                    cctx: comment_ctx,
                },
                Self::Subnode(d) => Self::MultilineComment {
                    lctx: LCtxNoComment::Subnode(*d),
                    cctx: comment_ctx,
                },
                Self::Property(d) => Self::MultilineComment {
                    lctx: LCtxNoComment::Property(*d),
                    cctx: comment_ctx,
                },
                Self::PropertyValue(d, kind) => Self::MultilineComment {
                    lctx: LCtxNoComment::PropertyValue(*d, *kind),
                    cctx: comment_ctx,
                },
                _ if lenient => return Ok(()),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            };
            Ok(())
        }

        pub(crate) fn from_multiline_comment_ctx(&mut self, lenient: bool) -> Result<(), PErr<'a>> {
            *self = match self {
                Self::MultilineComment {
                    lctx: LCtxNoComment::Empty,
                    ..
                } => Self::Empty,
                Self::MultilineComment {
                    lctx: LCtxNoComment::Root,
                    ..
                } => Self::Root,
                Self::MultilineComment {
                    lctx: LCtxNoComment::Subnode(d),
                    ..
                } => Self::Subnode(*d),
                Self::MultilineComment {
                    lctx: LCtxNoComment::Property(d),
                    ..
                } => Self::Property(*d),
                Self::MultilineComment {
                    lctx: LCtxNoComment::PropertyValue(d, kind),
                    ..
                } => Self::PropertyValue(*d, *kind),
                _ if lenient => return Ok(()),
                _ => {
                    return Err(PErr::new_err(
                        0,
                        None,
                        PErrKind::BadCtx(core::mem::take(self)),
                    ))
                }
            };
            Ok(())
        }
    }

    #[derive(Debug)]
    pub(crate) enum LCtxNoComment {
        Empty,
        Root,
        Subnode(usize),
        Property(usize),
        PropertyValue(usize, ValueKind),
    }

    impl LCtxNoComment {
        pub(crate) fn push_subnode<'a>(&mut self, lenient: bool) -> bool {
            match self {
                Self::Empty => *self = Self::Root,
                Self::Root => *self = Self::Subnode(1),
                Self::Subnode(depth) => *depth += 1,
                _ if lenient => (),
                _ => return true,
            }
            false
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub(crate) enum CommentCtx<'a> {
        Include(IncludeCtx),
        Reference(RefCtx<'a>),
        Memreserve(MemreserveCtx<'a>),
        Node(Option<&'a str>, Option<&'a str>),
        DeleteProperty,
        DeleteNode(Option<DeleteNodeKind>),
        NodeLabelOrProperty(Option<&'a str>, Option<&'a str>),
        LabelPhandleValuePath(Option<&'a str>, LPVKind),
        Directive(DirectiveCtx<'a>),
        //if we get either include dir we cna just bail and make it work, and hope that we can recover
        //with the parser once we have better ctx of the env
        IncBin(IncbinCtx<'a>),
        Bits,
    }

    #[derive(Debug, Clone, Copy)]
    pub(crate) enum ValueKind {
        /// '<>'
        AngleBracket {
            /// whether or not operators can be used
            paren_depth: usize,
        },
        /// '[]'
        Bracket { size_hint: Option<(usize, usize)> },
    }

    #[derive(Debug, Clone, Copy)]
    pub(crate) enum IncludeCtx {
        /// whether or not its past the `#include` part
        C(bool),
        Slash,
    }

    #[derive(Debug, Clone, Copy)]
    pub(crate) enum RefCtx<'a> {
        NodeRef,
        PropertyValue,
        NodePath(RefPathCtx<'a>),
    }

    #[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
    pub(crate) enum RefPathCtx<'a> {
        #[default]
        Empty,
        PathStart,
        PathFull(&'a str),
        Ref(&'a str),
    }

    #[derive(Debug, Default, Clone, Copy)]
    pub(crate) enum MemreserveCtx<'a> {
        #[default]
        Empty,
        Addr(&'a str),
        Include,
        Incbin(IncbinCtx<'a>),
    }

    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub(crate) enum IncbinCtx<'a> {
        Paren(bool),
        Path(&'a str, bool),
        Size(&'a str, &'a str, bool, Option<&'a str>),
    }

    impl <'a> IncbinCtx<'a> {
        pub(crate) fn new() -> Self {
            Self::Paren(false)
        }
    }

    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub(crate) enum DeleteNodeKind {
        Name,
        Reference,
        Path(bool),
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum LPVKind {
        PHandle,
        NodePath,
        Unknown,
    }


    #[derive(Debug, Clone, Copy)]
    pub(crate) enum DirectiveCtx<'a> {
        Unknown {
            stored: Option<&'a str>,
            has_space: bool,
            has_newline: bool,
        },
        Include(IncludeCtx),
        Line(LineDirectiveKind<'a>),
    }

    impl DirectiveCtx<'_> {
        pub fn new() -> Self {
            Self::Unknown {
                stored: None,
                has_space: false,
                has_newline: false,
            }
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub(crate) enum LineDirectiveKind<'a> {
        Gcc(GccLineDirectiveCtx<'a>),
        Std(LineDirectiveCtx<'a>),
    }

    #[derive(Debug, Clone, Copy)]
    pub(crate) enum GccLineDirectiveCtx<'a> {
        FileNum(&'a str),
        FileName(&'a str, &'a str),
        Flags(&'a str, &'a str, &'a str),
    }

    #[derive(Debug, Clone, Copy)]
    pub(crate) enum LineDirectiveCtx<'a> {
        Empty,
        Line(&'a str),
        FileName(&'a str, &'a str),
    }
}

#[derive(PartialEq, Eq, Debug)]
pub enum IncludeKind {
    /// `#include`
    C,
    /// `/include/`
    Slash,
}

pub(crate) mod lex {
    use super::ctx::*;
    use crate::token::*;
    use crate::comment::UseComment;
    #[derive(Debug, PartialEq, Eq)]

    pub(crate) enum EndChar {
        ForwardSlash,
        Bracket,
        Asterisk,
    }

    use crate::{PErr, PErrKind};
    pub(crate) fn take_slashed<'a>(data: &'a str) -> Result<(&'a str, EndChar), PErr<'a>> {
        let mut idx = 0;
        let mut end = None;

        for ch in data.chars() {
            match ch {
                '/' => {
                    end = Some(EndChar::ForwardSlash);
                    break;
                }
                '{' => {
                    end = Some(EndChar::Bracket);
                    break;
                }
                '*' => {
                    end = Some(EndChar::Asterisk);
                    break;
                }
                '\n' => break,
                _ => (),
            }
            idx += ch.len_utf8();
        }

        if let Some(end) = end {
            Ok((&data[..idx], end))
        } else {
            Err(PErr::new_err(0, None, PErrKind::MissedToken))
        }
    }

    pub(crate) fn take_whitespace<'a>(data: &'a str) -> usize {
        let mut chars = data.chars();
        let mut idx = 0;
        while let Some(ch) = chars.next() {
            if ch.is_whitespace() {
                idx += ch.len_utf8();
            } else {
                break;
            }
        }
        idx
    }

    pub(crate) fn take_string<'a>(data: &'a str) -> Result<&'a str, PErr<'a>> {
        let mut idx = 0;
        let mut chars = data.chars();
        let mut start = None;
        let mut end = None;

        let mut escaped = false;

        while let Some(ch) = chars.next() {
            match ch {
                '"' if escaped => {
                    escaped = false;
                    end = Some(idx + 1)
                }
                '"' => {
                    let start_idx = start.unwrap_or(idx);
                    let end_idx = end.unwrap_or(idx);
                    let str = &data[start_idx..end_idx];
                    return Ok(str);
                }
                '\\' => {
                    escaped = !escaped;
                    if start.is_none() {
                        start = Some(idx);
                    }
                    end = Some(idx + 1);
                }
                ch if ch.is_whitespace() => escaped = false,
                _ => {
                    escaped = false;
                    if start.is_none() {
                        start = Some(idx);
                    }

                    end = Some(idx + 1);
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    pub(crate) fn take_char_literal<'a>(data: &'a str) -> Result<&'a str, PErr<'a>> {
        let mut chars = data.chars();
        let mut idx = 0;
        let mut escaped = false;

        while let Some(ch) = chars.next() {
            match ch {
                '\'' if escaped => escaped = false,
                '\'' => {
                    let lit = &data[..idx];
                    return Ok(lit);
                }
                '\\' => escaped = !escaped,
                _ => escaped = false,
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    fn take_path<'a>(data: &'a str) -> Result<&'a str, PErr<'a>> {
        let mut idx = 0;
        let mut chars = data.chars();
        let mut escaped = false;

        while let Some(ch) = chars.next() {
            match ch {
                '"' if escaped => {
                    escaped = false;
                }
                '"' => {
                    let end_idx = idx;
                    let str = &data[..end_idx];
                    return Ok(str);
                }
                '\\' => {
                    escaped = !escaped;
                }
                ch if ch.is_whitespace() => escaped = false,
                _ => {
                    escaped = false;
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }




    pub(crate) fn take_while<'a>(data: &'a str, mut pred: impl FnMut(char) -> bool) -> Result<&'a str, PErr<'a>> {
        let mut current_index = 0;

        let mut should_continue = true;

        for ch in data.chars() {
            should_continue = pred(ch);

            if !should_continue {
                break;
            }

            current_index += ch.len_utf8();
        }

        if should_continue {
            return Err(PErr::new_err(0, None, PErrKind::MissedToken));
        }

        Ok(&data[..current_index])
    }

    use paste::paste;
    mod gen {
        macro_rules! comment_or {
            ($($variant:ident),*$(,)?) => {
                paste! {
                    pub(crate) enum [< $($variant)* OrComment >]<'a, T = ()> {
                        $(
                            $variant(crate::token::$variant<'a>),
                         )*
                        Comment(T),
                    }
                }
            }
        }
        pub(crate) use comment_or;
    }

    gen::comment_or! {
        Subnode,
        Property,
        Label,
    }

    pub(crate) fn take_subnode_or_prop<'a, T: UseComment<'a>>(
        data: &'a str,
        uncertain_value: &mut Option<&'a str>,
        saved_memaddr: &mut Option<&'a str>,
    ) -> Result<(SubnodePropertyLabelOrComment<'a, T>, usize), PErr<'a>> {
        let mut amp_idx = None;

        let mut start = None;
        let mut end = None;

        let mut idx = 0;

        let mut chars = data.chars();

        while let Some(ch) = chars.next() {
            match ch {
                ':' => {
                    // FIXME: these errors can be more descriptive
                    if saved_memaddr.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(':')));
                    }

                    if amp_idx.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(':')));
                    }

                    if let Some(label) = core::mem::take(uncertain_value) {
                        return Ok((SubnodePropertyLabelOrComment::Label(Label::new(label)), idx + 1));
                    } else if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = core::mem::take(&mut end).unwrap_or(idx);
                        return Ok((
                            SubnodePropertyLabelOrComment::Label(Label::new(&data[start_idx..end_idx])),
                            idx + 1,
                        ));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::MissingSpan));
                    }
                }
                ';' => {
                    if saved_memaddr.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';')));
                    }

                    if amp_idx.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';')));
                    }

                    if let Some(prop) = core::mem::take(uncertain_value) {
                        return Ok((SubnodePropertyLabelOrComment::Property(Property::new(prop, false)), idx));
                    } else if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = core::mem::take(&mut end).unwrap_or(idx);
                        let prop = &data[start_idx..end_idx];
                        return Ok((SubnodePropertyLabelOrComment::Property(Property::new(prop, false)), idx));
                    }
                }
                '=' => {
                    if saved_memaddr.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('=')));
                    }

                    if amp_idx.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('=')));
                    }

                    if let Some(prop) = core::mem::take(uncertain_value) {
                        return Ok((SubnodePropertyLabelOrComment::Property(Property::new(prop, true)), idx));
                    } else if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = core::mem::take(&mut end).unwrap_or(idx);
                        let prop = &data[start_idx..end_idx];

                        return Ok((SubnodePropertyLabelOrComment::Property(Property::new(prop, true)), idx));
                    }
                }
                '{' => {
                    if let Some(subnode) = core::mem::take(uncertain_value) {
                        return Ok((
                            SubnodePropertyLabelOrComment::Subnode(Subnode::new(
                                subnode,
                                core::mem::take(saved_memaddr),
                            )),
                            idx,
                        ));
                    } else if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = core::mem::take(&mut end).unwrap_or(idx);
                        let memaddr = amp_idx.map(|i| &data[i + 1..end_idx]);

                        return Ok((
                            SubnodePropertyLabelOrComment::Subnode(Subnode::new(&data[start_idx..end_idx], memaddr)),
                            idx,
                        ));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('=')));
                    }
                }
                '/' => {
                    if let Some(start_idx) = start {
                        let end_idx = end.unwrap_or(idx);

                        let uncertain = &data[start_idx..end_idx];
                        let memaddr = amp_idx.map(|start| &data[start..end_idx]);

                        if (data.len() > idx + "/incbin/".len()
                            && &data[idx..idx + "/incbin/".len()] == "/incbin/")
                            || (data.len() > idx + "/include/".len()
                                && &data[idx..idx + "/include/".len()] == "/include/")
                        {
                            if memaddr.is_some() {
                                return Err(PErr::new_err(0, None, PErrKind::UnexpectedChar('@')));
                            }
                            return Ok((SubnodePropertyLabelOrComment::Property(Property::new(uncertain, false)), idx));
                        } else {
                            *uncertain_value = Some(uncertain);
                            *saved_memaddr = memaddr;
                        }
                    }

                    let (comment, len) = T::take_comment(&data[idx + 1..])?;

                    return Ok((SubnodePropertyLabelOrComment::Comment(comment), idx + 1 + len));
                }
                '@' if amp_idx.is_some() => {
                    return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('@')))
                }
                '@' => {
                    amp_idx = Some(idx);
                }
                ch if ch.is_whitespace() => {
                    if start.is_some() && end.is_none() {
                        end = Some(idx);
                    }
                }
                ch => {
                    if uncertain_value.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch)));
                    }

                    if end.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch)));
                    }
                    if start.is_none() {
                        start = Some(idx);
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    gen::comment_or! {
        Include,
    }

    pub use super::IncludeKind;
    pub use crate::comment::CommentKind;

    pub(crate) fn take_include<'a, T: UseComment<'a>>(
        data: &'a str,
        post_include: &mut bool,
    ) -> Result<(IncludeOrComment<'a, T>, usize), PErr<'a>> {
        let mut chars = data.chars();
        let mut idx = 0;

        while let Some(ch) = chars.next() {
            match ch {
                'i' => {
                    if data.len() < idx + "include".len() {
                        return Err(PErr::new_err(idx, None, PErrKind::MissingData));
                    }

                    if &data[idx..idx + "include".len()] != "include" {
                        return Err(PErr::new_err(idx, None, PErrKind::MissedPhrase("include")));
                    }

                    let (poc, len) = take_include_path::<T>(
                        &data[idx + "include".len()..],
                        IncludeKind::C,
                    )?;
                    *post_include = true;
                    return Ok((poc, idx + "include".len() + len));
                }
                '/' => {
                    let (comment, len, kind) = T::take_comment_with_kind(&data[idx + 1..])?;
                    if !matches!(kind, CommentKind::C) {
                        return Err(PErr::new_err(idx + 1, None, PErrKind::BadCommentPlace));
                    }

                    return Ok((IncludeOrComment::Comment(comment), idx + 1 + len));
                }
                ch if ch.is_whitespace() => (),
                c => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(c))),
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    pub(crate) fn take_include_path<'a, T: UseComment<'a>>(
        data: &'a str,
        kind: IncludeKind,
    ) -> Result<(IncludeOrComment<'a, T>, usize), PErr<'a>> {
        let mut idx = 0;
        let mut chars = data.chars();

        let mut delim = None;
        let mut start = None;

        while let Some(ch) = chars.next() {
            match ch {
                '/' if start.is_none() => {
                    let (comment, len, kind) = T::take_comment_with_kind(&data[idx + 1..])?;

                    if !matches!(kind, CommentKind::C) {
                        return Err(PErr::new_err(idx, None, PErrKind::BadCommentPlace));
                    }

                    return Ok((IncludeOrComment::Comment(comment), idx + 1 + len));
                }
                '<' if start.is_none() => {
                    start = Some(idx + 1);
                    delim = Some(IncludeChar::AngleBracket);
                }
                '>' if matches!(delim, Some(IncludeChar::AngleBracket)) => {
                    if let Some(start_idx) = start {
                        let end_idx = idx;
                        return Ok((
                            IncludeOrComment::Include(Include::new(
                                &data[start_idx..end_idx],
                                IncludeDelim::from_ctx(kind, IncludeChar::AngleBracket, idx + 1)?,
                            )),
                            idx + 1,
                        ));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('>')));
                    }
                }
                '"' => match (start, delim) {
                    (Some(start_idx), Some(IncludeChar::Quote)) => {
                        let end_idx = idx;
                        return Ok((
                            IncludeOrComment::Include(Include::new(
                                &data[start_idx..end_idx],
                                IncludeDelim::from_ctx(kind, IncludeChar::Quote, idx + 1)?,
                            )),
                            idx + 1,
                        ));
                    }
                    (None, _) => {
                        start = Some(idx + 1);
                        delim = Some(IncludeChar::Quote);
                    }
                    _ => (),
                },
                '\n' => return Err(PErr::new_err(idx, None, PErrKind::BadNewline)),
                ch if ch.is_whitespace() => (),
                _ if start.is_some() => (),
                ch => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch))),
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    gen::comment_or! {
        IncBin,
    }

    use super::ctx::IncbinCtx;

    pub(crate) fn take_incbin<'a, T: UseComment<'a>>(
        data: &'a str,
        state: &mut IncbinCtx<'a>,
    ) -> Result<(IncBinOrComment<'a, T>, usize), PErr<'a>> {
        let mut idx = 0;
        let mut chars = data.chars();
        let mut start = None;
        let mut end = None;

        while let Some(ch) = chars.next() {
            match state {
                IncbinCtx::Paren(has_paren) => match ch {
                    '/' => {
                        let (comment, len) = T::take_comment(&data[idx + 1..])?;

                        return Ok((IncBinOrComment::Comment(comment), idx + 1 + len));
                    }
                    '\n' => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('\n'))),
                    ch if ch.is_whitespace() => (),
                    '(' => {
                        if *has_paren {
                            return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('(')));
                        }
                        *has_paren = true;
                    }
                    '"' => {
                        if !*has_paren {
                            return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('"')));
                        }
                        let path = take_string(&data[idx + 1..])?;
                        *state = IncbinCtx::Path(path, false);
                        idx += path.len() + 1;
                        chars = data[idx + 1..].chars();
                    }
                    ch => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch))),
                },
                IncbinCtx::Path(p, has_comma) => match ch {
                    '/' => {
                        if let Some(start_idx) = core::mem::take(&mut start) {
                            let end_idx = end.unwrap_or(idx);
                            let offset = &data[start_idx..end_idx];
                            *state = IncbinCtx::Size(p, offset, false, None);
                        }

                        let (comment, len) = T::take_comment(&data[idx + 1..])?;

                        return Ok((IncBinOrComment::Comment(comment), idx + 1 + len));
                    }
                    '\n' => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('\n'))),
                    ch if ch.is_whitespace() => {
                        if start.is_some() && end.is_none() {
                            end = Some(idx);
                        }
                    }
                    ',' if *has_comma => {
                        if let Some(start_idx) = core::mem::take(&mut start) {
                            let end_idx = core::mem::take(&mut end).unwrap_or(idx);
                            let offset = &data[start_idx..end_idx];
                            *state = IncbinCtx::Size(p, offset, true, None)
                        } else {
                            return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(',')));
                        }
                    }
                    ',' => *has_comma = true,
                    ')' => {
                        if let Some(start_idx) = core::mem::take(&mut start) {
                            let end_idx = end.unwrap_or(idx);
                            let offset = &data[start_idx..end_idx];
                            return Ok((
                                IncBinOrComment::IncBin(IncBin::new(p, Some((offset, None)))),
                                idx + 1,
                            ));
                        }

                        if *has_comma {
                            return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(')')));
                        }

                        return Ok((IncBinOrComment::IncBin(IncBin::new(p, None)), idx + 1));
                    }
                    ch => {
                        if !*has_comma {
                            return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch)));
                        }

                        if start.is_none() {
                            start = Some(idx);
                        }
                    }
                },
                IncbinCtx::Size(p, offset, has_comma, size) => match ch {
                    '/' => {
                        if let Some(start_idx) = core::mem::take(&mut start) {
                            let end_idx = end.unwrap_or(idx);
                            let len = &data[start_idx..end_idx];
                            *size = Some(len);
                        }

                        let (comment, len) = T::take_comment(&data[idx + 1..])?;

                        return Ok((IncBinOrComment::Comment(comment), idx + 1 + len));
                    }
                    '\n' => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch))),
                    ch if ch.is_whitespace() => {
                        if start.is_some() && end.is_none() {
                            end = Some(idx);
                        }
                    }
                    ',' if *has_comma => {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(',')))
                    }
                    ',' => *has_comma = true,
                    ')' => {
                        if !*has_comma {
                            return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(')')));
                        }

                        if let Some(len) = core::mem::take(size) {
                            return Ok((
                                IncBinOrComment::IncBin(IncBin::new(p, Some((offset, Some(len))))),
                                idx + 1,
                            ));
                        } else if let Some(start_idx) = core::mem::take(&mut start) {
                            let end_idx = end.unwrap_or(idx);
                            let len = &data[start_idx..end_idx];
                            return Ok((
                                IncBinOrComment::IncBin(IncBin::new(p, Some((offset, Some(len))))),
                                idx + 1,
                            ));
                        }

                        return Ok((IncBinOrComment::IncBin(IncBin::new(p, None)), idx + 1));
                    }
                    _ => {
                        if start.is_none() {
                            start = Some(idx);
                        }
                    }
                },
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }



    gen::comment_or! {
        Name,
        Reference,
        NodePath,
    }
    use super::DeleteNodeKind;

    pub(crate) fn take_deletenode<'a, T: UseComment<'a>>(
        data: &'a str,
        kind: &mut Option<DeleteNodeKind>,
    ) -> Result<(NameReferenceNodePathOrComment<'a, T>, usize), PErr<'a>> {
        let mut idx = 0;
        let mut chars = data.chars();

        let mut start = None;
        let mut end = None;

        while let Some(ch) = chars.next() {
            match ch {
                '/' if !matches!(kind, Some(DeleteNodeKind::Path(_))) => {
                    if let Some(start_idx) = start {
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];

                        match kind.as_ref().unwrap() {
                            DeleteNodeKind::Name => {
                                return Ok((NameReferenceNodePathOrComment::Name(Name::new(msg)), idx));
                            }
                            DeleteNodeKind::Reference => {
                                return Ok((NameReferenceNodePathOrComment::Reference(Reference::new(msg)), idx));
                            }
                            _ => (),
                        }
                    } else {
                        let (comment, len, kind) = T::take_comment_with_kind(&data[idx + 1..])?;
                        if !matches!(kind, CommentKind::C) {
                            return Err(PErr::new_err(idx, None, PErrKind::BadCommentPlace));
                        }

                        return Ok((NameReferenceNodePathOrComment::Comment(comment), idx + 1 + len));
                    }
                }
                '&' => {
                    if kind.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('&')));
                    }

                    if start.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('&')));
                    }

                    *kind = Some(DeleteNodeKind::Reference);
                }
                '{' => {
                    if start.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('{')));
                    }

                    if !matches!(kind, Some(DeleteNodeKind::Reference)) {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('{')));
                    }

                    *kind = Some(DeleteNodeKind::Path(false));
                }
                '}' => {
                    if !matches!(kind, Some(DeleteNodeKind::Path(false))) {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('}')));
                    }
                    end = Some(idx);
                    *kind = Some(DeleteNodeKind::Path(true));
                }
                ';' => {
                    if let Some(start_idx) = start {
                        let end_idx = end.unwrap_or(idx);
                        let msg = &data[start_idx..end_idx];

                        match kind.as_ref().unwrap() {
                            DeleteNodeKind::Name => {
                                return Ok((NameReferenceNodePathOrComment::Name(Name::new(msg)), idx));
                            }
                            DeleteNodeKind::Reference => {
                                return Ok((NameReferenceNodePathOrComment::Reference(Reference::new(msg)), idx));
                            }
                            DeleteNodeKind::Path(true) => {
                                return Ok((NameReferenceNodePathOrComment::NodePath(NodePath::new(msg)), idx));
                            }
                            DeleteNodeKind::Path(false) => {
                                return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';')))
                            }
                        }
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';')));
                    }
                }
                ch if ch.is_whitespace() => {
                    if let Some(start_idx) = start {
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];

                        match kind.as_ref().unwrap() {
                            DeleteNodeKind::Name => {
                                return Ok((NameReferenceNodePathOrComment::Name(Name::new(msg)), idx));
                            }
                            DeleteNodeKind::Reference => {
                                return Ok((NameReferenceNodePathOrComment::Reference(Reference::new(msg)), idx));
                            }
                            _ => (),
                        }
                    }
                }
                _ => {
                    if kind.is_none() {
                        *kind = Some(DeleteNodeKind::Name);
                    }
                    if start.is_none() {
                        start = Some(idx)
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    gen::comment_or! {
        Name,
    }

    pub(crate) fn take_deleteproperty<'a, T: UseComment<'a>>(
        data: &'a str,
    ) -> Result<(NameOrComment<'a, T>, usize), PErr<'a>> {
        let mut idx = 0;
        let mut start = None;
        let mut chars = data.chars();

        while let Some(ch) = chars.next() {
            match ch {
                '/' => {
                    if let Some(start_idx) = start {
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];
                        return Ok((NameOrComment::Name(Name::new(msg)), idx));
                    } else {
                        let (comment, len, kind) = T::take_comment_with_kind(&data[idx + 1..])?;
                        if !matches!(kind, CommentKind::C) {
                            return Err(PErr::new_err(idx + 1, None, PErrKind::BadCommentPlace));
                        }

                        return Ok((NameOrComment::Comment(comment), idx + 1 + len));
                    }
                }
                ';' => {
                    if let Some(start_idx) = start {
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];
                        return Ok((NameOrComment::Name(Name::new(msg)), idx));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';')));
                    }
                }
                ch if ch.is_whitespace() => {
                    if let Some(start_idx) = start {
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];
                        return Ok((NameOrComment::Name(Name::new(msg)), idx));
                    }
                }
                _ => {
                    if start.is_none() {
                        start = Some(idx);
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    gen::comment_or! {
        Reference,
    }

    pub(crate) fn take_reference<'a, T: UseComment<'a>>(
        data: &'a str,
        stop: Option<char>,
    ) -> Result<(ReferenceOrComment<'a, T>, usize), PErr<'a>> {
        let mut idx = 0;
        let mut start = None;
        let mut chars = data.chars();
        let mut end = None;

        while let Some(ch) = chars.next() {
            match ch {
                '/' => {
                    if let Some(start_idx) = start {
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];
                        return Ok((ReferenceOrComment::Reference(Reference::new(msg)), idx));
                    } else {
                        let (comment, len, kind) = T::take_comment_with_kind(&data[idx + 1..])?;

                        if !matches!(kind, CommentKind::C) {
                            return Err(PErr::new_err(idx, None, PErrKind::BadCommentPlace));
                        }

                        return Ok((ReferenceOrComment::Comment(comment), idx + 1 + len));
                    }
                }
                ch if ch.is_whitespace() => {
                    if start.is_some() {
                        end = Some(idx);
                    }
                }
                ch => {
                    if let Some(stop) = stop {
                        if ch == stop {
                            if let Some(start_idx) = start {
                                let end_idx = end.unwrap_or(idx);
                                let msg = &data[start_idx..end_idx];
                                return Ok((
                                    ReferenceOrComment::Reference(Reference::new(msg)),
                                    idx + 1,
                                ));
                            } else {
                                return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch)));
                            }
                        }
                    }

                    if start.is_none() {
                        start = Some(idx);
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    gen::comment_or! {
        Reference,
        NodePath,
    }

    use super::ctx::RefPathCtx;

    pub(crate) fn take_reference_path<'a, T: UseComment<'a>>(
        data: &'a str,
        ctx: &mut RefPathCtx<'a>,
    ) -> Result<(ReferenceNodePathOrComment<'a, T>, usize, bool), PErr<'a>> {
        let mut idx = 0;
        let mut start = None;
        let mut chars = data.chars();
        let mut end = None;

        while let Some(ch) = chars.next() {
            match ch {
                '/' => {
                    if !matches!(ctx, RefPathCtx::PathStart) {
                        if let Some(start_idx) = start {
                            let end_idx = idx;
                            let msg = &data[start_idx..end_idx];
                            *ctx = RefPathCtx::Ref(msg)
                        }

                        let (comment, len, kind) = T::take_comment_with_kind(&data[idx + 1..])?;

                        if !matches!(kind, CommentKind::C) {
                            return Err(PErr::new_err(idx, None, PErrKind::BadCommentPlace));
                        }

                        return Ok((ReferenceNodePathOrComment::Comment(comment), idx + 1 + len, false));
                    } else if start.is_none() {
                        start = Some(idx)
                    }
                }
                ch if ch.is_whitespace() => {
                    if matches!(ctx, RefPathCtx::Empty) && start.is_some() {
                        end = Some(idx);
                    }
                }
                '}' => match &ctx {
                    RefPathCtx::PathStart => {
                        let start_idx = core::mem::take(&mut start).unwrap_or(idx);
                        let end_idx = idx;
                        let path = &data[start_idx..end_idx];
                        *ctx = RefPathCtx::PathFull(path);
                    }
                    _ => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('}'))),
                },
                '{' => match (&ctx, start) {
                    (RefPathCtx::Ref(r), _) => {
                        return Ok((ReferenceNodePathOrComment::Reference(Reference::new(r)), idx + 1, true));
                    }
                    (RefPathCtx::Empty, Some(start_idx)) => {
                        let end_idx = end.unwrap_or(idx);

                        let msg = &data[start_idx..end_idx];
                        return Ok((ReferenceNodePathOrComment::Reference(Reference::new(msg)), idx + 1, true));
                    }
                    (RefPathCtx::PathFull(path), _) => {
                        return Ok((
                            ReferenceNodePathOrComment::NodePath(NodePath::new(path)),
                            idx + 1,
                            true,
                        ));
                    }
                    (RefPathCtx::Empty, None) => {
                        *ctx = RefPathCtx::PathStart;
                    }
                    (_, _) => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('}'))),
                },
                ';' => match (ctx, start) {
                    (RefPathCtx::Ref(r), _) => {
                        return Ok((ReferenceNodePathOrComment::Reference(Reference::new(r)), idx, false));
                    }
                    (RefPathCtx::Empty, Some(start_idx)) => {
                        let end_idx = end.unwrap_or(idx);

                        let msg = &data[start_idx..end_idx];
                        return Ok((ReferenceNodePathOrComment::Reference(Reference::new(msg)), idx, false));
                    }
                    (RefPathCtx::PathFull(path), _) => {
                        return Ok((ReferenceNodePathOrComment::NodePath(NodePath::new(path)), idx, false));
                    }
                    (RefPathCtx::Empty, None) => {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';')))
                    }
                    (_, _) => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';'))),
                },
                _ => match ctx {
                    RefPathCtx::Empty if end.is_some() => {
                        let start_idx = start.unwrap();
                        let end_idx = end.unwrap();

                        let msg = &data[start_idx..end_idx];
                        return Ok((ReferenceNodePathOrComment::Reference(Reference::new(msg)), idx + 1, false));
                    }
                    RefPathCtx::PathFull(p) => {
                        return Ok((ReferenceNodePathOrComment::NodePath(NodePath::new(p)), idx + 1, false));
                    }
                    RefPathCtx::Ref(r) => {
                        return Ok((ReferenceNodePathOrComment::Reference(Reference::new(r)), idx + 1, false));
                    }
                    _ => {
                        if start.is_none() {
                            start = Some(idx);
                        }
                    }
                },
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    #[derive(Debug)]
    pub enum LabelPhandleValue<'a, T = ()> {
        Label(Label<'a>),
        PHandle(PHandle<'a>),
        NodePath(NodePath<'a>),
        Literal(&'a str),
        Comment(T),
    }

    use super::ctx::LPVKind;

    pub(crate) fn take_label_phandle_path_literal<'a, T: UseComment<'a>>(
        data: &'a str,
        in_parenthesis: bool,
        stored: &mut Option<&'a str>,
        kind: &mut LPVKind,
    ) -> Result<(LabelPhandleValue<'a, T>, usize), PErr<'a>> {
        let mut chars = data.chars();

        let mut idx = 0;

        let mut start = None;
        let mut end = None;

        while let Some(ch) = chars.next() {
            match ch {
                '/' => {
                    if !matches!(kind, LPVKind::NodePath) {
                        if let Some((comment, len)) = T::try_take_comment(&data[idx + 1..])? {
                            if let Some(start_idx) = start {
                                let end_idx = end.unwrap_or(idx);
                                *stored = Some(&data[start_idx..end_idx]);
                            }
                            return Ok((LabelPhandleValue::Comment(comment), idx + 1 + len));
                        } else if in_parenthesis {
                            if let Some(start_idx) = core::mem::take(&mut start) {
                                let end_idx = end.unwrap_or(idx);
                                return Ok((
                                    LabelPhandleValue::Literal(&data[start_idx..end_idx]),
                                    idx,
                                ));
                            }
                        } else {
                            return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('/')));
                        }
                    }
                }
                ch @ (')' | '+' | '-' | '*' | '%' | '&' | '|' | '^' | '~' | '<' | '>' | '!' | '='
                | '?' | ':')
                    if in_parenthesis =>
                {
                    if !matches!(kind, LPVKind::Unknown) {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch)));
                    }

                    if let Some(name) = core::mem::take(stored) {
                        let lpv = match kind {
                            LPVKind::PHandle => LabelPhandleValue::PHandle(PHandle::new(name)),
                            LPVKind::NodePath => LabelPhandleValue::NodePath(NodePath::new(name)),
                            LPVKind::Unknown => LabelPhandleValue::Literal(name),
                        };

                        return Ok((lpv, idx));
                    } else if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = end.unwrap_or(idx);
                        return Ok((LabelPhandleValue::Literal(&data[start_idx..end_idx]), idx));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::MissingSpan));
                    }
                }
                '{' => {
                    if !matches!(kind, LPVKind::PHandle) {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('{')));
                    }

                    if stored.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('{')));
                    }

                    if start.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('{')));
                    }

                    start = Some(idx + 1);
                    *kind = LPVKind::NodePath;
                }
                '}' => {
                    if !matches!(kind, LPVKind::NodePath) {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('}')));
                    }

                    if let Some(start_idx) = start {
                        let end_idx = idx;
                        let path = &data[start_idx..end_idx];
                        *kind = LPVKind::Unknown;
                        return Ok((LabelPhandleValue::NodePath(NodePath::new(path)), idx + 1));
                    }
                }
                '&' => {
                    if let Some(name) = core::mem::take(stored) {
                        let lpv = match kind {
                            LPVKind::PHandle => LabelPhandleValue::PHandle(PHandle::new(name)),
                            LPVKind::NodePath => LabelPhandleValue::NodePath(NodePath::new(name)),
                            LPVKind::Unknown => LabelPhandleValue::Literal(name),
                        };
                        return Ok((lpv, idx));
                    } else if let Some(end_idx) = end {
                        let start_idx = start.unwrap();
                        let name = &data[start_idx..end_idx];

                        let lpv = match kind {
                            LPVKind::PHandle => LabelPhandleValue::PHandle(PHandle::new(name)),
                            LPVKind::NodePath => LabelPhandleValue::NodePath(NodePath::new(name)),
                            LPVKind::Unknown => LabelPhandleValue::Literal(name),
                        };
                        return Ok((lpv, idx));
                    } else if !matches!(kind, LPVKind::Unknown) {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('&')));
                    }
                    *kind = LPVKind::PHandle;
                }
                ':' => {
                    if !matches!(kind, LPVKind::Unknown) {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(':')));
                    }

                    if let Some(stored) = core::mem::take(stored) {
                        return Ok((LabelPhandleValue::Label(Label::new(stored)), idx + 1));
                    } else if let Some(start_idx) = start {
                        let end_idx = core::mem::take(&mut end).unwrap_or(idx);
                        return Ok((
                            LabelPhandleValue::Label(Label::new(&data[start_idx..end_idx])),
                            idx + 1,
                        ));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::MissingSpan));
                    }
                }
                ch if ch.is_whitespace() => {
                    if start.is_some() && end.is_none() && !matches!(kind, LPVKind::NodePath) {
                        end = Some(idx);
                    }
                }
                '>' => {
                    if let Some(name) = core::mem::take(stored) {
                        let lpv = match kind {
                            LPVKind::PHandle => LabelPhandleValue::PHandle(PHandle::new(name)),
                            LPVKind::Unknown => LabelPhandleValue::Literal(name),
                            _ => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('>'))),
                        };
                        return Ok((lpv, idx));
                    } else if let Some(start_idx) = start {
                        let end_idx = end.unwrap_or(idx);
                        let lit = &data[start_idx..end_idx];

                        let lpv = match kind {
                            LPVKind::PHandle => LabelPhandleValue::PHandle(PHandle::new(lit)),
                            LPVKind::Unknown => LabelPhandleValue::Literal(lit),
                            _ => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('>'))),
                        };

                        return Ok((lpv, idx));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::MissingSpan));
                    }
                }
                ';' => {
                    if let Some(name) = core::mem::take(stored) {
                        let out = match kind {
                            LPVKind::Unknown => LabelPhandleValue::Literal(name),
                            LPVKind::PHandle => LabelPhandleValue::PHandle(PHandle::new(name)),
                            _ => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';'))),
                        };
                        return Ok((out, idx));
                    } else if let Some(start_idx) = start {
                        let end_idx = end.unwrap_or(idx);
                        let name = &data[start_idx..end_idx];
                        let out = match kind {
                            LPVKind::Unknown => LabelPhandleValue::Literal(name),
                            LPVKind::PHandle => LabelPhandleValue::PHandle(PHandle::new(name)),
                            _ => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';'))),
                        };
                        return Ok((out, idx));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';')));
                    }
                }
                ch => {
                    if let Some(name) = core::mem::take(stored) {
                        if !matches!(kind, LPVKind::Unknown) {
                            return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch)));
                        }
                        return Ok((LabelPhandleValue::Literal(name), idx));
                    } else if let Some(end_idx) = end {
                        let start_idx = start.unwrap();
                        let lit = &data[start_idx..end_idx];

                        let lpv = match kind {
                            LPVKind::Unknown => LabelPhandleValue::Literal(lit),
                            LPVKind::PHandle => LabelPhandleValue::PHandle(PHandle::new(lit)),
                            _ => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch))),
                        };

                        return Ok((lpv, idx));
                    }

                    if start.is_none() {
                        start = Some(idx)
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    pub(crate) fn take_label<'a>(data: &'a str) -> Result<(Label<'a>, usize), PErr<'a>> {
        let mut chars = data.chars();
        let mut idx = 0;

        let mut start = None;
        let mut end = None;

        while let Some(ch) = chars.next() {
            match ch {
                ':' => {
                    if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = core::mem::take(&mut end).unwrap_or(idx);
                        return Ok((Label::new(&data[start_idx..end_idx]), idx + 1));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(':')));
                    }
                }
                ch if ch.is_whitespace() => {
                    if start.is_some() && end.is_none() {
                        end = Some(idx);
                    }
                }
                ch => {
                    if end.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch)));
                    }

                    if start.is_none() {
                        start = Some(idx)
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    pub enum NodeOrComment<'a, T = ()> {
        Node(Subnode<'a>),
        Root,
        Comment(T),
    }

    pub(crate) fn take_node<'a, T: UseComment<'a>>(
        data: &'a str,
        name: &mut Option<&'a str>,
        memaddr: &mut Option<&'a str>,
    ) -> Result<(NodeOrComment<'a, T>, usize), PErr<'a>> {
        let mut chars = data.chars();
        let mut idx = 0;

        let mut start = None;
        let mut amp_idx = None;

        while let Some(ch) = chars.next() {
            match ch {
                '/' => {
                    if let Some(start_idx) = start {
                        if name.is_some() {
                            // i actually dont remember if there needs to be something done for this
                            todo!()
                        }
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];
                        *name = Some(msg);
                        *memaddr = amp_idx.map(|start| &data[start..end_idx]);
                    } else {
                        let (comment, len, kind) = T::take_comment_with_kind(&data[idx + 1..])?;
                        if !matches!(kind, CommentKind::C) {
                            return Err(PErr::new_err(idx, None, PErrKind::BadCommentPlace));
                        }

                        return Ok((NodeOrComment::Comment(comment), idx + 1 + len));
                    }
                }
                '@' => {
                    if memaddr.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('@')));
                    }

                    if amp_idx.is_some() {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('@')));
                    }
                    amp_idx = Some(idx);
                }
                '{' => {
                    let node = if let Some(name) = name {
                        NodeOrComment::Node(Subnode::new(*name, *memaddr))
                    } else if let Some(start_idx) = start {
                        let end_idx = idx;
                        let name = &data[start_idx..end_idx];
                        let memaddr = amp_idx.map(|start| &data[start..end_idx]);
                        NodeOrComment::Node(Subnode::new(name, memaddr))
                    } else {
                        NodeOrComment::Root
                    };
                    return Ok((node, idx + 1));
                }
                ch if ch.is_whitespace() => {
                    if let Some(start_idx) = start {
                        if name.is_some() {
                            //FIXME: this is not the right error
                            return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(ch)));
                        }
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];
                        *name = Some(msg)
                    }
                }
                _ => {
                    if start.is_none() {
                        start = Some(idx)
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    pub enum ByteOrLabel<'a, T = ()> {
        Byte(&'a str),
        Label(Label<'a>),
        Comment(T),
    }

    pub(crate) fn take_byte_or_label<'a, T: UseComment<'a>>(
        data: &'a str,
        hint: &mut Option<(usize, usize)>,
        index: usize,
    ) -> Result<(ByteOrLabel<'a, T>, usize), PErr<'a>> {
        let mut chars = data.chars();

        let mut idx = 0;

        let mut start = None;
        let mut end = None;

        while let Some(ch) = chars.next() {
            match ch {
                ':' => {
                    if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = end.unwrap_or(idx);
                        return Ok((
                            ByteOrLabel::Label(Label::new(&data[start_idx..end_idx])),
                            idx + 1,
                        ));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(':')));
                    }
                }
                ']' => {
                    if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = end.unwrap_or(idx);
                        let len = end_idx - start_idx;

                        if len % 2 != 0 {
                            return Err(PErr::new_err(idx, None, PErrKind::BadByteLen(len)));
                        }

                        if len > 2 {
                            *hint = Some((len - 2, index + end_idx));
                        }

                        return Ok((ByteOrLabel::Byte(&data[start_idx..start_idx + 2]), idx));
                    }
                }
                '/' => {
                    let (comment, len) = T::take_comment(&data[idx + 1..])?;

                    return Ok((ByteOrLabel::Comment(comment), idx + 1 + len));
                }
                ch if ch.is_whitespace() => {
                    if start.is_some() && end.is_none() {
                        end = Some(idx);
                    }
                }
                _ => {
                    if let Some(end_idx) = end {
                        let start_idx = start.unwrap();

                        let len = end_idx - start_idx;

                        if len % 2 != 0 {
                            return Err(PErr::new_err(idx, None, PErrKind::BadByteLen(len)));
                        }

                        if len > 2 {
                            *hint = Some((len - 2, index + end_idx));
                        }
                        return Ok((ByteOrLabel::Byte(&data[start_idx..start_idx + 2]), idx));
                    }

                    if start.is_none() {
                        start = Some(idx)
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }


    gen::comment_or!{
        MemReserve,
    }

    use super::ctx::MemreserveCtx;

    pub(crate) fn take_memreserve<'a, T: UseComment<'a>>(
        data: &'a str,
        ctx: &mut MemreserveCtx<'a>,
    ) -> Result<(MemReserveOrComment<'a, T>, usize), PErr<'a>> {
        let mut chars = data.chars();
        let mut idx = 0;

        let mut start = None;

        while let Some(ch) = chars.next() {
            match ch {
                '/' => {
                    if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];

                        match ctx {
                            MemreserveCtx::Addr(addr) => {
                                return Ok((
                                    MemReserveOrComment::MemReserve(MemReserve::new_addrlen(
                                        *addr, msg,
                                    )),
                                    idx,
                                ));
                            }
                            MemreserveCtx::Empty => {
                                *ctx = MemreserveCtx::Addr(msg);
                            }
                            _ => unreachable!(),
                        }
                    } else if data.len() > idx + "/incbin/".len()
                        && &data[idx..idx + "/incbin/".len()] == "/incbin/"
                    {
                        let mut inc_ctx = IncbinCtx::Paren(false);
                        let (res, len) =
                            take_incbin::<T>(&data[idx + "/incbin/".len()..], &mut inc_ctx)?;

                        let ret = match res {
                            IncBinOrComment::Comment(c) => {
                                *ctx = MemreserveCtx::Incbin(inc_ctx);
                                MemReserveOrComment::Comment(c)
                            }
                            IncBinOrComment::IncBin(i) => {
                                MemReserveOrComment::MemReserve(MemReserve::new_incbin(i))
                            }
                        };
                        return Ok((ret, idx + "/incbin/".len() + len));
                    } else if data.len() > idx + "/include/".len()
                        && &data[idx..idx + "/include/".len()] == "/include/"
                    {
                        let (res, len) = take_include_path::<T>(
                            &data[idx + "/include/".len()..],
                            IncludeKind::Slash,
                        )?;

                        let ret = match res {
                            IncludeOrComment::Comment(c) => {
                                *ctx = MemreserveCtx::Include;
                                MemReserveOrComment::Comment(c)
                            }
                            IncludeOrComment::Include(i) => {
                                MemReserveOrComment::MemReserve(MemReserve::new_include(i))
                            }
                        };
                        return Ok((ret, idx + "/include/".len() + len));
                    } else {
                        let (comment, len, kind) = T::take_comment_with_kind(&data[idx + 1..])?;
                        if !matches!(kind, CommentKind::C) {
                            return Err(PErr::new_err(idx, None, PErrKind::BadCommentPlace));
                        }

                        return Ok((MemReserveOrComment::Comment(comment), idx + 1 + len));
                    }
                }
                ';' => match (start, ctx) {
                    (Some(start_idx), MemreserveCtx::Addr(addr)) => {
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];

                        return Ok((
                            MemReserveOrComment::MemReserve(MemReserve::new_addrlen(*addr, msg)),
                            idx,
                        ));
                    }
                    _ => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(';'))),
                },
                '\n' => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('\n'))),
                ch if ch.is_whitespace() => {
                    if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = idx;
                        let msg = &data[start_idx..end_idx];

                        match ctx {
                            MemreserveCtx::Addr(addr) => {
                                return Ok((
                                    MemReserveOrComment::MemReserve(MemReserve::new_addrlen(
                                        *addr, msg,
                                    )),
                                    idx,
                                ));
                            }
                            MemreserveCtx::Empty => {
                                *ctx = MemreserveCtx::Addr(msg);
                            }
                            _ => unreachable!(),
                        }
                    }
                }
                _ => {
                    if start.is_none() {
                        start = Some(idx);
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    pub enum OperandOrComment<T = ()> {
        Op(Operand),
        Comment(T, usize),
    }

    pub(crate) fn maybe_take_op<'a, T: UseComment<'a>>(data: &'a str) -> Option<OperandOrComment<T>> {
        let mut chars = data.chars();
        Some(OperandOrComment::Op(match chars.next()? {
            '+' => Operand::Add,
            '-' => Operand::Sub,
            '*' => Operand::Mul,
            '/' => match chars.next() {
                Some('/') => {
                    let (comment, len) = T::take_cc_comment(&data[2..]).ok()?;
                    return Some(OperandOrComment::Comment(comment, len));
                }
                Some('*') => {
                    let (comment, len) = T::take_c_comment(&data[2..], true).ok()?;
                    return Some(OperandOrComment::Comment(comment, len));
                }
                Some('i') => return None,
                _ => Operand::Div,
            },
            '%' => Operand::Mod,

            '&' => {
                if let Some('&') = chars.next() {
                    Operand::And
                } else {
                    Operand::BWAnd
                }
            }

            '|' => {
                if let Some('|') = chars.next() {
                    Operand::Or
                } else {
                    Operand::BWOr
                }
            }

            '^' => Operand::Xor,
            '~' => Operand::BWNot,

            '<' => match chars.next() {
                Some('<') => Operand::Shl,
                Some('=') => Operand::Lte,
                _ => Operand::Lt,
            },
            '>' => match chars.next() {
                Some('>') => Operand::Shr,
                Some('=') => Operand::Gte,
                _ => Operand::Gt,
            },

            '!' => {
                if let Some('=') = chars.next() {
                    Operand::Ne
                } else {
                    Operand::Not
                }
            }

            '=' => {
                if let Some('=') = chars.next() {
                    Operand::Eq
                } else {
                    return None;
                }
            }

            '?' => Operand::Condition,
            ':' => Operand::Branch,
            _ => return None,
        }))
    }

    gen::comment_or! {
        Bits,
    }

    pub(crate) fn take_bits<'a, T: UseComment<'a>>(
        data: &'a str,
    ) -> Result<(BitsOrComment<'a, T>, usize), PErr<'a>> {
        let mut chars = data.chars();
        let mut idx = 0;

        let mut start = None;

        while let Some(ch) = chars.next() {
            match ch {
                '/' => {
                    if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = idx;
                        let size = &data[start_idx..end_idx];

                        return Ok((BitsOrComment::Bits(Bits::new(size)), idx));
                    } else {
                        let (comment, len) = T::take_comment(&data[idx + 1..])?;

                        return Ok((BitsOrComment::Comment(comment), idx + 1 + len));
                    }
                }
                '<' => {
                    if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = idx;
                        let size = &data[start_idx..end_idx];

                        return Ok((BitsOrComment::Bits(Bits::new(size)), idx));
                    } else {
                        return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar('<')));
                    }
                }
                ch if ch.is_whitespace() => {
                    if let Some(start_idx) = core::mem::take(&mut start) {
                        let end_idx = idx;
                        let size = &data[start_idx..end_idx];

                        return Ok((BitsOrComment::Bits(Bits::new(size)), idx));
                    }
                }
                _ => {
                    if !start.is_some() {
                        start = Some(idx)
                    }
                }
            }
            idx += ch.len_utf8();
        }
        Err(PErr::new_err(0, None, PErrKind::MissedToken))
    }

    gen::comment_or! {
        Include,
        LineDirective,
        Property,
    }

    use super::ctx::DirectiveCtx;

    pub(crate) fn take_directive_property<'a, T: UseComment<'a>>(
        data: &'a str,
        ctx: &mut DirectiveCtx<'a>,
    ) -> Result<(IncludeLineDirectivePropertyOrComment<'a, T>, usize), PErr<'a>> {
        let mut idx = 1;
        let data_notag = &data[1..];
        let mut chars = data_notag.chars();

        let mut has_ws = false;

        let mut start = None;
        let mut end = None;

        while let Some(ch) = chars.next() {
            match ctx {
                DirectiveCtx::Unknown {
                    stored,
                    has_space,
                    has_newline,
                } => {
                    match ch {
                        '\n' => {
                            if *has_space {
                                if let Some(file_line) = stored {
                                    return Ok((
                                        IncludeLineDirectivePropertyOrComment::LineDirective(LineDirective::Gcc(
                                            GccLineDirective::new(file_line, None),
                                        )),
                                        idx,
                                    ));
                                } else if let Some(start_idx) = start {
                                    let end_idx = end.unwrap_or(idx);
                                    let file_line = &data[start_idx..end_idx];
                                    return Ok((
                                        IncludeLineDirectivePropertyOrComment::LineDirective(LineDirective::Gcc(
                                            GccLineDirective::new(file_line, None),
                                        )),
                                        idx,
                                    ));
                                } else {
                                    todo!("null dir?");
                                }
                            } else {
                                *has_newline = true;
                                if end.is_none() {
                                    end = Some(idx);
                                }
                            }
                        }
                        ch if ch.is_whitespace() => {
                            if start.is_some() && end.is_none() {
                                end = Some(idx);
                            }
                            *has_space = true;
                        }
                        '"' if !*has_space && start.is_some() => {
                            todo!("missing space");
                        }
                        '/' => {
                            *has_space = true;
                            if let Some(start_idx) = core::mem::take(&mut start) {
                                if stored.is_some() {
                                    todo!("uh oh")
                                }
                                let end_idx = core::mem::take(&mut end).unwrap_or(idx);
                                *stored = Some(&data[start_idx..end_idx]);
                            }
                            let (comment, len) = T::take_comment(&data[idx + 1..])?;

                            return Ok((IncludeLineDirectivePropertyOrComment::Comment(comment), idx + len));
                        }
                        _ => {
                            if start.is_none() && stored.is_none() {
                                if data.len() >= idx + "include".len()
                                    && &data[idx..idx + "include".len()] == "include"
                                {
                                    *ctx = DirectiveCtx::Include(IncludeCtx::C(true));
                                    let (poc, len) = take_include_path::<T>(
                                        &data[idx + "include".len()..],
                                        IncludeKind::C,
                                    )?;
                                    let doc = match poc {
                                        IncludeOrComment::Include(i) => IncludeLineDirectivePropertyOrComment::Include(i),
                                        IncludeOrComment::Comment(c) => IncludeLineDirectivePropertyOrComment::Comment(c),
                                    };
                                    return Ok((doc, idx + "include".len() + len));
                                } else if data.len() >= idx + "line".len()
                                    && &data[idx..idx + "line".len()] == "line"
                                {
                                    chars = data[idx + "line".len()..].chars();
                                    idx += "line".len();
                                    //idx += "line".len();
                                    start = None;
                                    *ctx = DirectiveCtx::Line(LineDirectiveKind::Std(
                                        LineDirectiveCtx::Empty,
                                    ));
                                    continue;
                                } else {
                                    start = Some(idx);
                                }
                            } else if end.is_some() || stored.is_some() {
                                match &data[idx..].chars().next() {
                                    Some('"') => {
                                        if let Some(file_num) = stored {
                                            *ctx = DirectiveCtx::Line(LineDirectiveKind::Gcc(
                                                GccLineDirectiveCtx::FileNum(file_num),
                                            ));
                                        } else if let Some(start_idx) = core::mem::take(&mut start) {
                                            let end_idx = core::mem::take(&mut end).unwrap_or(idx);
                                            *ctx = DirectiveCtx::Line(LineDirectiveKind::Gcc(
                                                GccLineDirectiveCtx::FileNum(&data[start_idx..end_idx]),
                                            ));
                                        } else {
                                            //this ctx should always have the file number before the
                                            //file name
                                            //so it would be bad if it was here beforehand
                                            todo!()
                                        }
                                    }
                                    Some(ch @ ';') | Some(ch @ '=') => {
                                        //FIXME: has space can be utilized better here.
                                        let has_values = matches!(ch, '=');
                                        let end_idx = end.unwrap();
                                        let prop = &data[0..end_idx];
                                        return Ok((
                                            IncludeLineDirectivePropertyOrComment::Property(Property::new(prop, has_values)),
                                            idx,
                                        ));
                                    }
                                    _ if *has_newline => {
                                        if let Some(start_idx) = start {
                                            let end_idx = end.unwrap_or(idx);
                                            let file_line = &data[start_idx..end_idx];
                                            return Ok((
                                                IncludeLineDirectivePropertyOrComment::LineDirective(LineDirective::Gcc(
                                                    GccLineDirective::new(file_line, None),
                                                )),
                                                idx,
                                            ));
                                        } else {
                                            todo!("null dir?");
                                        }
                                    }
                                    _ => {
                                        let a = &data[..idx];
                                        panic!("`{a}");
                                    }
                                }
                            } else {
                                //println!("a")
                            }
                        }
                    }
                }
                DirectiveCtx::Include(i) => unreachable!(),
                DirectiveCtx::Line(LineDirectiveKind::Gcc(gcc)) => match gcc {
                    GccLineDirectiveCtx::FileNum(file_line) => {
                        let path = take_path(&data[idx..])?;
                        *ctx = DirectiveCtx::Line(LineDirectiveKind::Gcc(
                            GccLineDirectiveCtx::FileName(file_line, path),
                        ));
                        chars = data[idx + 1 + path.len()..].chars();
                        idx += path.len();
                    }
                    GccLineDirectiveCtx::FileName(file_line, file_name) => match ch {
                        '/' => {
                            if let Some(start_idx) = start {
                                let end_idx = end.unwrap_or(idx);
                                let flags = &data[start_idx..end_idx];
                                *ctx = DirectiveCtx::Line(LineDirectiveKind::Gcc(
                                    GccLineDirectiveCtx::Flags(file_line, file_name, flags),
                                ));
                            }
                            let (comment, len) = T::take_comment(&data[idx + 1..])?;

                            return Ok((IncludeLineDirectivePropertyOrComment::Comment(comment), idx + len));
                        }
                        '\n' => {
                            let flags = start.map(|start_idx| {
                                let end_idx = end.unwrap_or(idx);
                                &data[start_idx..end_idx]
                            });
                            return Ok((
                                IncludeLineDirectivePropertyOrComment::LineDirective(LineDirective::Gcc(GccLineDirective::new(
                                    file_line,
                                    Some((file_name, flags)),
                                ))),
                                idx,
                            ));
                        }
                        ch if ch.is_whitespace() => {
                            has_ws = true;
                            if start.is_some() && end.is_none() {
                                end = Some(idx);
                            }
                        }
                        _ => {
                            if !has_ws {
                                todo!("need space");
                            }

                            if start.is_none() {
                                start = Some(idx);
                            }
                        }
                    },
                    GccLineDirectiveCtx::Flags(file_line, file_name, flags) => match ch {
                        '/' => {
                            let (comment, len) = T::take_comment(&data[idx + 1..])?;

                            return Ok((IncludeLineDirectivePropertyOrComment::Comment(comment), idx + len));
                        }
                        '\n' => {
                            return Ok((
                                IncludeLineDirectivePropertyOrComment::LineDirective(LineDirective::Gcc(GccLineDirective::new(
                                    file_line,
                                    Some((file_name, Some(flags))),
                                ))),
                                idx,
                            ));
                        }
                        ch if ch.is_whitespace() => (),
                        c => return Err(PErr::new_err(idx, None, PErrKind::UnexpectedChar(c))),
                    },
                },
                DirectiveCtx::Line(LineDirectiveKind::Std(std)) => match std {
                    LineDirectiveCtx::Empty => match ch {
                        '/' => {
                            if let Some(start_idx) = core::mem::take(&mut start) {
                                let end_idx = idx;
                                let line = &data[start_idx..end_idx];
                                *ctx = DirectiveCtx::Line(LineDirectiveKind::Std(
                                    LineDirectiveCtx::Line(line),
                                ));
                            }

                            let (comment, len) = T::take_comment(&data[idx + 1..])?;

                            return Ok((IncludeLineDirectivePropertyOrComment::Comment(comment), idx + len));
                        }
                        '\n' => {
                            if let Some(start_idx) = start {
                                let end_idx = idx;
                                let line = &data[start_idx..end_idx];
                                return Ok((
                                    IncludeLineDirectivePropertyOrComment::LineDirective(LineDirective::Std(
                                        StdLineDirective::new(line, None),
                                    )),
                                    idx,
                                ));
                            }
                        }
                        ch if ch.is_whitespace() => {
                            if let Some(start_idx) = core::mem::take(&mut start) {
                                let end_idx = idx;
                                let line = &data[start_idx..end_idx];
                                *ctx = DirectiveCtx::Line(LineDirectiveKind::Std(
                                    LineDirectiveCtx::Line(line),
                                ));
                            }
                        }
                        _ => {
                            if start.is_none() {
                                start = Some(idx);
                            }
                        }
                    },
                    LineDirectiveCtx::Line(line_num) => match ch {
                        '/' => {
                            if let Some(start_idx) = core::mem::take(&mut start) {
                                let end_idx = end.unwrap_or(idx);
                                let file_name = &data[start_idx..end_idx];
                                *ctx = DirectiveCtx::Line(LineDirectiveKind::Std(
                                    LineDirectiveCtx::FileName(line_num, file_name),
                                ));
                            }

                            let (comment, len) = T::take_comment(&data[idx + 1..])?;

                            return Ok((IncludeLineDirectivePropertyOrComment::Comment(comment), idx + len));
                        }
                        '\n' => {
                            return Ok((
                                IncludeLineDirectivePropertyOrComment::LineDirective(LineDirective::Std(StdLineDirective::new(
                                    line_num, None,
                                ))),
                                idx,
                            ));
                        }
                        '"' => {
                            let str = take_path(&data[idx + 1..])?;
                            chars = data[idx + 2 + str.len()..].chars();
                            idx += 1 + str.len();
                            *ctx = DirectiveCtx::Line(LineDirectiveKind::Std(
                                LineDirectiveCtx::FileName(line_num, str),
                            ));
                        }
                        ch if ch.is_whitespace() => (),
                        c if start.is_none() => todo!("{c}"),
                        _ => (),
                    },
                    LineDirectiveCtx::FileName(line_num, file_name) => match ch {
                        '/' => {
                            let (comment, len) = T::take_comment(&data[idx + 1..])?;
                            return Ok((IncludeLineDirectivePropertyOrComment::Comment(comment), idx + len));
                        }
                        '\n' => {
                            return Ok((
                                IncludeLineDirectivePropertyOrComment::LineDirective(LineDirective::Std(StdLineDirective::new(
                                    line_num,
                                    Some(file_name),
                                ))),
                                idx,
                            ));
                        }
                        ch if ch.is_whitespace() => (),
                        _ => todo!(),
                    },
                },
            }
            idx += ch.len_utf8();
        }
        todo!()
    }

}
