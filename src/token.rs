use crate::PErr;

#[derive(PartialEq, Eq, Debug)]
pub enum Token<'a> {
    /// comments
    MultilineCommentStart(MultilineCommentStart<'a>),
    MultilineComment(MultilineComment<'a>),
    MultilineCommentEnd(MultilineCommentEnd<'a>),
    InlineComment(InlineComment<'a>),
    Comment(Comment<'a>),
    DocComment(DocComment<'a>),
    /// spec specified names
    DtsV1,
    Plugin,
    DeleteNode(DeleteNode<'a>),
    DeleteProperty(Name<'a>),
    MemReserve(MemReserve<'a>),
    Bits(Bits<'a>),
    OmitIfNoRef,
    IncBin(IncBin<'a>),
    Include(Include<'a>),
    LineDirective(LineDirective<'a>),
    /// nodes
    RootNode,
    Subnode(Subnode<'a>),
    NodeRef(NodeRef<'a>),
    NodePath(NodePath<'a>),
    /// property
    Property(Property<'a>),
    PropertyValue(PropertyValue<'a>),
    /// labels
    Label(Label<'a>),
    /// other
    CurlyBraceL,
    CurlyBraceR,
    BracketL,
    BracketR,
    AngleBracketL,
    AngleBracketR,
    ParenthesisL,
    ParenthesisR,
    Semicolon,
    Equals,
    Comma,
    Operand(Operand),
}

impl<'a> Token<'a> {
    pub fn validate(self) -> Result<Self, PErr<'a>> {
        match &self {
            Self::Label(l) => l.validate()?,
            Self::Subnode(s) => s.validate()?,
            Self::Property(p) => p.validate()?,
            _ => (),
        }

        Ok(self)
    }
}

pub use tokens::*;

pub mod validate {
    macro_rules! valid_property_name_characters {
        () => {
            //NOTE: the `\\` is not from spec, but for dts compliance
            '0'..='9' | 'a'..='z' | 'A'..='Z' | ',' | '.' | '_' | '+' | '?' | '#' | '-' | '\\'
        }
    }

    macro_rules! valid_node_name_characters {
        () => {
            '0'..='9' | 'a'..='z' | 'A'..='Z' | ',' | '.' | '_' | '+' | '-' | '@'
        }
    }

    macro_rules! valid_dts_label_characters {
        () => {
            //NOTE: the `_` is not from spec, but for dts compliance
            '0'..='9' | 'a'..='z' | 'A'..='Z' | '-' | '_'
        }
    }

    pub(crate) use {valid_property_name_characters, valid_node_name_characters, valid_dts_label_characters};
}

mod tokens {
    pub use comment::*;
    mod comment {
        #[derive(Debug, PartialEq, Eq)]
        pub struct Start;
        #[derive(Debug, PartialEq, Eq)]
        pub struct End;
        #[derive(Debug, PartialEq, Eq)]
        pub struct Inline;
        #[derive(Debug, PartialEq, Eq)]
        pub struct Doc;

        pub type MultilineStart = Multiline<Start>;
        pub type MultilineEnd = Multiline<End>;
        use core::marker::PhantomData;

        #[derive(Debug, PartialEq, Eq)]
        pub struct Comment<'a, Kind = ()> {
            comment: &'a str,
            _kind: PhantomData<Kind>,
        }

        pub type InlineComment<'a> = Comment<'a, Inline>;
        pub type MultilineCommentStart<'a> = Comment<'a, Inline>;
        pub type MultilineCommentEnd<'a> = Comment<'a, Inline>;
        pub type MultilineComment<'a> = Comment<'a, Multiline>;
        pub type DocComment<'a> = Comment<'a, Doc>;

        impl <'a, Kind> Comment<'a, Kind> {
            pub(crate) fn new(comment: &'a str) -> Self {
                Self {
                    comment,
                    _kind: PhantomData,
                }
            }
        }

        #[derive(Debug, PartialEq, Eq)]
        pub struct Multiline<MultilineKind = ()> {
            kind: MultilineKind,
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum DeleteNode<'a> {
        Reference(Reference<'a>),
        NodeName(Name<'a>),
        NodePath(NodePath<'a>),
    }

    impl<'a> DeleteNode<'a> {
        pub(crate) fn new_ref(name: &'a str) -> Self {
            Self::Reference(Reference::new(name))
        }
        pub(crate) fn new_name(name: &'a str) -> Self {
            Self::NodeName(Name::new(name))
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub struct Reference<'a> {
        pub(crate) refr: &'a str,
    }

    impl<'a> Reference<'a> {
        pub(crate) fn new(refr: &'a str) -> Self {
            Self { refr }
        }
    }

    #[derive(PartialEq, Eq, Debug, Clone)]
    pub struct NodePath<'a> {
        pub(crate) path: &'a str,
    }

    impl<'a> NodePath<'a> {
        pub(crate) fn new(path: &'a str) -> Self {
            Self { path }
        }
    }

    #[derive(PartialEq, Eq, Hash, Debug)]
    pub struct Name<'a> {
        raw: &'a str,
    }

    impl<'a> Name<'a> {
        pub(crate) fn new(name: &'a str) -> Self {
            Self { raw: name }
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum MemReserve<'a> {
        AddrLen { addr: &'a str, len: &'a str },
        Include(Include<'a>),
        Incbin(IncBin<'a>),
    }

    impl<'a> MemReserve<'a> {
        pub(crate) fn new_addrlen(addr: &'a str, len: &'a str) -> Self {
            Self::AddrLen { addr, len }
        }

        pub(crate) fn new_include(inc: Include<'a>) -> Self {
            Self::Include(inc)
        }

        pub(crate) fn new_incbin(incbin: IncBin<'a>) -> Self {
            Self::Incbin(incbin)
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub struct IncBin<'a> {
        path: &'a str,
        offset: Option<(&'a str, Option<&'a str>)>,
    }

    impl<'a> IncBin<'a> {
        pub(crate) fn new(path: &'a str, offset: Option<(&'a str, Option<&'a str>)>) -> Self {
            Self { path, offset }
        }
    }

    #[derive(PartialEq, Eq, Debug, Clone)]
    pub struct NodeRef<'a> {
        pub(crate) refr: &'a str,
    }

    impl<'a> NodeRef<'a> {
        pub(crate) fn new(refr: &'a str) -> Self {
            Self { refr }
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub struct Bits<'a> {
        size: &'a str,
    }

    impl<'a> Bits<'a> {
        pub(crate) fn new(size: &'a str) -> Self {
            Self { size }
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub enum PropertyValue<'a> {
        String(&'a str),
        Int(&'a str),
        Char(&'a str),
        Byte(&'a str),
        PHandle(PHandle<'a>),
        NodePath(NodePath<'a>),
        Reference(Reference<'a>),
    }


    #[derive(PartialEq, Eq, Debug)]
    pub struct Include<'a> {
        path: &'a str,
        kind: IncludeDelim,
    }

    impl<'a> Include<'a> {
        pub(crate) fn new(path: &'a str, kind: IncludeDelim) -> Self {
            Self { path, kind }
        }
    }

    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub enum IncludeChar {
        Quote,
        AngleBracket,
    }

    #[derive(PartialEq, Eq, Debug)]
    pub enum IncludeDelim {
        /// `#include`
        C(IncludeChar),
        /// `/include/`
        Slash,
    }

    use crate::lexer::IncludeKind;
    use crate::{PErr, PErrKind};
    use super::{validate, Token};

    impl IncludeDelim {
        pub(crate) fn from_ctx<'a>(ctx: IncludeKind, char: IncludeChar, idx: usize) -> Result<Self, PErr<'a>> {
            Ok(match (ctx, char) {
                (IncludeKind::C, char) => IncludeDelim::C(char),
                (IncludeKind::Slash, IncludeChar::Quote) => IncludeDelim::Slash,
                _ => return Err(PErr::new_err(idx, None, PErrKind::BadInclude)),
            })
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub struct Property<'a> {
        pub(crate) prop: &'a str,
        pub(crate) values: bool,
    }

    impl<'a> Property<'a> {
        pub(crate) fn new(prop: &'a str, values: bool) -> Self {
            Self { prop, values }
        }

        pub fn validate(&self) -> Result<(), PErr<'a>> {
            if let Some(idx) = self
                .prop
                .chars()
                .enumerate()
                .find(|(_, ch)| !matches!(ch, validate::valid_property_name_characters!()))
                .map(|(i, _)| i)
            {
                Err(PErr::new_err(
                    idx,
                    Some(Token::Property(Property::new(self.prop, self.values))),
                    PErrKind::InvalidToken,
                ))
            } else {
                Ok(())
            }
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum LineDirective<'a> {
        Gcc(GccLineDirective<'a>),
        Std(StdLineDirective<'a>),
    }

    impl <'a> LineDirective<'a> {
        pub fn new_std(dir: StdLineDirective<'a>) -> Self {
            Self::Std(dir)
        }

        pub fn new_gcc(dir: GccLineDirective<'a>) -> Self {
            Self::Gcc(dir)
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct GccLineDirective<'a> {
        file_line: &'a str,
        file_name_and_flags: Option<(&'a str, Option<&'a str>)>,
    }

    impl<'a> GccLineDirective<'a> {
        pub(crate) fn new(file_line: &'a str, file_name_and_flags: Option<(&'a str, Option<&'a str>)>) -> Self {
            Self {
                file_line,
                file_name_and_flags,
            }
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct StdLineDirective<'a> {
        file_line: &'a str,
        file_name: Option<&'a str>,
    }

    impl<'a> StdLineDirective<'a> {
        pub(crate) fn new(file_line: &'a str, file_name: Option<&'a str>) -> Self {
            Self {
                file_line,
                file_name,
            }
        }
    }

    #[derive(Hash, Clone, PartialEq, Eq, Debug)]
    pub struct Label<'a> {
        pub(crate) name: &'a str,
    }

    impl<'a> Label<'a> {
        pub(crate) fn new(str: &'a str) -> Self {
            Self { name: str }
        }

        pub fn validate(&self) -> Result<(), PErr<'a>> {
            if let Some(idx) = self
                .name
                .chars()
                .enumerate()
                .find(|(_, ch)| !matches!(ch, validate::valid_dts_label_characters!()))
                .map(|(i, _)| i)
            {
                Err(PErr::new_err(
                    idx,
                    Some(Token::Label(Label::new(self.name))),
                    PErrKind::InvalidToken,
                ))
            } else {
                Ok(())
            }
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct PHandle<'a> {
        pub(crate) handle: &'a str,
    }

    impl<'a> PHandle<'a> {
        pub(crate) fn new(handle: &'a str) -> Self {
            Self { handle }
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub struct Subnode<'a> {
        pub(crate) name: &'a str,
        pub(crate) memaddr: Option<&'a str>,
    }

    use crate::expr::{UnOp, BinOp};
    impl<'a> Subnode<'a> {
        pub(crate) fn new(name: &'a str, memaddr: Option<&'a str>) -> Self {
            Self {
                name,
                memaddr,
            }
        }

        pub fn validate(&self) -> Result<(), PErr<'a>> {
            if let Some(idx) = self
                .name
                .chars()
                .enumerate()
                .find(|(_, ch)| !matches!(ch, validate::valid_node_name_characters!()))
                .map(|(i, _)| i)
            {
                Err(PErr::new_err(
                    idx,
                    Some(Token::Subnode(Subnode::new(self.name, self.memaddr))),
                    PErrKind::InvalidToken,
                ))
            } else {
                Ok(())
            }
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum Operand {
        //arithmetic ops
        Add,
        Sub,
        Mul,
        Div,
        Mod,
        //bitwise ops
        BWAnd,
        BWOr,
        BWNot,
        Xor,
        Shl,
        Shr,
        //logical ops
        And,
        Or,
        Not,
        //relational ops
        Lt,
        Gt,
        Lte,
        Gte,
        Eq,
        Ne,
        //ternary
        Condition,
        Branch,
    }

    impl Operand {
        pub fn precedence(&self) -> u8 {
            match self {
                Self::Condition | Self::Branch => 1,
                Self::Or => 2,
                Self::And => 3,
                Self::BWOr => 4,
                Self::Xor => 5,
                Self::BWAnd => 6,
                Self::Eq | Self::Ne => 7,
                Self::Gt | Self::Gte 
                | Self::Lt | Self::Lte => 8,
                Self::Shl | Self::Shr => 9,
                Self::Add | Self::Sub => 10,
                Self::Mul | Self::Div | Self::Mod => 11,
                Self::BWNot | Self::Not => 12,
            }
        }

        pub fn as_unop(&self) -> Option<UnOp> {
            Some(match self {
                Self::Not => UnOp::Not,
                Self::BWNot => UnOp::BWNot,
                Self::Sub => UnOp::Neg,
                _ => return None,
            })
        }

        pub fn as_binop(&self) -> Option<BinOp>{
            Some(match self {
                Self::Or => BinOp::Or,
                Self::And => BinOp::And,
                Self::BWOr => BinOp::BWOr,
                Self::Xor => BinOp::Xor,
                Self::BWAnd => BinOp::BWAnd,
                Self::Eq => BinOp::Eq,
                Self::Ne => BinOp::Ne,
                Self::Gt => BinOp::Gt,
                Self::Gte => BinOp::Gte,
                Self::Lt => BinOp::Lt,
                Self::Lte => BinOp::Lte,
                Self::Shl => BinOp::Shl,
                Self::Shr => BinOp::Shr,
                Self::Add => BinOp::Add,
                Self::Sub => BinOp::Sub,
                Self::Mul => BinOp::Mul,
                Self::Div => BinOp::Div,
                Self::Mod => BinOp::Mod,
                _ => return None,
            })
        }

        pub fn as_str(&self) -> &'static str {
            match self {
                //arithmetic ops
                Self::Add => "+",
                Self::Sub => "-",
                Self::Mul => "*",
                Self::Div => "/",
                Self::Mod => "%",
                //bitwise ops
                Self::BWAnd => "&",
                Self::BWOr => "|",
                Self::BWNot => "~",
                Self::Xor => "^",
                Self::Shl => "<<",
                Self::Shr => ">>",
                //logical ops
                Self::And => "&&",
                Self::Or => "||",
                Self::Not => "!",
                //relational ops
                Self::Lt => "<",
                Self::Gt => ">",
                Self::Lte => "<=",
                Self::Gte => ">=",
                Self::Eq => "==",
                Self::Ne => "!=",
                //ternary
                Self::Condition => "?",
                Self::Branch => ":",
            }

        }

        pub fn size(&self) -> usize {
            match self {
                Self::Shl
                | Self::Shr
                | Self::And
                | Self::Or
                | Self::Lte
                | Self::Gte
                | Self::Eq
                | Self::Ne => 2,
                _ => 1,
            }
        }
    }
}
