use crate::bindings::token::Token;

// TODO: might be good to add a `DescriptionEnd` token
// with the kind from lctx is put to make sure that the output is the same.
#[derive(Debug)]
enum LCtx<'a> {
    Normal,
    Description(DescriptionKind, usize, Option<&'a str>, Option<usize>),
    MultilineTitle(DescriptionKind, usize, Option<&'a str>, Option<usize>),
    Examples(usize, Option<usize>),
    Sequence(bool),
    Mapping(bool),
    Maintainers(MaintainersCtx),
}

impl <'a> LCtx<'a> {
    fn sequence() -> Self {
        Self::Sequence(false)
    }

    fn mapping() -> Self {
        Self::Mapping(false)
    }
}

#[derive(Debug, Default)]
enum MaintainersCtx {
    #[default]
    Looking,
    Notified,
    Contacts(Option<char>),
}

impl <'a> Default for LCtx<'a> {
    fn default() -> Self {
        Self::Normal
    }
}

pub struct Lexer<'a> {
    src: &'a str,
    ctx: LCtx<'a>,
    forced_eof: bool,
    saved_token: Option<Token<'a>>,
    eol_comment: bool,
    item_indent: Option<usize>,
    include_indent: Option<usize>,
    stored_indent_node: Option<(usize, Option<MaybeQuoted<&'a str>>)>,
    index: usize,
    ignore_comment: bool,
    pub(crate) skipped_any_token: bool,
}



use core::fmt;

const LOOKAHEAD: usize = 32;

impl <'a> fmt::Debug for Lexer<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        let fits = self.src.len() - self.index < LOOKAHEAD;

        let src_fmt = if fits {
            &self.src[self.index..]
        } else {
            let mut ofs = 0;
            while !self.src.is_char_boundary(self.index + LOOKAHEAD + ofs) {
                ofs += 1;
            }
            &self.src[self.index..self.index + LOOKAHEAD + ofs]
        };

        f.debug_struct("Lexer")
            .field("ctx", &self.ctx)
            .field("saved_token", &self.saved_token)
            .field("ignore_comment", &self.ignore_comment)
            .field("remaining_content", &src_fmt)
            .field("stored_indent_node", &self.stored_indent_node)
            .finish()
    }
}

macro_rules! check_str {
    ($lex:expr, $str:expr) => {
        $lex.src[$lex.index + 1..].len() >= $str.len() && &$lex.src[$lex.index + 1..$lex.index + 1 + $str.len()] == $str
    }
}

macro_rules! check_ident {
    ($input:expr, $trailing:expr $(, $leading:expr)?) => { {
        let len = 
        $trailing.len()

        $(
             + $leading.len()
         )?;

        if $input.len() <= len {
            None
        } else {
            if &$input[$input.len() - $trailing.len()..] == $trailing $(&& &$input[..$leading.len()] == $leading)? {
                Some(&$input[$($leading.len())?..$input.len() - $trailing.len()])
            } else {
                None
            }
        }
    }}
}



use crate::PErr;

impl <'a> Lexer<'a> {
    pub fn from_str(src: &'a str) -> Self {
        Self {
            src,
            index: 0,
            saved_token: None,
            forced_eof: false,
            eol_comment: false,
            item_indent: None,
            stored_indent_node: None,
            //FIXME: change this to true by default
            ignore_comment: true,
            ctx: Default::default(),
            skipped_any_token: false,
            include_indent: None,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::from_str(self.src)
    }

    fn store_comment(&mut self, comment: bool) {
        self.eol_comment = comment;
    }

    pub fn next_token_(&mut self) -> Result<Option<Token<'a>>, ()> {
        if self.ignore_comment {
            self.next_token_with_ctx_::<()>()
        } else {
            self.next_token_with_ctx_::<Comment>()
        }
    }

    pub fn peek_token_<'c>(&'c mut self) -> Result<Option<&'c Token<'a>>, ()> {
        if self.saved_token.is_none() {
            self.saved_token = self.next_token_()?;
        }

        Ok(self.saved_token.as_ref())
    }

    pub fn peek_token_with_ctx_<'c, T: UseComment<'a>>(&'c mut self) -> Result<Option<&'c Token<'a>>, ()> {
        if self.saved_token.is_none() {
            self.saved_token = self.next_token_with_ctx_::<T>()?;
        }

        Ok(self.saved_token.as_ref())
    }

    pub fn pop_saved_token_(&mut self) -> Option<Token<'a>> {
        core::mem::take(&mut self.saved_token)
    }

    pub fn next_token_with_ctx_<T: UseComment<'a>>(&mut self) -> Result<Option<Token<'a>>, ()> {
        if let Some(t) = core::mem::take(&mut self.saved_token) {
            return Ok(Some(t));
        }

        if self.eol_comment {
            let (c, len) = T::take_comment(&self.src[self.index..])?;
            self.eol_comment = false;
            self.index += len;
            if T::USE_COMMENT {
                return Ok(Some(c.into_token(usize::MAX)));
            }
        }

        let stored = &mut self.stored_indent_node;

        if let Some(item_indent) = core::mem::take(&mut self.item_indent) {
            let (name, ch, len, has_colon, indent, trailing_comment, is_comment) = take_until_colon_with_item_maybe_quoted(&self.src[self.index..], item_indent)?;
            self.index += usize::from(has_colon) + len;

            let tok = if is_comment {
                let (comment, len) = T::take_comment(&self.src[self.index..])?;
                self.index += len;

                if T::USE_COMMENT {
                    comment.into_token(indent)
                } else {
                    return self.next_token_with_ctx_::<T>();
                }
            } else if trailing_comment {
                self.store_comment(true);

                if let Some(def) = Definitive::try_new(name).ok() {
                    def.into_token(indent)
                } else {
                    Token::Item(Indented::new(MaybeQuoted::new_maybe_quoted(Item::new(name), ch), indent))
                }
                /*
                if matches!(name, "{}" | boolean_true_variants!()) {
                    Token::Any(Indent::new(indent))
                } else if matches!(name, boolean_false_variants!()) {
                    todo!()
                } else {
                }
                */
            } else {
                self.tokenize_ident(MaybeQuoted::new_maybe_quoted(name, ch), indent, has_colon)?
            };
            return Ok(Some(tok));
        }

        match &mut self.ctx {
            LCtx::Normal => {
                if self.forced_eof || self.index >= self.src.len() {
                    return Ok(None);
                }

                let indent = match core::mem::take(stored) {
                    None => {
                        let indent =take_indent(&self.src[self.index..]);
                        self.index += indent;
                        indent
                    }
                    Some((indent, None)) => indent,
                    Some((indent, Some(name))) => {
                        let tok = self.tokenize_ident(name, indent, true)?;
                        return Ok(Some(tok))
                    }
                };
                let mut chars = self.src[self.index..].chars();

                match chars.next() {
                    Some('#') => {
                        let (c, len) = T::take_comment(&self.src[self.index + 1..])?;
                        self.index += 1 + len;
                        if T::USE_COMMENT {
                            return Ok(Some(c.into_token(indent)));
                        }

                        return self.next_token_with_ctx_::<T>();
                    }
                    Some('%') => {
                        if indent != 0 {
                            todo!("indent for directives has to be 0")
                        }

                        if (&self.src[self.index + 1..]).len() >= "TAG".len() && &self.src[self.index + 1..self.index + 1 + "TAG".len()] == "TAG" {
                            let line = self.src[self.index + 1 + "TAG".len()..].lines().next().unwrap_or("");

                            let tag = line.trim();
                            self.index += 1 + "TAG".len() + line.len() + 1;

                            return Ok(Some(Token::Tag(Tag::new(tag))));
                        } else if (&self.src[self.index + 1..]).len() >= "YAML".len() && &self.src[self.index + 1..self.index + 1 + "YAML".len()] == "YAML" {
                            let line = self.src[self.index + 1 + "YAML".len()..].lines().next().unwrap_or("");

                            let version = line.trim();
                            self.index += 1 + "YAML".len() + line.len() + 1;

                            return Ok(Some(Token::Version(Version::new(version))));
                        } else {
                            todo!("unknown directive name")
                        }
                    }
                    Some('.') => {
                        if indent == 0 {
                            if (&self.src[self.index + 1..]).len() >= "..".len() && &self.src[self.index + 1..self.index + 1 + "..".len()] == ".." {
                                let (len, comment) = expect_empty_until_eol(&self.src[self.index + 1 + "--".len()..])?;
                                self.store_comment(comment);
                                self.index += 1 + "--".len() + len;
                                self.forced_eof = true;
                                return Ok(None);
                            } else {
                                todo!()
                            }
                        } else {
                            todo!()
                        }
                    }
                    Some('-') => {
                        if indent == 0 {
                            if (&self.src[self.index + 1..]).len() >= "--".len() && &self.src[self.index + 1..self.index + 1 + "--".len()] == "--" {
                                let (len, comment) = expect_empty_until_eol(&self.src[self.index + 1 + "--".len()..])?;
                                self.store_comment(comment);
                                self.index += 1 + "--".len() + len;
                                return Ok(Some(Token::Seperator));
                            } else {
                                //this is possible if the items are at the same idnent as the parent,
                                //eg:
                                //
                                //  pwm-cells:
                                //  - channel
                                //  - period
                                //  - flags
                                self.item_indent = Some(0);

                                self.index += 1;
                                return Ok(Some(Token::ItemSpecifier(Indent::new(0))))
                            }
                        } else {
                            self.item_indent = Some(indent);

                            self.index += 1;
                            return Ok(Some(Token::ItemSpecifier(Indent::new(indent))))
                        }
                    }
                    Some('\n') => {
                        self.index += 1;
                        return self.next_token_with_ctx_::<T>()
                    }
                    Some(ch @ ('\'' | '"')) => {
                        let (node, len) = take_until_colon_quoted(&self.src[self.index + 1..], ch)?;
                        self.index += 1 + len;

                        let tok = self.tokenize_ident(MaybeQuoted::new_with_char(node, ch), indent, true)?;
                        return Ok(Some(tok));
                    }
                    Some(_) => {
                        let (name, len) = take_until_colon(&self.src[self.index..])?;
                        self.index += len;

                        let tok = self.tokenize_ident(MaybeQuoted::new(name), indent, true)?;



                        return Ok(Some(tok))
                    }
                    None => return Ok(None),
                }
            }
            LCtx::Description(kind, parent_indent, stored, stored_desc_indent) => {
                if let Some(desc) = core::mem::take(stored) {
                    match kind {
                        DescriptionKind::SingleQuoted(true) | DescriptionKind::DoubleQuoted(true) => self.ctx = LCtx::default(),
                        DescriptionKind::Unsure => unreachable!(),
                        _ => (),
                    }
                    return Ok(Some(Token::InlineDescriptionLine(DescriptionLine::new_inline(desc))))
                }

                let (desc, len) = take_description_line(&self.src[self.index..], *parent_indent, stored_desc_indent, kind)?;

                let token = match desc {
                    Some((line, Some(newline_count))) => Token::NewlineDescriptionLine(DescriptionLine::new_newline(line, newline_count)),
                    Some((line, None)) => Token::InlineDescriptionLine(DescriptionLine::new_inline(line)),
                    None => {
                        self.index += len;
                        self.ctx = LCtx::default();
                        return self.next_token_with_ctx_::<T>();
                    }
                };

                self.index += len;

                if let DescriptionKind::SingleQuoted(true) | DescriptionKind::DoubleQuoted(true) = kind {
                    self.ctx = LCtx::default();
                }

                return Ok(Some(token));
            }
            LCtx::MultilineTitle(kind, parent_indent, stored, stored_desc_indent) => {
                if let Some(desc) = core::mem::take(stored) {
                    match kind {
                        DescriptionKind::SingleQuoted(true) | DescriptionKind::DoubleQuoted(true) => self.ctx = LCtx::default(),
                        DescriptionKind::Unsure => unreachable!(),
                        _ => (),
                    }
                    return Ok(Some(Token::MultilineTitle(TitleLine::new(desc))))
                }

                let (desc, len) = take_description_line(&self.src[self.index..], *parent_indent, stored_desc_indent, kind)?;

                let token = match desc {
                    Some((line, Some(newline_count))) => Token::MultilineTitle(TitleLine::new(line)),
                    Some((line, None)) => Token::MultilineTitle(TitleLine::new(line)),
                    None => {
                        self.index += len;
                        self.ctx = LCtx::default();
                        return self.next_token_with_ctx_::<T>();
                    }
                };

                self.index += len;

                if let DescriptionKind::SingleQuoted(true) | DescriptionKind::DoubleQuoted(true) = kind {
                    self.ctx = LCtx::default();
                }

                return Ok(Some(token));
            }
            LCtx::Sequence(notified) => {
                if !*notified {
                    *notified = true;
                    return Ok(Some(Token::SequenceStart));
                }
                let ws = take_whitespace_ignore_newline(&self.src[self.index..]);

                let (tok, len, comment) = match self.src[self.index + ws..].chars().next() {
                    Some(ch @ ('\'' | '"'))  => {
                        let (val, len) = take_sequence_item_quoted(&self.src[self.index + ws + 1..], ch)?;

                        (Token::SequenceItem(MaybeQuoted::new_with_char(SequenceItem::new(val), ch)), len, false)
                    }
                    Some(',') => (Token::Comma, 1, false),
                    Some(']') => {
                        let (len, comment) = expect_empty_until_eol(&self.src[self.index + ws + 1..])?;
                        self.ctx = LCtx::default();
                        (Token::SequenceEnd, 1 + len, comment)
                    }
                    Some('#') => {
                        let (comment, len) = T::take_comment(&self.src[self.index + ws..])?;
                        self.index += ws + len;
                        if T::USE_COMMENT {
                            return Ok(Some(comment.into_token(usize::MAX)));
                        }
                        return self.next_token_();
                    }
                    _ => {
                        let (val, len) = take_sequence_item(&self.src[self.index + ws..])?;
                        (Token::SequenceItem(MaybeQuoted::new(SequenceItem::new(val))), len, false)
                    }
                };
                self.store_comment(comment);
                self.index += ws + len;
                return Ok(Some(tok));
            }
            LCtx::Mapping(notified) => {
                if !*notified {
                    *notified = true;
                    return Ok(Some(Token::MappingStart));
                }
                let ws = take_whitespace_ignore_newline(&self.src[self.index..]);

                let (tok, len, comment) = match self.src[self.index + ws..].chars().next() {
                    Some(ch @ ('\'' | '"'))  => {
                        let (key, val, len) = take_mapping_item_quoted(&self.src[self.index + ws + 1..], ch)?;

                        (Token::MappingItem(MaybeQuoted::new_with_char(MappingItem::new(key, val), ch)), len, false)
                    }
                    Some(',') => (Token::Comma, 1, false),
                    Some('}') => {
                        let (len, comment) = expect_empty_until_eol(&self.src[self.index + ws + 1..])?;
                        self.ctx = LCtx::default();
                        (Token::MappingEnd, 1 + len, comment)
                    }
                    Some(':') => todo!(),
                    _ => {
                        let (key, val, len) = take_mapping_item(&self.src[self.index + ws..])?;
                        (Token::MappingItem(MaybeQuoted::new(MappingItem::new(key, val))), len, false)
                    }
                };
                self.index += ws + len;
                self.store_comment(comment);
                return Ok(Some(tok));
            }
            LCtx::Maintainers(ctx) => {
                //TODO: its better here to have tokens be split up
                //in terms of MaintainerName and MaintainerContact
                //(since MaintainerName is optional and MaintainerContact can have more than 1)

                //that also means that maintainers associated value needs to be phased out
                //eventually (once this is done).

                match ctx {
                    MaintainersCtx::Contacts(quote) => {
                        let (res, len, endl) = take_email_or_comma(&self.src[self.index..], quote)?;

                        if endl {
                            *ctx = MaintainersCtx::Looking;
                            self.index += 1;
                        }

                        self.index += len;

                        let tok = match res {
                            EmailOrComma::Comma => Token::Comma,
                            EmailOrComma::Email(e) => Token::MaintainerContact(Email::new(e)),
                        };
                        return Ok(Some(tok));

                        todo!()
                    }
                    MaintainersCtx::Notified => {
                        let mut quote = None;
                        let (result, name, len, has_angle_brackets, endl) = take_maintainer_info(&self.src[self.index..], &mut quote)?;

                        if endl {
                            *ctx = MaintainersCtx::Looking;
                            self.index += 1;
                        } else {
                            *ctx = MaintainersCtx::Contacts(quote);
                        }

                        self.index += len;

                        if name {
                            return Ok(Some(Token::MaintainerName(result.map(|str| Name::new(str)))))
                        } else {
                            if !has_angle_brackets {
                                println!("no angle brackets around email :(");
                            }
                            return Ok(Some(Token::MaintainerContact(Email::new(result.item))))
                        }
                    }
                    MaintainersCtx::Looking => {
                        let mut lines = self.src[self.index..].lines();
                        let mut len = 0;

                        while let Some(line) = lines.next() {
                            if line.trim().len() > 0 {
                                let indent = take_indent(line);
                                self.index += len;
                                if indent == 0 {
                                    self.ctx = LCtx::default();
                                    return self.next_token_with_ctx_::<T>();
                                }
                                self.index += indent;

                                *ctx = MaintainersCtx::Notified;
                                return Ok(Some(Token::Maintainer))
                            }
                            len += line.len() + 1;
                        }
                    }
                }
            }
            LCtx::Examples(parent_indent, stored_indent) => {
                let mut lines = self.src[self.index..].lines();
                let mut len = 0;

                let new_indent = if let Some(stored) = core::mem::take(stored_indent) {
                    Some(stored)
                } else {
                    let mut new_indent = None;

                    while let Some(line) = lines.next() {
                        if line.trim().len() > 0 {
                            let indent = take_indent(line);
                            if let Some('#') = line[indent..].chars().next() {
                                let (c, len) = T::take_comment(&self.src[self.index + indent..])?;
                                self.index += indent + len;
                                if T::USE_COMMENT {
                                    return Ok(Some(c.into_token(indent)))
                                }
                                return self.next_token_()
                            } else if indent <= *parent_indent {
                                self.ctx = LCtx::default();
                                self.index += len;
                                return self.next_token_with_ctx_::<T>();
                            }

                            match line[indent..].chars().next() {
                                Some('-') => {
                                    let string_kind = line[indent + 1..].trim();

                                    let (kind, comment) = if string_kind.len() > 2 {
                                        let kind = &string_kind[..2];
                                        let ws = take_whitespace(&string_kind[2..]);
                                        if let Some('#') = string_kind[2 + ws..].chars().next() {
                                            (kind, true)
                                        } else {
                                            todo!()
                                        }
                                    } else {
                                        (string_kind, false)
                                    };

                                    if comment {
                                        let (c, len_2) = T::take_comment(&self.src[self.index + indent + len..])?;
                                        self.index += indent + len + len_2;
                                        *stored_indent = Some(indent);
                                        if T::USE_COMMENT {
                                            return Ok(Some(c.into_token(indent)))
                                        }
                                        return self.next_token_()
                                    }

                                    //any of the multiline strings are compatible with the devicetree parser.
                                    if !matches!(kind, "|" | "|-" | "|+" | ">" | ">-" | ">+") {
                                        println!("`{}`", string_kind);
                                        todo!()
                                    }

                                    new_indent = Some(indent);
                                    len += line.len() + 1;
                                    break;
                                }
                                c => todo!("{c:?}"),
                            }
                        }
                        len += line.len() + 1;
                    }
                    new_indent
                };

                if let Some(indent) = new_indent {
                    let start = len;

                    while let Some(line) = lines.next() {
                        if line.trim().len() > 0 {
                            let i = take_indent(line);
                            if i <= indent {
                                let example = &self.src[self.index + start..self.index + len].trim_end();
                                self.index += len;
                                return Ok(Some(Token::Example(Example::new(example))));
                            }
                        }
                        len += line.len() + 1;
                    }

                    let example = &self.src[self.index + start..self.index + len].trim_end();
                    self.index += len;
                    return Ok(Some(Token::Example(Example::new(example))));
                } else {
                    self.ctx = LCtx::default();
                    return Ok(None)
                }
            }
        }
        Ok(None)
    }

    fn tokenize_ident(&mut self, ident: MaybeQuoted<&'a str>, indent: usize, has_colon: bool) -> Result<Token<'a>, ()> {
        let (name, quote) = ident.parts();

        let name: &str = &*name;
        let stored = &mut self.stored_indent_node;

        match self.item_indent {
            Some(i) if i <= indent => self.item_indent = None,
            _ => (),
        }

        let (tok, len, comment) = match (name, has_colon) {
            ("", _) => todo!("empty node"),
            ("enum", true) => {
                let (seq, len, comment) = maybe_start_sequence(&self.src[self.index..], indent, stored)?;

                if seq {
                    self.ctx = LCtx::sequence();
                }
                (Token::Enum(Indent::new(indent)), len, comment)
            }
            ("dependencies", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::Dependencies(Indent::new(indent)), len, comment)
            }
            ("dependentSchemas", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::DependentSchemas(Indent::new(indent)), len, comment)
            }
            ("dependentRequired", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::DependentRequired(Indent::new(indent)), len, comment)
            }
            ("items", true) => {
                let (r, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;

                let b = match r {
                    CollectionOr::Empty => None,
                    CollectionOr::Value(v) => {
                        if let Ok(def) = Definitive::try_new(v) {
                            Some(def)
                        } else {
                            todo!()
                        }
                    }
                    CollectionOr::Sequence => {
                        self.ctx = LCtx::sequence();
                        None
                    }
                    CollectionOr::Mapping => {
                        self.ctx = LCtx::mapping();
                        None
                    }
                    CollectionOr::Any => todo!(),
                    CollectionOr::QuotedValue(v) => todo!(),
                };
                (Token::Items(Indented::new(b, indent)), len, comment)
            }
            ("select", true) => {
                let (b, len, comment) = maybe_take_bool(&self.src[self.index..], indent, stored)?;

                (Token::Select(Indented::new(b, indent)), len, comment)
            }
            ("const", true) => {
                let (lit, len, comment) = maybe_take_value_or_definite(&self.src[self.index..], indent, stored, Literal::new)?;
                (Token::Const(Indented::new(lit, indent)), len, comment)
            }
            ("deprecated", true) => {
                let (bool, len) = take_bool(&self.src[self.index..])?;
                (Token::Deprecated(Indented::new(bool, indent)), len, false)
            }
            ("contains", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::Contains(Indent::new(indent)), len, comment)
            }
            ("default", true) => {
                let (r, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;

                let b = match r {
                    CollectionOr::Empty => None,
                    CollectionOr::Sequence => {
                        self.ctx = LCtx::sequence();
                        None
                    }
                    CollectionOr::Mapping => {
                        self.ctx = LCtx::mapping();
                        None
                    }
                    CollectionOr::Any => Some(DefinitiveOr::Definite(Definitive::Any)),
                    CollectionOr::Value(v) => Some(DefinitiveOr::new(v, |s| MaybeQuoted::new(Literal::new(s)))),
                    CollectionOr::QuotedValue(v) => {
                        let q = v.quote;
                        let v = v.item;
                        Some(DefinitiveOr::new(v, |s| MaybeQuoted::new_with_char(Literal::new(s), q)))
                    }
                };
                (Token::Default(Indented::new(b, indent)), len, comment)
            }
            ("description", true) =>  {
                let (kind, stored, len) = take_description(&self.src[self.index..])?;
                self.ctx = LCtx::Description(kind, indent, stored, None);
                (Token::Description(Indent::new(indent)), len, false)
            }
            ("maxItems", true) => {
                let (num, len, comment) = maybe_take_number(&self.src[self.index..], indent, stored)?;
                (Token::MaxItems(Indented::new(num, indent)), len, comment)
            }
            ("minItems", true) => {
                let (num, len, comment) = maybe_take_number(&self.src[self.index..], indent, stored)?;
                (Token::MinItems(Indented::new(num, indent)), len, comment)
            }
            ("additionalItems", true) => {
                let (b, len, comment) = maybe_take_bool(&self.src[self.index..], indent, stored)?;
                (Token::AdditionalItems(Indented::new(b, indent)), len, comment)
            }
            ("additionalProperties", true) => {
                let (b, len, comment) = maybe_take_bool(&self.src[self.index..], indent, stored)?;
                (Token::AdditionalProperties(Indented::new(b, indent)), len, comment)
            }
            ("unevaluatedProperties", true) => {
                let (b, len, comment) = maybe_take_bool(&self.src[self.index..], indent, stored)?;
                (Token::UnevaluatedProperties(Indented::new(b, indent)), len, comment)
            }
            ("type", true) => {
                let (t, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;
                let ty = match t {
                    CollectionOr::Empty => None,
                    CollectionOr::Sequence => {
                        self.ctx = LCtx::sequence();
                        None
                    }
                    CollectionOr::Mapping => {
                        self.ctx = LCtx::mapping();
                        None
                    }
                    CollectionOr::Any => Some(DefinitiveOr::Definite(Definitive::Any)),
                    CollectionOr::Value(v) => Some(DefinitiveOr::new(v, |s| MaybeQuoted::new(Type::new(s)))),
                    CollectionOr::QuotedValue(v) => {
                        let q = v.quote;
                        let v = v.item;
                        Some(DefinitiveOr::new(v, |s| MaybeQuoted::new_with_char(Type::new(s), q)))
                    }
                };
                (Token::Type(Indented::new(ty, indent)), len, comment)
            }
            ("if", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::If(Indent::new(indent)), len, comment)
            }
            ("then", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::Then(Indent::new(indent)), len, comment)
            }
            ("else", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::Else(Indent::new(indent)), len, comment)
            }
            ("not", true) => {
                let (lit, len, comment) = maybe_take_value_or_definite(&self.src[self.index..], indent, stored, Literal::new)?;
                (Token::Not(Indented::new(lit, indent)), len, comment)
            }
            ("required", true) => {
                let (r, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;

                let b = match r {
                    CollectionOr::Empty => None,
                    CollectionOr::Value(v) => {
                        if let Ok(def) = Definitive::try_new(v) {
                            Some(def)
                        } else {
                            todo!()
                        }
                    },
                    CollectionOr::Sequence => {
                        self.ctx = LCtx::sequence();
                        None
                    }
                    CollectionOr::Mapping => {
                        self.ctx = LCtx::mapping();
                        None
                    }
                    CollectionOr::Any => todo!(),
                    CollectionOr::QuotedValue(v) => todo!(),
                };
                (Token::Required(Indented::new(b, indent)), len, comment)
            }
            ("typeSize", true) => {
                let (n, len) = take_number(&self.src[self.index..])?;
                (Token::TypeSize(Indented::new(n, indent)), len, false)
            }
            ("minimum", true) => {
                let (n, len) = take_number(&self.src[self.index..])?;
                (Token::Minimum(Indented::new(n, indent)), len, false)
            }
            ("maximum", true) => {
                let (n, len) = take_number(&self.src[self.index..])?;
                (Token::Maximum(Indented::new(n, indent)), len, false)
            }
            ("multipleOf", true) => {
                let (n, len) = take_number(&self.src[self.index..])?;
                (Token::MultipleOf(Indented::new(n, indent)), len, false)
            }
            ("exclusiveMinimum", true) => {
                let (n, len) = take_number(&self.src[self.index..])?;
                (Token::ExclusiveMinimum(Indented::new(n, indent)), len, false)
            }
            ("exclusiveMaximum", true) => {
                let (n, len) = take_number(&self.src[self.index..])?;
                (Token::ExclusiveMaximum(Indented::new(n, indent)), len, false)
            }
            ("properties", true) => {
                let (lit, len, comment) = maybe_take_value_or_definite(&self.src[self.index..], indent, stored, Literal::new)?;
                (Token::Properties(Indented::new(lit, indent)), len, false)
            }
            ("$ref", true) => {
                let (r, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;

                let b = match r {
                    CollectionOr::Empty => None,
                    CollectionOr::Value(v) => Some(DefinitiveOr::new(v, |s| MaybeQuoted::new(Reference::new(s)))),
                    CollectionOr::Sequence => {
                        self.ctx = LCtx::sequence();
                        None
                    }
                    CollectionOr::Mapping => {
                        self.ctx = LCtx::mapping();
                        None
                    }
                    CollectionOr::Any => Some(DefinitiveOr::Definite(Definitive::Any)),
                    CollectionOr::QuotedValue(v) => Some(DefinitiveOr::Other(MaybeQuoted::quoted(v).map(|s| Reference::new(s)))),
                };
                (Token::Ref(Indented::new(b, indent)), len, comment)
            }
            ("uniqueItems", true) => {
                let (b, len, comment) = maybe_take_bool(&self.src[self.index..], indent, stored)?;
                (Token::UniqueItems(Indented::new(b, indent)), len, comment)
            }
            ("patternProperties", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::PatternProperties(Indent::new(indent)), len, comment)
            }
            ("pattern", true) => {
                let (val, len, comment) = maybe_take_value_or_definite(&self.src[self.index..], indent, stored, Pattern::new)?;
                (Token::Pattern(Indented::new(val, indent)), len, comment)
            }
            ("format", true) => {
                let (val, len, comment) = maybe_take_value_or_definite(&self.src[self.index..], indent, stored, Format::new)?;
                (Token::Format(Indented::new(val, indent)), len, comment)
            }
            ("oneOf", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::OneOf(Indent::new(indent)), len, comment)
            }
            ("anyOf", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::AnyOf(Indent::new(indent)), len, comment)
            }
            ("allOf", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::AllOf(Indent::new(indent)), len, comment)
            }
            ("examples", true) if indent == 0 => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                self.ctx = LCtx::Examples(indent, None);
                (Token::Examples, len, comment)
            }
            ("maintainers", true) if indent == 0 => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                self.ctx = LCtx::Maintainers(Default::default());
                (Token::Maintainers, 0, false)
            }
            ("$defs", true) if indent == 0 => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::Defs, len, comment)
            }
            ("$id", true) if indent == 0 => {
                let (id, len, comment) = maybe_take_value(&self.src[self.index..], indent, stored)?;
                (Token::Id(id.map(|mq| Id::new(mq.item))), len, comment)
            }
            ("include", true) => {
                let (t, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;
                let lit = match t {
                    CollectionOr::Empty => None,
                    CollectionOr::Sequence => {
                        self.ctx = LCtx::sequence();
                        None
                    }
                    CollectionOr::Mapping => {
                        self.ctx = LCtx::mapping();
                        None
                    }
                    CollectionOr::Any => todo!(),
                    CollectionOr::Value(v) => Some(MaybeQuoted::new(v)),
                    CollectionOr::QuotedValue(v) => Some(MaybeQuoted::quoted(v)),
                };

                self.include_indent = Some(indent);
                ((Token::Include(Indented::new(lit.map(|mq| mq.map(|lit| Include::new(lit))), indent)), len, comment))
            }
            ("name", true) if self.include_indent.is_some() => {
                let (inc, len, comment) = maybe_take_value(&self.src[self.index..], indent, stored)?;
                if let Some(name) = inc {
                    ((Token::IncludeName(Indented::new(name.map(|lit| Include::new(lit)), indent)), len, comment))
                } else {
                    todo!("missing name")
                }
            }
            ("property-blocklist", true) if self.include_indent.is_some() => {
                let (seq, len, comment) = maybe_start_sequence(&self.src[self.index..], indent, stored)?;

                if seq {
                    self.ctx = LCtx::sequence();
                }
                (Token::IncludePropertyBlocklist(Indent::new(indent)), len, comment)
            }
            ("property-allowlist", true) if self.include_indent.is_some() => {
                let (seq, len, comment) = maybe_start_sequence(&self.src[self.index..], indent, stored)?;

                if seq {
                    self.ctx = LCtx::sequence();
                }
                (Token::IncludePropertyAllowlist(Indent::new(indent)), len, comment)
            }
            ("bus", true) => {
                let (t, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;
                let lit = match t {
                    CollectionOr::Empty => None,
                    CollectionOr::Sequence => {
                        self.ctx = LCtx::sequence();
                        None
                    }
                    CollectionOr::Mapping => {
                        self.ctx = LCtx::mapping();
                        None
                    }
                    CollectionOr::Any => todo!(),
                    CollectionOr::Value(v) => Some(MaybeQuoted::new(v)),
                    CollectionOr::QuotedValue(v) => Some(MaybeQuoted::quoted(v)),
                };

                ((Token::Bus(Indented::new(lit.map(|mq| mq.map(|lit| Literal::new(lit))), indent)), len, comment))
            }
            ("on-bus", true) => {
                let (t, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;
                let lit = match t {
                    CollectionOr::Empty => None,
                    CollectionOr::Sequence => {
                        self.ctx = LCtx::sequence();
                        None
                    }
                    CollectionOr::Mapping => {
                        self.ctx = LCtx::mapping();
                        None
                    }
                    CollectionOr::Any => todo!(),
                    CollectionOr::Value(v) => Some(MaybeQuoted::new(v)),
                    CollectionOr::QuotedValue(v) => Some(MaybeQuoted::quoted(v)),
                };

                ((Token::OnBus(Indented::new(lit.map(|mq| mq.map(|lit| Literal::new(lit))), indent)), len, comment))
            }
            ("child-binding", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                ((Token::ChildBinding(Indent::new(indent)), len, comment))
            }
            ("$schema", true) if indent == 0 => {
                let (schema, len, comment) = maybe_take_value(&self.src[self.index..], indent, stored)?;
                (Token::Schema(schema.map(|mq| Schema::new(mq.item))), len, comment)
            }
            ("title", true) if indent == 0 => {
                let (kind, stored, len) = take_description(&self.src[self.index..])?;
                self.ctx = LCtx::MultilineTitle(kind, indent, stored, None);
                (Token::Title, len, false)
            }
            ("$nodename", true) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::NodeName(Indent::new(indent)), len, comment)
            }
            ("compatible", true) => {
                let (val, len, comment) = maybe_take_value(&self.src[self.index..], indent, stored)?;

                let comp = val.map(|res| {
                    let (quote, res) = res.into_parts();
                    DefinitiveOr::new(res, |r| MaybeQuoted::new_maybe_quoted(Literal::new(r), quote))
                });
                (Token::Compatible(Indented::new(comp, indent)), len, comment)
            }
            (name, colon) => {

                match Definitive::try_new(name).ok() {
                    Some(def) => {
                        if colon {
                            todo!()
                        }
                        (def.into_token(indent), 0, false)
                    }
                    None => {
                        if colon {
                            let (t, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;
                            let lit = match t {
                                CollectionOr::Empty => None,
                                CollectionOr::Sequence => {
                                    self.ctx = LCtx::sequence();
                                    None
                                }
                                CollectionOr::Mapping => {
                                    self.ctx = LCtx::mapping();
                                    None
                                }
                                CollectionOr::Any => todo!(),
                                CollectionOr::Value(v) => Some(MaybeQuoted::new(v)),
                                CollectionOr::QuotedValue(v) => Some(MaybeQuoted::quoted(v)),
                            };

                            let variant = check_variant_ident(name);
                            ((Token::Node(Indented::new(MaybeQuoted::new(Node::new_with_variant(name, lit, variant)), indent)), len, comment))
                        } else {
                            let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                            (Token::Item(Indented::new(MaybeQuoted::new_maybe_quoted(Item::new(name), quote), indent)), len, comment)
                        }
                    }
                }
            }
            /*
            (name, colon) if Definitive::try_new(name).is_ok() => {
                if colon {
                    todo!()
                }

                let tok = Definitive::try_new(name).unwrap().into_token(indent);
                (tok, 0, false)
            }
            (name, true) => {
                let (t, len, comment) = take_value_or_start_collection(&self.src[self.index..], indent, stored)?;
                let lit = match t {
                    CollectionOr::Empty => None,
                    CollectionOr::Sequence => {
                        self.ctx = LCtx::Sequence(false);
                        None
                    }
                    CollectionOr::Mapping => {
                        self.ctx = LCtx::Mapping(false);
                        None
                    }
                    CollectionOr::Any => todo!(),
                    CollectionOr::Value(v) => Some(MaybeQuoted::new(v)),
                    CollectionOr::QuotedValue(v) => Some(MaybeQuoted::quoted(v)),
                };

                ((Token::Node(Indented::new(MaybeQuoted::new(Node::new(name, lit)), indent)), len, comment))
            }
            (name, false) => {
                let (len, comment) = expect_empty_until_eol(&self.src[self.index..])?;
                (Token::Item(Indented::new(MaybeQuoted::new_maybe_quoted(Item::new(name), quote), indent)), len, comment)
            }
            */
        };

        self.index += len;
        self.store_comment(comment);
        Ok(tok)
    }
}

#[derive(Debug)]
enum DescriptionKind {
    Plain,
    Unsure,
    SingleQuoted(bool),
    DoubleQuoted(bool),
    Folded(Chomping),
    Literal(Chomping),
}

#[derive(Debug)]
enum Chomping {
    Clip,
    Strip,
    Keep,
}

use lex::*;

mod lex {
    pub(crate) fn take_whitespace(data: &str) -> usize {
        let mut chars = data.chars();
        let mut idx = 0;
        while let Some(ch) = chars.next() {
            if ch.is_whitespace() && ch != '\n' {
                idx += ch.len_utf8();
            } else {
                break;
            }
        }
        idx
    }

    pub(crate) fn take_whitespace_ignore_newline(data: &str) -> usize {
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

    pub(crate) fn take_indent(data: &str) -> usize {
        take_whitespace(data)
    }

    //for some keywords that are used as an identifier,
    //ex: $id, title, maintainers, etc. theres a trailing colon,
    //but there can be an arbitrary amount of whitespace before it.
    pub(crate) fn take_colon(data: &str) -> Result<usize, ()> {
        let len = take_whitespace(data);

        if Some(':') == data[len..].chars().next() {
            Ok(len + 1)
        } else {
            todo!()
        }
    }

    pub(crate) fn take_until_colon<'a>(data: &'a str) -> Result<(&'a str, usize), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut has_colon = false;
        let mut idx = 0;

        while let Some(ch) = chars.next() {
            match ch {
                ':' => {
                    has_colon = true;
                    break;
                }
                '\n' => {
                    println!("{:?}", &data[..idx]);
                    todo!("unexpected eol")
                }
                ch if ch.is_whitespace() => {
                    if end_idx.is_none() {
                        end_idx = Some(idx);
                    }
                }
                _ => (),
            }
            idx += ch.len_utf8();
        }

        if !has_colon {
            todo!()
        }

        let name = &data[..end_idx.unwrap_or(idx)];

        Ok((name, idx + 1))
    }

    pub(crate) fn take_until_colon_or_newline<'a>(data: &'a str) -> Result<(&'a str, usize, bool, bool), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut has_colon = false;
        let mut trailing_comment = false;
        let mut has_ws = false;
        let mut idx = 0;

        while let Some(ch) = chars.next() {
            match ch {
                ':' => {
                    has_colon = true;
                    idx += 1;
                    break;
                }
                '\n' => {
                    idx += 1;
                    break
                }
                '#' if has_ws => {
                    trailing_comment = true;
                    break;
                }
                ch if ch.is_whitespace() => {
                    has_ws = true;
                }
                _ => {
                    end_idx = Some(idx + ch.len_utf8());
                    has_ws = false;
                }
            }
            idx += ch.len_utf8();
        }


        let name = &data[..end_idx.unwrap_or(idx)];
        Ok((name, idx + 1, has_colon, trailing_comment))
    }

    pub(crate) fn take_until_colon_quoted<'a>(data: &'a str, quote: char) -> Result<(&'a str, usize), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut idx = 0;

        let mut escaped = false;

        let mut has_colon = false;

        while let Some(ch) = chars.next() {
            match ch {
                ':' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            has_colon = true;
                            break;
                        } else {
                            todo!()
                        }
                    }
                    if end_idx.is_some() {
                        has_colon = true;
                        break;
                    }
                }
                '\'' if quote == '\'' => escaped = !escaped,
                '\\' if quote == '"' => escaped = !escaped,

                '\n' => todo!("unexpected eol"),

                ch if ch == quote => {
                    if !escaped {
                        match end_idx {
                            Some(_) => todo!(),
                            None => end_idx = Some(idx),
                        }
                    }
                    escaped = false;
                }
                ch if ch.is_whitespace() => {
                    if quote == '\'' && escaped {
                        end_idx = Some(idx - 1);
                    }
                    escaped = false;
                }
                _ => {
                    if quote == '\'' && escaped {
                        todo!()
                    }
                    escaped = false;
                }
            }
            idx += ch.len_utf8();
        }

        if !has_colon {
            todo!()
        }

        if let Some(end) = end_idx {
            let name = &data[..end];
            Ok((name, idx + 1))
        } else {
            todo!()
        }
    }

    pub(crate) fn take_until_colon_or_newline_quoted<'a>(data: &'a str, quote: char) -> Result<(&'a str, usize, bool, bool), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut idx = 0;

        let mut escaped = false;

        let mut has_colon = false;
        let mut has_ws = false;
        let mut trailing_comment = false;

        while let Some(ch) = chars.next() {
            match ch {
                '#' if !escaped && has_ws && end_idx.is_some() => {
                    trailing_comment = true;
                    break;
                }
                ':' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            has_colon = true;
                            break;
                        } else {
                            todo!()
                        }
                    }
                    if end_idx.is_some() {
                        has_colon = true;
                        break;
                    }
                }
                '\n' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            break;
                        }
                    }
                    if end_idx.is_some() {
                        break;
                    }
                }
                '\'' if quote == '\'' => {
                    escaped = !escaped;
                    has_ws = false;
                }
                '\\' if quote == '"' => {
                    escaped = !escaped;
                    has_ws = false;
                }
                ch if ch == quote => {
                    if !escaped {
                        match end_idx {
                            Some(_) => todo!(),
                            None => end_idx = Some(idx),
                        }
                    }
                    escaped = false;
                    has_ws = false;
                }
                ch if ch.is_whitespace() => {
                    if quote == '\'' && escaped {
                        end_idx = Some(idx - 1);
                    }
                    escaped = false;
                    has_ws = true;
                }
                _ => {
                    if quote == '\'' && escaped {
                        todo!()
                    }
                    escaped = false;
                    has_ws = false;
                }
            }
            idx += ch.len_utf8();
        }

        if let Some(end) = end_idx {
            let name = &data[..end];
            Ok((name, idx + 1, has_colon, trailing_comment))
        } else {
            todo!()
        }
    }

    pub(crate) fn take_until_colon_with_item_maybe_quoted<'a>(data: &'a str, parent_indent: usize) -> Result<(&'a str, Option<char>, usize, bool, usize, bool, bool), ()> {
        let whitespace = take_whitespace(data);

        match data[whitespace..].chars().next() {
            Some(ch @ ('\'' | '"')) => take_until_colon_with_item_quoted(&data[whitespace + 1..], ch).map(|(name, len, has_colon, start, comment)| (name, Some(ch), len + whitespace + 1, has_colon, parent_indent + 1 + start + whitespace + 1, comment, false)),
            Some('#') => Ok(("", None, whitespace, false, 0, false, true)),
            Some('\n') => take_until_colon_with_item_maybe_quoted_after_newline(&data[whitespace + 1..], parent_indent).map(|(name, quote, len, has_colon, indent, comment)| (name, quote, len + whitespace + 1, has_colon, indent, comment, false)),
            Some(_) => take_until_colon_with_item(&data[whitespace..]).map(|(name, len, has_colon, start, comment)| (name, None, len + whitespace, has_colon, parent_indent + 1 + start + whitespace, comment, false)),
            None => todo!()
        }
    }

    fn take_until_colon_with_item_maybe_quoted_after_newline<'a>(data: &'a str, parent_indent: usize) -> Result<(&'a str, Option<char>, usize, bool, usize, bool), ()> {
        let indent = take_indent(data);
        if indent <= parent_indent {
            todo!("empty item?");
        }

        match data[indent..].chars().next() {
            Some(ch @ ('\'' | '"')) => {
                let (res, len, has_colon, _, comment) = take_until_colon_with_item_quoted(&data[indent + 1..], ch)?;
                Ok((res, Some(ch), indent + 1 + len, has_colon, indent, comment))
            }
            Some(_) => {
                let (res, len, has_colon, _, comment) = take_until_colon_with_item(&data[indent..])?;
                Ok((res, None, indent + len, has_colon, indent, comment))
            }
            None | Some('\n') => todo!(),
        }
    }

    pub(crate) fn take_until_colon_with_item_quoted<'a>(data: &'a str, quote: char) -> Result<(&'a str, usize, bool, usize, bool), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut start_idx = None;
        let mut idx = 0;
        let mut has_colon = false;
        let mut escaped = false;

        let mut trailing_comment = false;
        let mut has_ws = false;

        while let Some(ch) = chars.next() {
            match ch {
                '#' if end_idx.is_some() => {
                    trailing_comment = true;
                    break;
                }
                ':' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            has_colon = true;
                            break;
                        } else {
                            todo!()
                        }
                    }
                    if end_idx.is_some() {
                        has_colon = true;
                        break;
                    }
                }
                '\'' if quote == '\'' => {
                    escaped = !escaped;
                    has_ws = false;
                }
                '\\' if quote == '"' => {
                    escaped = !escaped;
                    has_ws = false;
                }
                '\n' => break,
                ch if ch == quote => {
                    if !escaped {
                        match end_idx {
                            Some(_) => todo!(),
                            None => end_idx = Some(idx),
                        }
                    }
                    escaped = false;
                    has_ws = false;
                }
                ch if ch.is_whitespace() => has_ws = true,
                _ => {
                    if start_idx.is_none() {
                        start_idx = Some(idx);
                    }
                    escaped = false;
                    has_ws = false;
                }
            }
            idx += ch.len_utf8();
        }

        if let Some(start) = start_idx {
            let end = end_idx.unwrap_or(idx);
            let name = &data[start..end];
            Ok((name, idx, has_colon, start, trailing_comment))
        } else {
            todo!()
        }
    }

    pub(crate) fn take_until_colon_with_item<'a>(data: &'a str) -> Result<(&'a str, usize, bool, usize, bool), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut start_idx = None;
        let mut idx = 0;
        let mut has_colon = false;

        let mut has_ws = false;
        let mut trailing_comment = false;

        while let Some(ch) = chars.next() {
            match ch {
                '#' if has_ws => {
                    trailing_comment = true;
                    break;
                }
                ':' => {
                    has_colon = true;
                    break;
                }
                '\n' => break,
                ch if ch.is_whitespace() => {
                    /*
                    if start_idx.is_some() && end_idx.is_none() {
                        end_idx = Some(idx);
                    }
                    */
                    has_ws = true;
                }
                _ => {
                    if start_idx.is_none() {
                        start_idx = Some(idx);
                    }
                    end_idx = Some(idx + ch.len_utf8());
                    has_ws = false;
                }
            }
            idx += ch.len_utf8();
        }

        if let Some(start) = start_idx {
            let end = end_idx.unwrap_or(idx);
            let name = &data[start..end];
            Ok((name, idx, has_colon, start, trailing_comment))
        } else {
            todo!()
        }
    }

    pub(crate) fn take_sequence_item<'a>(data: &'a str) -> Result<(&'a str, usize), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut idx = 0;

        let mut has_end = false;

        let mut has_newline = false;

        while let Some(ch) = chars.next() {
            match ch {
                ',' | ']' => {
                    has_end = true;
                    break;
                }
                '\n' => {
                    //this exists on pinctrl/brcm,brcm,bcm11351-pinctrl.yaml, ~line 88 & 89
                    has_newline = true;
                }
                ch if ch.is_whitespace() => (),
                _ => {
                    end_idx = Some(idx + ch.len_utf8());

                    if has_newline {
                        println!("FIXME: this might be an error with the devicetree bindings. check to see if the results are accidentally concatenated.");
                    }
                }
            }
            idx += ch.len_utf8();
        }

        if !has_end {
            todo!()
        }

        let end = end_idx.unwrap_or(idx);
        let name = &data[..end];

        Ok((name, idx))
    }

    pub(crate) fn take_sequence_item_quoted<'a>(data: &'a str, quote: char) -> Result<(&'a str, usize), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut idx = 0;

        let mut escaped = false;

        let mut has_end = false;

        while let Some(ch) = chars.next() {
            match ch {
                ',' | ']' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            has_end = true;
                            break;
                        } else {
                            todo!()
                        }
                    }
                    if end_idx.is_some() {
                        has_end = true;
                        break;
                    }
                }
                '\'' if quote == '\'' => escaped = !escaped,
                '\\' if quote == '"' => escaped = !escaped,

                '\n' => todo!("unexpected eol"),

                ch if ch == quote => {
                    if !escaped {
                        match end_idx {
                            Some(_) => todo!(),
                            None => end_idx = Some(idx),
                        }
                    }
                    escaped = false;
                }
                ch if ch.is_whitespace() => {
                    if quote == '\'' && escaped {
                        end_idx = Some(idx - 1);
                    }
                    escaped = false;
                }
                _ => {
                    if quote == '\'' && escaped {
                        todo!()
                    }
                    escaped = false;
                }
            }
            idx += ch.len_utf8();
        }

        if !has_end {
            todo!()
        }

        if let Some(end) = end_idx {
            let name = &data[..end];
            Ok((name, idx + 1))
        } else {
            todo!()
        }
    }

    pub(crate) fn take_mapping_item<'a>(data: &'a str) -> Result<(&'a str, Option<MaybeQuoted<&'a str>>, usize), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut idx = 0;

        let mut has_end = false;
        let mut has_colon = false;

        let mut value = None;
        
        let mut took_value = false;

        while let Some(ch) = chars.next() {
            match ch {
                ',' | '}' => {
                    has_end = true;
                    break;
                }
                ':' => {
                    if took_value {
                        todo!()
                    }
                    if has_colon {
                        todo!()
                    }
                    has_colon = true
                }
                '\n' => todo!("unexpected eol"),
                ch if ch.is_whitespace() => {
                    //end_idx = Some(idx);
                }
                _ if has_colon => {

                    if took_value {
                        todo!()
                    }
                    let (mq, len) = take_mapping_value_mq(&data[idx..])?;
                    value = mq;
                    idx += len;
                    chars = data[idx..].chars();
                    took_value = true;
                    continue;
                }
                _ => end_idx = Some(idx + ch.len_utf8()),
            }
            idx += ch.len_utf8();
        }

        if !has_end {
            todo!()
        }

        let end = end_idx.unwrap_or(idx);
        let name = &data[..end];

        Ok((name, value, idx))
    }



    pub(crate) fn take_mapping_item_quoted<'a>(data: &'a str, quote: char) -> Result<(&'a str, Option<MaybeQuoted<&'a str>>, usize), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut idx = 0;

        let mut escaped = false;

        let mut has_colon = false;
        let mut has_end = false;

        let mut value = None;

        while let Some(ch) = chars.next() {
            match ch {
                ',' | '}' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            has_end = true;
                            break;
                        } else {
                            todo!()
                        }
                    }
                    if end_idx.is_some() {
                        has_end = true;
                        break;
                    }
                }
                ':' => {
                    if (quote == '\'' && escaped) || end_idx.is_some() {
                        has_colon = true;
                    }
                    escaped = false;
                }
                '\'' if quote == '\'' => escaped = !escaped,
                '\\' if quote == '"' => escaped = !escaped,

                '\n' => todo!("unexpected eol"),

                ch if ch.is_whitespace() => {
                    if quote == '\'' && escaped {
                        end_idx = Some(idx - 1);
                    }
                    escaped = false;
                }
                _ if has_colon => {
                    let (mq, len) = take_mapping_value_mq(&data[idx..])?;
                    value = mq;
                    idx += len;
                    chars = data[idx..].chars();
                    continue;
                }
                ch if ch == quote => {
                    if !escaped {
                        match end_idx {
                            Some(_) => {
                                if has_colon {

                                } else {
                                    todo!()
                                }
                            },
                            None => end_idx = Some(idx),
                        }
                    }
                    escaped = false;
                }
                _ => {
                    if quote == '\'' && escaped {
                        todo!()
                    }
                    escaped = false;
                }
            }
            idx += ch.len_utf8();
        }

        if !has_end {
            todo!()
        }

        if let Some(end) = end_idx {
            let name = &data[..end];
            Ok((name, value, idx + 1))
        } else {
            todo!()
        }
    }

    fn take_mapping_value_mq<'a>(data: &'a str) -> Result<(Option<MaybeQuoted<&'a str>>, usize), ()> {
        match data.chars().next() {
            Some('}' | ',') => Ok((None, 0)),
            Some(ch @ ('\'' | '"')) => {
                let (quoted, len) = take_mapping_value_quoted(&data[1..], ch)?;
                Ok((Some(MaybeQuoted::new_with_char(quoted, ch)), len))
            }
            Some(_) => {
                let (val, len) = take_mapping_value(data);
                Ok((Some(MaybeQuoted::new(val)), len))
            }
            None => todo!()
        }
    }

    fn take_mapping_value_quoted<'a>(data: &'a str, quote: char) -> Result<(&'a str, usize), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut idx = 0;

        let mut escaped = false;

        let mut has_end = false;

        while let Some(ch) = chars.next() {
            match ch {
                '}' | ',' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            has_end = true;
                            break;
                        } else {
                            todo!()
                        }
                    }
                    if end_idx.is_some() {
                        has_end = true;
                        break;
                    }
                }
                '\'' if quote == '\'' => escaped = !escaped,
                '\\' if quote == '"' => escaped = !escaped,

                ch if ch == quote => {
                    if !escaped {
                        match end_idx {
                            Some(_) => todo!(),
                            None => end_idx = Some(idx),
                        }
                    }
                    escaped = false;
                }
                ch if ch.is_whitespace() => {
                    if quote == '\'' && escaped {
                        end_idx = Some(idx - 1);
                    }
                    escaped = false;
                }
                _ => {
                    if quote == '\'' && escaped {
                        todo!()
                    }
                    escaped = false;
                }
            }
            idx += ch.len_utf8();
        }

        if !has_end {
            if quote == '\'' && escaped {
                end_idx = Some(idx - 1);
            } else if quote == '"' && end_idx.is_some() {

            } else {
                todo!()
            }
        }

        if let Some(end) = end_idx {
            let name = &data[..end];
            Ok((name, idx + 1))
        } else {
            todo!()
        }

    }

    fn take_mapping_value<'a>(data: &'a str) -> (&'a str, usize) {
        let mut chars = data.chars();
        let mut idx = 0;
        let mut end_idx = None;

        while let Some(ch) = chars.next() {
            match ch {
                '}' | ',' => {
                    break;
                }
                ch if ch.is_whitespace() => {
                    if end_idx.is_none (){
                        end_idx = Some(idx);
                    }
                }
                _ => (),
            }
            idx += ch.len_utf8();
        }

        (&data[..end_idx.unwrap_or(idx)], idx)
    }

    use crate::bindings::token::{Number, Type, Literal};

    pub(crate) fn expect_empty_until_eol(data: &str) -> Result<(usize, bool), ()> {
        let mut chars = data.chars();
        let mut idx = 0;
        let mut has_ws = false;
        while let Some(ch) = chars.next() {
            match ch {
                '\n' => return Ok((idx + 1, false)),
                ch if ch.is_whitespace() => {
                    has_ws = true;
                },
                '#' if has_ws => {
                    return Ok((idx, true))
                }
                ch => todo!("unexpected char {ch}"),
            }
            idx += ch.len_utf8();
        }
        Ok((idx, false))
    }

    pub(crate) fn maybe_start_sequence<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(bool, usize, bool), ()> {
        let mut chars = data.chars();
        let mut idx = 0;
        while let Some(ch) = chars.next() {
            match ch {
                '\n' => {
                    let (seq, len, comment) = maybe_start_sequence_after_newline(&data[idx + 1..], parent_indent, stored)?;
                    return Ok((seq, idx + 1 + len, comment))
                }
                '#' => return Ok((false, idx, true)),
                '[' => return Ok((true, idx + 1, false)),
                ch if ch.is_whitespace() => (),
                ch => todo!("unexpected char {ch}"),
            }
            idx += ch.len_utf8();
        }
        Ok((false, idx, false))
    }

    fn maybe_start_sequence_after_newline<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(bool, usize, bool), ()> {
        let indent = take_whitespace(data);
        match data[indent..].chars().next() {
            Some('\n') | None => Ok((false, indent + 1, false)),
            Some('[') => {
                if indent <= parent_indent {
                    todo!()
                }
                Ok((true, indent + 1, false))
            }
            Some('#') => (Ok((false, indent, true))),
            Some(_) => {
                *stored = Some((indent, None));
                Ok((false, indent, false))
            }
        }
    }

    pub(crate) fn maybe_take_value<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(Option<MaybeQuoted<&'a str>>, usize, bool), ()> {
        let ws = take_whitespace(data);

        let (tok, len, comment) = match data[ws..].chars().next() {
            Some(ch @ ('\'' | '"')) => {
                let (val, len, comment) = take_value_after_colon_quoted(&data[ws + 1..], ch)?;
                (Some(MaybeQuoted::new_with_char(val, ch)), 1 + len, false)
            }
            Some('\n') => {
                let (res, len, comment) = maybe_take_value_after_newline(&data[ws + 1..], parent_indent, stored)?;
                (res, len, comment)
            }
            Some('#') => {
                (None, 0, true)
            }
            Some(_) => {
                let (val, len, comment) = take_value_after_colon(&data[ws..]);
                (Some(MaybeQuoted::new(val)), len, comment)
            }
            None => (None, 1, false)
        };
        Ok((tok, len + ws, comment))
    }

        use super::DefinitiveOr;
    pub(crate) fn maybe_take_value_or_definite<'a, T>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>, f: impl FnOnce(&'a str) -> T) -> Result<(Option<DefinitiveOr<MaybeQuoted<T>>>, usize, bool), ()> {
        let (res, len, comment) = maybe_take_value(data, parent_indent, stored)?;
        let comp = res.map(|res| {
            let (quote, res) = res.into_parts();
            DefinitiveOr::new(res, |res| MaybeQuoted::new_maybe_quoted(f(res), quote))
        });
        Ok((comp, len, comment))
    }

    fn maybe_take_value_or_start_collection_after_newline<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(CollectionOr<&'a str>, usize, bool), ()> {
        let indent = take_indent(data);

        Ok(match data[indent..].chars().next() {
            Some('#' | '-') => {
                //we already know that these wont be valid values,
                //save the indent for the next round.
                *stored = Some((indent, None));
                (CollectionOr::Empty, indent + 1, false)
            }
            Some('[') => {
                //both of these indents should be greater than
                if indent <= parent_indent {
                    todo!()
                }
                (CollectionOr::Sequence, indent + 2, false)
            }
            Some('{') => {
                if indent <= parent_indent {
                    todo!()
                }
                (CollectionOr::Mapping, indent + 2, false)
            }
            Some('\n') => {
                (CollectionOr::Empty, indent + 1, false)
            }
            Some(ch @ ('\'' | '"')) if indent > parent_indent => {
                let (res, len, colon, comment) = take_until_colon_or_newline_quoted(&data[indent + 1..], ch)?;

                let quoted = Quoted::new(res, ch);
                if colon {
                    *stored = Some((indent, Some(MaybeQuoted::quoted(quoted))));
                    (CollectionOr::Empty, indent + len + 1, false)
                } else {
                    (CollectionOr::QuotedValue(quoted), indent + len, comment)
                }
            }
            Some(_) if indent > parent_indent => {
                let (res, len, colon, comment) = take_until_colon_or_newline(&data[indent..])?;

                if colon {
                    *stored = Some((indent, Some(MaybeQuoted::new(res))));
                    (CollectionOr::Empty, indent + len, false)
                } else {
                    (CollectionOr::Value(res), indent + len, comment)
                }
            }
            _ => {
                *stored = Some((indent, None));
                (CollectionOr::Empty, indent, false)
            }
        })
    }


    fn maybe_take_value_after_newline<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(Option<MaybeQuoted<&'a str>>, usize, bool), ()> {
        let indent = take_indent(data);

        Ok(match data[indent..].chars().next() {
            Some('#' | '-') => {
                //we already know that these wont be valid values,
                //save the indent for the next round.
                *stored = Some((indent, None));
                (None, indent + 1, false)
            }
            Some('[' | '{') => todo!("didnt expect collection"),
            Some('\n') => (None, indent + 1, false),
            Some(ch @ ('\'' | '"')) if indent > parent_indent => {
                let (res, len, colon, comment) = take_until_colon_or_newline_quoted(&data[indent + 1..], ch)?;

                let quoted = Quoted::new(res, ch);
                if colon {
                    *stored = Some((indent, Some(MaybeQuoted::quoted(quoted))));
                    (None, indent + len + 1, false)
                } else {
                    (Some(MaybeQuoted::quoted(quoted)), indent + len, comment)
                }
            }
            Some(_) if indent > parent_indent => {
                let (res, len, colon, comment) = take_until_colon_or_newline(&data[indent..])?;

                if colon {
                    *stored = Some((indent, Some(MaybeQuoted::new(res))));
                    (None, indent + len, false)
                } else {
                    (Some(MaybeQuoted::new(res)), indent + len, comment)
                }
            }
            _ => {
                *stored = Some((indent, None));
                (None, indent, false)
            }
        })
    }

    use crate::bindings::lexer::MaybeQuoted;

    pub(crate) fn take_literal<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(Option<MaybeQuoted<Literal<'a>>>, usize, bool), ()> {
        maybe_take_value(data, parent_indent, stored)
            .map(|(l, s, b)| (l.map(|mq| 
                                 mq.map(|str| Literal::new(str))), s, b))
    }

    use crate::bindings::lexer::Quoted;

    #[derive(Debug)]
    pub enum CollectionOr<T> {
        Sequence,
        Mapping,
        Any,
        Value(T),
        QuotedValue(Quoted<T>),
        Empty,
    }

    impl <T> CollectionOr<T> {
        pub(crate) fn map<U>(self, f: impl FnOnce(T) -> U) -> CollectionOr<U> {
            match self {
                Self::Sequence => CollectionOr::Sequence,
                Self::Mapping => CollectionOr::Mapping,
                Self::Any => CollectionOr::Any,
                Self::Value(t) => CollectionOr::Value(f(t)),
                Self::QuotedValue(Quoted { quote, item}) => CollectionOr::QuotedValue(Quoted::new(f(item), quote)),
                Self::Empty => CollectionOr::Empty,
            }
        }
    }

    pub(crate) fn take_value_or_start_collection<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(CollectionOr<&'a str>, usize, bool), ()> {
        let ws = take_whitespace(data);
        let (tok, len, comment) = match data[ws..].chars().next() {
            Some(ch @ ('\'' | '"')) => {
                let (val, len, comment) = take_value_after_colon_quoted(&data[ws + 1..], ch)?;
                (CollectionOr::QuotedValue(Quoted::new(val, ch)), 1 + len, comment)
            }
            Some('#') => (CollectionOr::Empty, 0, false),
            Some('[') => (CollectionOr::Sequence, 1, false),
            Some('{') => {
                if Some('}') == data[ws + 1..].chars().next() {
                    (CollectionOr::Any, 2, false)
                } else {
                    (CollectionOr::Mapping, 1, false)
                }
            }
            Some('\n') | None => {
                let (res, len, comment) = maybe_take_value_or_start_collection_after_newline(&data[ws + 1..], parent_indent, stored)?;
                (res, len, comment)
            }
            Some(_) => {
                let (val, len, comment) = take_value_after_colon(&data[ws..]);
                (CollectionOr::Value(val), len, comment)
            }
        };
        Ok((tok, len + ws, comment))
    }

    fn take_value_after_colon<'a>(data: &'a str) -> (&'a str, usize, bool) {
        let mut chars = data.chars();
        let mut idx = 0;
        let mut end_idx = None;
        let mut has_ws = false;

        let mut trailing_comment = false;

        while let Some(ch) = chars.next() {
            match ch {
                '\n' => {
                    break;
                }
                ch if ch.is_whitespace() => {
                    has_ws = true;
                }
                '#' if has_ws => {
                    trailing_comment = true;
                    break;
                }
                _ => {
                    end_idx = Some(idx + ch.len_utf8());
                    has_ws = false;
                }
            }
            idx += ch.len_utf8();
        }

        (&data[..end_idx.unwrap_or(idx)], idx, trailing_comment)
    }

    fn take_value_after_colon_quoted<'a>(data: &'a str, quote: char) -> Result<(&'a str, usize, bool), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut idx = 0;

        let mut escaped = false;
        let mut has_end = false;

        let mut has_ws = false;
        let mut trailing_comment = false;

        while let Some(ch) = chars.next() {
            match ch {
                '\n' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            has_end = true;
                            break;
                        }
                    }
                    if end_idx.is_some() {
                        has_end = true;
                        break;
                    }
                    has_ws = false;
                }
                '\'' if quote == '\'' => {
                    escaped = !escaped;
                    has_ws = false;
                }
                '\\' if quote == '"' => {
                    escaped = !escaped;
                    has_ws = false;
                }

                ch if ch == quote => {
                    if !escaped {
                        match end_idx {
                            Some(_) => todo!(),
                            None => end_idx = Some(idx),
                        }
                    }
                    has_ws = false;
                    escaped = false;
                }
                ch if ch.is_whitespace() => {
                    if quote == '\'' && escaped {
                        end_idx = Some(idx - 1);
                    } else if !escaped {
                        has_ws = true
                    }
                    escaped = false;
                }
                '#' if !escaped && has_ws && end_idx.is_some() => {
                    trailing_comment = true;
                    has_end = true;
                    break;
                }
                _ => {
                    if quote == '\'' && escaped {
                        todo!()
                    }
                    has_ws = false;
                    escaped = false;
                }
            }
            idx += ch.len_utf8();
        }

        if !has_end {
            if quote == '\'' && escaped {
                end_idx = Some(idx - 1);
            } else if quote == '"' && end_idx.is_some() {

            } else {
                todo!()
            }
        }

        if let Some(end) = end_idx {
            let name = &data[..end];
            Ok((name, idx + 1, trailing_comment))
        } else {
            todo!()
        }

    }

    pub(crate) fn take_number<'a>(data: &'a str) -> Result<(DefinitiveOr<Number<'a>>, usize), ()> {
        let (res, len) = take_after_colon(data)?;
        Ok((DefinitiveOr::new(res, |s| Number::new(res)), len))
    }

    pub(crate) fn maybe_take_number<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(Option<DefinitiveOr<Number<'a>>>, usize, bool), ()> {
        maybe_take_value(data, parent_indent, stored)
            .map(|(o, l, b)| (o.map(|mq| {
                if mq.quote.is_some() {
                    todo!()
                }
                DefinitiveOr::new(mq.item, Number::new)
            }), l, b))
    }

    pub(crate) fn take_type<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(Option<Type<'a>>, usize, bool), ()> {
        maybe_take_value(data, parent_indent, stored)
            .map(|(l, s, b)| (l.map(|mq| {
                if mq.quote.is_some() {
                    todo!()
                }
                Type::new(mq.item)
            }), s, b))
    }

    pub(crate) fn take_bool<'a>(data: &'a str) -> Result<(Definitive, usize), ()> {
        let (b, len) = take_after_colon(data)?;

        if let Ok(def) = Definitive::try_new(b) {
            Ok((def, len))
        } else {
            todo!()
        }
    }

    use super::Definitive;
    pub(crate) fn maybe_take_bool<'a>(data: &'a str, parent_indent: usize, stored: &mut Option<(usize, Option<MaybeQuoted<&'a str>>)>) -> Result<(Option<Definitive>, usize, bool), ()> {
        let (lit, s, b) = maybe_take_value(data, parent_indent, stored)?;

        let def = if let Some(d) = lit {
            if let Ok(def) = Definitive::try_new(d.item) {
                Some(def)
            } else {
                println!("{d:?}");
                todo!()
            }
        } else {
            None
        };
        Ok((def, s, b))
    }


    fn take_after_colon<'a>(data: &'a str) -> Result<(&'a str, usize), ()> {
        let line = data.lines().next().unwrap_or("");
        let after = line.trim();

        if after.len() == 0 {
            todo!()
        }

        let len = line.len() + 1;

        Ok((after, len))
    }

    use super::{DescriptionKind, Chomping};

    pub(crate) fn take_description<'a>(data: &'a str) -> Result<(DescriptionKind, Option<&'a str>, usize), ()> {
        let line = data.lines().next().unwrap_or("");
        let after = line.trim();

        let len = line.len() + 1;

        let (kind, stored) = match after {
            "" => (DescriptionKind::Unsure, None),
            "|" => (DescriptionKind::Literal(Chomping::Clip), None),
            "|-" => (DescriptionKind::Literal(Chomping::Strip), None),
            "|+" => (DescriptionKind::Literal(Chomping::Keep), None),
            ">" => (DescriptionKind::Folded(Chomping::Clip), None),
            ">-" => (DescriptionKind::Folded(Chomping::Strip), None),
            ">+" => (DescriptionKind::Folded(Chomping::Keep), None),
            other => {
                let mut rev = other.chars().rev();

                match other.chars().next() {
                    Some('\'') => match rev.next() {
                        Some('\'') if rev.next() != Some('\'') => (DescriptionKind::SingleQuoted(true), Some(&other[1..other.len() - 1])),
                        _ => (DescriptionKind::SingleQuoted(false), Some(&other[1..])),
                    }
                    Some('"') => match rev.next() {
                        Some('"') if rev.next() != Some('\\') => (DescriptionKind::DoubleQuoted(true), Some(&other[1..other.len() - 1])),
                        _ => (DescriptionKind::DoubleQuoted(false), Some(&other[1..])),
                    }
                    _ => (DescriptionKind::Plain, Some(other))
                }
            }
        };
        Ok((kind, stored, len))
    }

    pub(crate) fn take_maintainer<'a>(data: &'a str) -> Result<((Option<&'a str>, &'a str), usize), ()> {
        let mut chars = data.chars();

        let mut name_end_idx = None;
        let mut contact_end_idx = None;

        let mut idx = 0;

        while let Some(ch) = chars.next() {
            match ch {
                '<' => {
                    if name_end_idx.is_some() {
                        todo!()
                    }
                    name_end_idx = Some(idx)
                }
                '>' => {
                    if name_end_idx.is_none() {
                        todo!()
                    }
                    contact_end_idx = Some(idx);
                    break;
                }
                '\n' => todo!(),
                _ => (),
            }
            idx += ch.len_utf8();
        }

        match (name_end_idx, contact_end_idx) {
            (Some(name_end), Some(contact_end)) => {
                let name = data[..name_end].trim();
                let contact = data[name_end + 1..contact_end].trim();
                Ok(((Some(name), contact), idx + 1))
            }
            (Some(name_end), None) => {
                //this exists on input/syna,rmi4.yaml
                println!("FIXME: missing end of contact identifier `>`");

                let name = data[..name_end].trim();
                let contact = data[name_end + 1..].trim();

                Ok(((Some(name), contact), idx))
            }
            (None, None) => {
                let contact = data.trim();
                Ok(((None, contact), idx + 1))
            }
            o => todo!("{o:?}")
        }
    }

    pub(crate) fn take_description_line<'a>(data: &'a str, parent_indent: usize, first_indent: &mut Option<usize>, kind: &mut DescriptionKind) -> Result<(Option<(&'a str, Option<usize>)>, usize), ()> {
        let mut lines = data.lines();

        let line = match lines.next() {
            Some(l) => l,
            None => return Ok((None, 0)),
        };

        if line.trim().is_empty() {
            let mut newlines = 0;
            let mut len = line.len() + 1;

            let mut line = lines.next();

            while let Some(l) = line {
                if l.trim().is_empty() {
                    newlines += 1;
                    len += l.len() + 1;
                    line = lines.next();
                } else {
                    break;
                }
            }

            match line {
                None => {
                    if let DescriptionKind::Literal(Chomping::Keep) | DescriptionKind::Folded(Chomping::Keep) = kind {
                        return Ok((Some(("", Some(newlines))), len))
                    } else {
                        return Ok((None, len))
                    }
                }
                Some(l) => {
                    let indent = take_indent(l);


                    let has_line = match first_indent {
                        Some(i) if indent >= *i => true,
                        Some(i) if indent > parent_indent => {

                            todo!("weird formatting (1)")
                        }
                        None if indent > parent_indent => {
                            *first_indent = Some(indent);
                            true
                        }
                        _ => false,
                    };

                    if has_line {
                        let findent = first_indent.unwrap();
                        let line = &l[findent..];

                        match kind {
                            DescriptionKind::Unsure => {
                                let after = line.trim();
                                let out = match after.chars().next() {
                                    Some('\'') => {
                                        let mut rev = after.chars().rev();
                                        match rev.next() {
                                            Some('\'') if Some('\'') != rev.next() => {
                                                *kind = DescriptionKind::SingleQuoted(true);
                                                &after[1..after.len() - 1]
                                            }
                                            _ => {
                                                *kind = DescriptionKind::SingleQuoted(false);
                                                &after[1..]
                                            }
                                        }
                                    }
                                    Some('"') => {
                                        let mut rev = after.chars().rev();
                                        match rev.next() {
                                            Some('"') if Some('\\') != rev.next() => {
                                                *kind = DescriptionKind::SingleQuoted(true);
                                                &after[1..after.len() - 1]
                                            }
                                            _ => {
                                                *kind = DescriptionKind::SingleQuoted(false);
                                                &after[1..]
                                            }
                                        }
                                    }
                                    _ => {
                                        *kind = DescriptionKind::Plain;
                                        after
                                    }
                                };
                                return Ok((Some((out, None)), len + findent + line.len() + 1))
                            }
                            DescriptionKind::Plain => {
                                return Ok((Some((line.trim(), Some(newlines + 1))), len +findent + line.len() + 1))
                            }
                            DescriptionKind::SingleQuoted(_) => {
                                let after = line.trim();
                                let mut rev = after.chars().rev();

                                let out = match rev.next() {
                                    Some('\'') if Some('\'') != rev.next() => {
                                        *kind = DescriptionKind::SingleQuoted(true);
                                        &after[..after.len() - 1]
                                    }
                                    _ => after,

                                };
                                return Ok((Some((out, Some(newlines))), len +findent+ line.len() + 1))
                            }
                            DescriptionKind::DoubleQuoted(_) => {
                                let after = line.trim();
                                let mut rev = after.chars().rev();

                                let out = match rev.next() {
                                    Some('"') if Some('\\') != rev.next() => {
                                        *kind = DescriptionKind::SingleQuoted(true);
                                        &after[..after.len() - 1]
                                    }
                                    _ => after,

                                };
                                return Ok((Some((out, Some(newlines))), len +findent+ line.len() + 1))
                            }

                            DescriptionKind::Folded(_) => {
                                let out = line.trim_end();
                                return Ok((Some((out, Some(newlines + 1))), len +findent+ line.len() + 1))
                            }
                            DescriptionKind::Literal(_) => {
                                let out = line.trim_end();
                                return Ok((Some((out, Some(newlines + 2))), len +findent+ line.len() + 1))
                            }
                        }
                    } else {
                        if let DescriptionKind::Literal(Chomping::Keep) | DescriptionKind::Folded(Chomping::Keep) = kind {
                            return Ok((Some(("", Some(newlines + 1))), len))
                        } else {
                            return Ok((None, len))
                        }
                    }
                }
            }
        } else {
            let indent = take_indent(line);

            let has_line = match first_indent {
                Some(i) if indent >= *i => true,
                Some(i) if indent > parent_indent => {
                    todo!("weird formatting (2)")
                }
                None if indent > parent_indent => {
                    *first_indent = Some(indent);
                    true
                }
                _ => false,
            };

            if has_line {
                let findent = first_indent.unwrap();
                let line = &line[findent..];
                match kind {
                    DescriptionKind::Unsure => {
                        let after = line.trim();
                        let out = match after.chars().next() {
                            Some('\'') => {
                                let mut rev = after.chars().rev();
                                match rev.next() {
                                    Some('\'') if Some('\'') != rev.next() => {
                                        *kind = DescriptionKind::SingleQuoted(true);
                                        &after[1..after.len() - 1]
                                    }
                                    _ => {
                                        *kind = DescriptionKind::SingleQuoted(false);
                                        &after[1..]
                                    }
                                }
                            }
                            Some('"') => {
                                let mut rev = after.chars().rev();
                                match rev.next() {
                                    Some('"') if Some('\\') != rev.next() => {
                                        *kind = DescriptionKind::SingleQuoted(true);
                                        &after[1..after.len() - 1]
                                    }
                                    _ => {
                                        *kind = DescriptionKind::SingleQuoted(false);
                                        &after[1..]
                                    }
                                }
                            }
                            _ => {
                                *kind = DescriptionKind::Plain;
                                after
                            }
                        };
                        return Ok((Some((out, None)), findent + line.len() + 1))
                    }
                    DescriptionKind::Plain => {
                        return Ok((Some((line.trim(), None)), findent + line.len() + 1))
                    }
                    DescriptionKind::SingleQuoted(_) => {
                        let after = line.trim();
                        let mut rev = after.chars().rev();

                        let out = match rev.next() {
                            Some('\'') if Some('\'') != rev.next() => {
                                *kind = DescriptionKind::SingleQuoted(true);
                                &after[..after.len() - 1]
                            }
                            _ => after,

                        };
                        return Ok((Some((out, None)), findent + line.len() + 1))
                    }
                    DescriptionKind::DoubleQuoted(_) => {
                        let after = line.trim();
                        let mut rev = after.chars().rev();

                        let out = match rev.next() {
                            Some('"') if Some('\\') != rev.next() => {
                                *kind = DescriptionKind::SingleQuoted(true);
                                &after[..after.len() - 1]
                            }
                            _ => after,

                        };
                        return Ok((Some((out, None)), findent + line.len() + 1))
                    }

                    DescriptionKind::Folded(_) => {
                        let out = line.trim_end();
                        return Ok((Some((out, None)), findent + line.len() + 1))
                    }
                    DescriptionKind::Literal(_) => {
                        let out = line.trim_end();
                        return Ok((Some((out, Some(1))), findent + line.len() + 1))
                    }
                }
            } else {
                return Ok((None, 0))
            }
        }
    }

    pub(crate) fn take_maintainer_info<'a>(data: &'a str, quote: &mut Option<char>) -> Result<(MaybeQuoted<&'a str>, bool, usize, bool, bool), ()> {
        if data.chars().next() != Some('-') {
            todo!("bad char: {:?}", data.chars().next())
        }
        let ws = take_whitespace(&data[1..]);

        match data[1 + ws..].chars().next() {
            Some('<') => {
                let (contact, len, endl) = take_maintainer_email(&data[1 + ws + 1..], quote)?;
                Ok((MaybeQuoted::new(contact), false, 1 + ws + 1 + len, true, endl))
            }
            Some(full_ch @ ('\'' | '"')) => {
                if let Some(name_ch @ ('\'' | '"')) = data[1 + ws + 1..].chars().next() {
                    if full_ch == name_ch {
                        todo!()
                    }
                    let (res, len, endl) = take_maintainer_name_quoted(&data[1 + ws + 2..], name_ch)?;
                    *quote = Some(full_ch);

                    Ok((MaybeQuoted::new_with_char(res, name_ch), true, 1 + ws + 2 + len, false, endl))
                } else {
                    todo!()
                }
            }
            Some(_) => {
                let (res, len, endl) = take_maintainer_name_or_email(&data[1 + ws..])?;
                // since emails are forced by the schema,
                // if there is only one piece of contact info 
                // we presume it to be the email
                Ok((MaybeQuoted::new(res), !endl, 1 + ws + len, false, endl))
            }
            Some('\n') | None => todo!("no char"),
        }
    }

    fn take_maintainer_name_or_email(data: &str) -> Result<(&str, usize, bool), ()> {
        let mut chars = data.chars();
        let mut idx = 0;
        let mut end_idx = None;
        let mut endl = false;
        while let Some(ch) = chars.next() {
            match ch {
                '\n' => {
                    endl = true;
                    break;
                }
                '<' => break,
                ch if ch.is_whitespace() => (),
                _ => end_idx = Some(idx + ch.len_utf8()),
            }
            idx += ch.len_utf8();
        }
        let end = end_idx.unwrap_or(idx);

        let res = &data[..end];
        Ok((res, idx, endl))
    }

    fn take_maintainer_name_quoted(data: &str, quote: char) -> Result<(&str, usize, bool), ()> {
        let mut chars = data.chars();
        let mut end_idx = None;
        let mut idx = 0;
        let mut escaped = false;
        let mut endl = false;

        while let Some(ch) = chars.next() {
            match ch {
                '\n' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            endl = true;
                            break;
                        }
                    }
                    if end_idx.is_some() {
                        endl = true;
                        break;
                    }
                }
                ',' | '<' => {
                    if escaped {
                        if quote == '\'' {
                            end_idx = Some(idx - 1);
                            break;
                        } else {
                            todo!()
                        }
                    }
                    if end_idx.is_some() {
                        break;
                    }
                }
                '\'' if quote == '\'' => escaped = !escaped,
                '\\' if quote == '"' => escaped = !escaped,

                ch if ch == quote => {
                    if !escaped {
                        match end_idx {
                            Some(_) => todo!(),
                            None => end_idx = Some(idx),
                        }
                    }
                    escaped = false;
                }
                ch if ch.is_whitespace() => {
                    if quote == '\'' && escaped {
                        end_idx = Some(idx - 1);
                    }
                    escaped = false;
                }
                _ => {
                    if quote == '\'' && escaped {
                        todo!()
                    }
                    escaped = false;
                }
            }
            idx += ch.len_utf8();
        }

        if let Some(end) = end_idx {
            let name = &data[..end];
            Ok((name, idx, endl))
        } else {
            todo!()
        }
    }

    pub enum EmailOrComma<'a> {
        Email(&'a str),
        Comma
    }

    pub(crate) fn take_email_or_comma<'a>(data: &'a str, quote: &Option<char>) -> Result<(EmailOrComma<'a>, usize, bool), ()> {
        let ws = take_whitespace(data);

        let mut chars = data[ws..].chars();
        Ok(match chars.next() {
            Some(',') => (EmailOrComma::Comma, ws + 1, chars.next() == Some('\n')),
            Some('<') => {
                let (email, len, endl) = take_maintainer_email(&data[ws + 1..], quote)?;
                (EmailOrComma::Email(email), ws + len + 1, endl)
            }
            _ => todo!(),
        })
    }

    fn take_maintainer_email<'a>(data: &'a str, quote: &Option<char>) -> Result<(&'a str, usize, bool), ()> {
        let mut chars = data.chars();
        let mut idx = 0;
        let mut endl = false;
        let mut end_idx = None;
        let mut end_quote = false;

        while let Some(ch) = chars.next() {
            match ch {
                '<' => {
                    if end_idx.is_some() {
                        break
                    }else {
                        todo!()
                    }
                }
                '>' => {
                    if end_idx.is_some() {
                        todo!()
                    } else {
                        end_idx = Some(idx);
                    }
                }
                '\n' => {
                    endl = true;
                    break;
                }
                ',' => {
                    if end_idx.is_some() {
                        break
                    } else {
                        todo!()
                    }
                }
                ch if end_idx.is_some() && !ch.is_whitespace() => {
                    match quote {
                        Some(quote) if ch == *quote => {
                            //FIXME: this might be better as part of the ctx.
                            if end_quote {
                                todo!()
                            }
                            end_quote = true;
                        }
                        _ => todo!("unexpected char: {ch:?}"),
                    }
                }
                _ => (),
            }
            idx += ch.len_utf8();
        }

        let email = if let Some(end) = end_idx {
            &data[..end]
        } else {
            println!("FIXME: missing end of contact identifier `>`");
            &data[..idx]
        };

        Ok((email, idx, endl))
    }


    use crate::bindings::token::VariantIdent;
    pub(crate) fn check_variant_ident<'a>(data: &'a str) -> Option<VariantIdent<'a>> {
        Some(if let Some(cell_params) = check_ident!(data, "-cells") {
            if let Some(cells) = check_ident!(data, "-cells", "#") {
                VariantIdent::Cells(cells)
            } else {
                VariantIdent::CellParameters(cell_params)
            }
        } else if let Some('#') = data.chars().next() {
            VariantIdent::Cell(&data[1..])
        } else if let Some(generated) = check_ident!("__", "__") {
            VariantIdent::Generated(generated)
        } else if let Some(names) = check_ident!(data, "-names") {
            VariantIdent::Names(names)
        } else if let Some(supply) = check_ident!(data, "supply") {
            VariantIdent::Supply(supply)
        } else {
            return None
        })
    }


}


pub trait UseComment<'a>: Sized {
    const USE_COMMENT: bool = false;
    fn take_comment(data: &'a str) -> Result<(Self, usize), ()>;
    fn into_token(self, _indent: usize) -> Token<'a> {
        unreachable!()
    }
}

impl <'a> UseComment<'a> for () {
    fn take_comment(data: &'a str) -> Result<(Self, usize), ()> {
        let len = data.lines().next().map(|line| line.len() + 1).unwrap_or(0);
        Ok(((), len))
    }
}

use crate::bindings::token::*;

impl <'a> UseComment<'a> for Comment<'a> {
    const USE_COMMENT: bool = true;
    fn take_comment(data: &'a str) -> Result<(Self, usize), ()> {
        let line = data.lines().next().unwrap_or("");

        let comment = line.trim();
        let len = line.len() + 1;

        Ok((Comment::new(comment), len))
    }

    fn into_token(self, indent: usize) -> Token<'a> {
        Token::Comment(Indented::new(self, indent))
    }
}
//impl Base for Id<'_> {}
