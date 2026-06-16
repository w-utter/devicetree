macro_rules! boolean_true_variants {
    () => {
        //TODO: add more variants.
        "true" | "True" | "TRUE"
    }
}

macro_rules! boolean_false_variants {
    () => {
        //TODO: add more variants.
        "false" | "False" | "FALSE"
    }
}


#[derive(Debug)]
pub enum Token<'a> {
    Id(Option<Id<'a>>),
    Version(Version<'a>),
    Tag(Tag<'a>),
    Seperator,
    Schema(Option<Schema<'a>>),
    Title,
    MultilineTitle(TitleLine<'a>),
    Ref(Indented<Option<DefinitiveOr<MaybeQuoted<Reference<'a>>>>>),
     /** zephyr specific **/
    Include(Indented<Option<MaybeQuoted<Include<'a>>>>),
    ChildBinding(Indent),
    IncludeName(Indented<MaybeQuoted<Include<'a>>>),
    IncludePropertyBlocklist(Indent),
    IncludePropertyAllowlist(Indent),
    Bus(Indented<Option<MaybeQuoted<Literal<'a>>>>),
    OnBus(Indented<Option<MaybeQuoted<Literal<'a>>>>),
    /** end zephyr specific **/
    Defs,
    Maintainers,
    Maintainer,
    MaintainerName(MaybeQuoted<Name<'a>>),
    MaintainerContact(Email<'a>),
    Description(Indent),
    InlineDescriptionLine(DescriptionLine<'a, Inline>),
    NewlineDescriptionLine(DescriptionLine<'a, Newline>),
    Select(Indented<Option<Definitive>>),
    Compatible(Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>),
    OneOf(Indent),
    AnyOf(Indent),
    AllOf(Indent),
    ItemSpecifier(Indent),
    Properties(Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>),
    MinItems(Indented<Option<DefinitiveOr<Number<'a>>>>),
    MaxItems(Indented<Option<DefinitiveOr<Number<'a>>>>),
    AdditionalItems(Indented<Option<Definitive>>),
    Items(Indented<Option<Definitive>>),
    Enum(Indent),
    Const(Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>),
    Contains(Indent),
    Default(Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>),
    Deprecated(Indented<Definitive>),
    Type(Indented<Option<DefinitiveOr<MaybeQuoted<Type<'a>>>>>),
    PatternProperties(Indent),
    NodeName(Indent),
    Pattern(Indented<Option<DefinitiveOr<MaybeQuoted<Pattern<'a>>>>>),
    Format(Indented<Option<DefinitiveOr<MaybeQuoted<Format<'a>>>>>),
    DependentRequired(Indent),
    Required(Indented<Option<Definitive>>),
    AdditionalProperties(Indented<Option<Definitive>>),
    UnevaluatedProperties(Indented<Option<Definitive>>),
    UniqueItems(Indented<Option<Definitive>>),
    TypeSize(Indented<DefinitiveOr<Number<'a>>>),
    MultipleOf(Indented<DefinitiveOr<Number<'a>>>),
    Maximum(Indented<DefinitiveOr<Number<'a>>>),
    Minimum(Indented<DefinitiveOr<Number<'a>>>),
    ExclusiveMinimum(Indented<DefinitiveOr<Number<'a>>>),
    ExclusiveMaximum(Indented<DefinitiveOr<Number<'a>>>),
    DependentSchemas(Indent),
    Dependencies(Indent),
    Examples,
    Example(Example<'a>),
    If(Indent),
    Then(Indent),
    Else(Indent),
    Not(Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>),
    //other
    Comment(Indented<Comment<'a>>),
    Node(Indented<MaybeQuoted<Node<'a>>>),
    Item(Indented<MaybeQuoted<Item<'a>>>),

    Any(Indent),
    All(Indent),
    None(Indent),

    //sequence
    SequenceStart,
    SequenceItem(MaybeQuoted<SequenceItem<'a>>),
    SequenceEnd,
    MappingStart,
    MappingItem(MaybeQuoted<MappingItem<'a>>),
    MappingEnd,
    Comma,
}


// could also store the item indent here for those that have it.
// so that when noding,
// can set the stored indent to the item indent
//

impl <'a> Token<'a> {
    pub fn indent(&self) -> Indent {
        match self {
            Self::Id(_) => Indent::EMPTY,
            Self::Version(_) => Indent::EMPTY,
            Self::Tag(_) => Indent::EMPTY,
            Self::Seperator => Indent::EMPTY,
            Self::Schema(_) => Indent::EMPTY,
            Self::Title => Indent::EMPTY,
            Self::MultilineTitle(_) => Indent::MAX,
            Self::Ref(r) =>r.indent(),
            /** zephyr specific **/
            Self::Include(i) => i.indent(),
            Self::ChildBinding(i) => i.clone(),
            Self::IncludeName(i) => i.indent(),
            Self::IncludePropertyBlocklist(i) => i.clone(),
            Self::IncludePropertyAllowlist(i) => i.clone(),
            Self::Bus(i) => i.indent(),
            Self::OnBus(i) => i.indent(),
            /** end zephyr specific **/
            Self::Defs => Indent::EMPTY,
            Self::Maintainers => Indent::EMPTY,
            Self::Maintainer => Indent::MAX,
            Self::MaintainerName(_) => Indent::MAX,
            Self::MaintainerContact(_) => Indent::MAX,
            Self::Description(i) => i.clone(),
            Self::InlineDescriptionLine(_) | Self::NewlineDescriptionLine(_) => Indent::new(usize::MAX),
            Self::Select(i) => i.indent(),
            Self::Compatible(i) => i.indent(),
            Self::OneOf(i) => i.clone(),
            Self::AnyOf(i) => i.clone(),
            Self::AllOf(i) => i.clone(),
            Self::Properties(i) => i.indent(),
            Self::MinItems(i) => i.indent(),
            Self::MaxItems(i) => i.indent(),
            Self::AdditionalItems(i) => i.indent(),
            Self::Items(i) => i.indent(),
            Self::Enum(i) => i.clone(),
            Self::Const(i) => i.indent(),
            Self::Contains(i) => i.clone(),
            Self::Default(i) => i.indent(),
            Self::Deprecated(i) => i.indent(),
            Self::Type(i) => i.indent(),
            Self::PatternProperties(i) => i.clone(),
            Self::NodeName(i) => i.clone(),
            Self::Pattern(i) => i.indent(),
            Self::Format(i) => i.indent(),
            Self::DependentRequired(i) => i.clone(),
            Self::Required(i) => i.indent(),
            Self::AdditionalProperties(i) => i.indent(),
            Self::UnevaluatedProperties(i) => i.indent(),
            Self::UniqueItems(i) => i.indent(),
            Self::TypeSize(i) => i.indent(),
            Self::MultipleOf(i) => i.indent(),
            Self::Maximum(i) => i.indent(),
            Self::Minimum(i) => i.indent(),
            Self::ExclusiveMinimum(i) => i.indent(),
            Self::ExclusiveMaximum(i) => i.indent(),
            Self::DependentSchemas(i) => i.clone(),
            Self::Dependencies(i) => i.clone(),
            Self::Examples => Indent::EMPTY,
            Self::Example(_) => Indent::EMPTY,
            Self::If(i) => i.clone(),
            Self::Then(i) => i.clone(),
            Self::Else(i) => i.clone(),
            Self::Not(i) => i.indent(),
            Self::Comment(i) => i.indent(),
            Self::Node(i) => i.indent(),
            Self::Item(i) => i.indent(),
            Self::Any(i) => i.clone(),
            Self::All(i) => i.clone(),
            Self::None(i) => i.clone(),
            Self::SequenceStart | Self::SequenceItem(_) | Self::SequenceEnd | Self::MappingStart | Self::MappingItem(_) | Self::MappingEnd | Self::Comma => Indent::new(usize::MAX),
            Self::ItemSpecifier(i) => i.clone(),
        }
    }
}

pub use tokens::*;

mod tokens {
    #[derive(Debug)]
    pub struct Indented<T> {
        indent: Indent,
        pub(crate) item: T,
    }

    use core::fmt;
    impl fmt::Debug for Indent {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            self.0.fmt(f)
        }
    }

    #[derive(Debug)]
    pub enum OrAny<T> {
        Any,
        Other(T),
    }

    #[derive(Debug)]
    pub enum Definitive {
        /// `{}`
        Any,
        /// `true`
        All,
        /// `false`
        None,
    }

    impl Definitive {
        pub(crate) fn try_new(src: &str) -> Result<Self, ()> {
            Ok(match src {
                "{}" => Self::Any,
                boolean_true_variants!() => Self::All,
                boolean_false_variants!() => Self::None,
                _ => return Err(())
            })
        }
        
        pub(crate) fn into_token(self, indent: usize) -> super::Token<'static> {
            let indent = Indent::new(indent);
            use super::Token;
            match self {
                Self::Any => Token::Any(indent),
                Self::All => Token::All(indent),
                Self::None => Token::None(indent),
            }
        }

        pub fn as_str(&self) -> &'static str {
            match self {
                Definitive::All => "true",
                Definitive::None => "false",
                Definitive::Any => "{}"
            }
        }
    }

    #[derive(Debug)]
    pub enum DefinitiveOr<T> {
        Definite(Definitive),
        Other(T),
    }

    impl <T> DefinitiveOr<T> {
        pub(crate) fn new<'a>(src: &'a str, f: impl FnOnce(&'a str) -> T) -> Self {
            if let Ok(def) = Definitive::try_new(src) {
                DefinitiveOr::Definite(def)
            } else {
                DefinitiveOr::Other(f(src))
            }
        } 

        pub(crate) fn map<U>(self, f: impl FnOnce(T) -> U) -> DefinitiveOr<U> {
            match self {
                Self::Definite(d) => DefinitiveOr::Definite(d),
                Self::Other(o) => DefinitiveOr::Other(f(o)),
            }
        }
    }

    impl <'a> DefinitiveOr<Number<'a>> {
        pub(crate) fn into_literal(self) -> MaybeQuoted<&'a str> {
            match self {
                Self::Definite(def) => {
                    let str = def.as_str();
                    MaybeQuoted::new(str)
                }
                Self::Other(m) => MaybeQuoted::new(m.number)
            }
        }
    }

    impl <'a, T> DefinitiveOr<MaybeQuoted<T>> where Literal<'a>: From<T> {
        pub(crate) fn into_literal(self) -> MaybeQuoted<&'a str> {
            match self {
                Self::Definite(def) => {
                    let str = def.as_str();
                    MaybeQuoted::new(str)
                }
                Self::Other(m) => m.map(|a| Literal::from(a).lit),
            }
        }
    }


    /*
    impl <'a> OrAny<MaybeQuoted<Literal<'a>>> {
        pub(crate) fn into_literal(self) -> MaybeQuoted<Literal<'a>> {
            match self {
                Self::Any => MaybeQuoted::new(Literal::new("{}")),
                Self::Other(m) => m
            }
        }
    }
    */

    impl <'a, T> OrAny<MaybeQuoted<T>> where Literal<'a>: From<T> {
        pub(crate) fn into_literal(self) -> MaybeQuoted<Literal<'a>> {
            match self {
                Self::Any => MaybeQuoted::new(Literal::new("{}")),
                Self::Other(m) => m.map(Literal::from),
            }
        }
    }

    impl <T> Indented<T> {
        pub(crate) fn new(item: T, indent: usize) -> Self {
            Self {
                indent: Indent(indent),
                item,
            }
        }

        pub fn indent(&self) -> Indent {
            Indent(self.indent.0)
        }
        
        pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Indented<U> {
            let Self {
                indent,
                item
            } = self;

            let mapped = f(item);

            Indented {
                indent,
                item: mapped,
            }
        }
    }

    #[derive(Debug)]
    pub struct Quoted<T> {
        pub(crate) quote: char,
        pub(crate) item: T,
    }

    impl <T> Quoted<T> {
        pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Quoted<U> {
            let mapped = f(self.item);
            Quoted {
                item: mapped,
                quote: self.quote
            }
        }
    }

    #[derive(Debug)]
    pub struct MaybeQuoted<T> {
        pub(crate) quote: Option<char>,
        pub(crate) item: T,
    }

    impl <T> MaybeQuoted<T> {
        pub(crate) fn quoted(quoted: Quoted<T>) -> Self {
            let Quoted {
                quote,
                item,
            } = quoted;
            Self {
                quote: Some(quote),
                item,
            }
        }

        pub(crate) fn into_parts(self) -> (Option<char>, T) {
            (self.quote, self.item)
        }

        pub(crate) fn new(item: T) -> Self {
            Self {
                quote: None,
                item,
            }
        }

        pub(crate) fn new_maybe_quoted(item: T, quote: Option<char>) -> Self {
            Self {
                quote,
                item
            }
        }

        pub(crate) fn parts(&self) -> (&T, Option<char>) {
            (&self.item, self.quote)
        }

        pub(crate) fn new_with_char(item: T, char: char) -> Self {
            Self {
                quote: Some(char),
                item
            }
        }

        pub(crate) fn map<U>(self, f: impl FnOnce(T) -> U) -> MaybeQuoted<U> {
            let Self {
                quote,
                item
            } = self;

            let item = f(item);

            MaybeQuoted {
                quote,
                item
            }
        }
    }

    impl <T> Quoted<T> {
        pub(crate) fn new(item: T, quote: char) -> Self {
            Self {
                quote,
                item,
            }
        }
    }

    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    pub struct Indent(usize);

    impl Indent {
        pub const EMPTY: Self = Indent::new(0);
        pub const MAX: Self = Indent::new(usize::MAX);

        pub(crate) fn clone(&self) -> Self {
            Self(self.0)
        }

        pub(crate) fn raw(&self) -> usize {
            self.0
        }

        pub(crate) const fn new(ind: usize) -> Self {
            Self(ind)
        }
    }

    macro_rules! token_wrapper {
        ($($token:ident),*$(,)?) => {
            $(
                paste::paste!{
                    pub struct $token<'a> {
                        [<$token:snake>]: &'a str,
                    }

                    impl <'a> fmt::Debug for $token<'a> {
                        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                            let ident = stringify!($token);
                            write!(f, "{ident} {{ {:?} }}", self.[<$token:snake>])
                        }
                    }

                    impl <'a> $token<'a> {
                        pub(crate) fn new([<$token:snake>]: &'a str) -> Self {
                            Self {
                                [<$token:snake>]
                            }
                        }

                        pub(crate) fn as_raw(&self) -> &'a str {
                            self.[<$token:snake>]
                        }
                    }

                    impl <'a> From<$token<'a>> for Literal<'a> {
                        fn from(f: $token<'a>) -> Literal<'a> {
                            Literal::new(f.as_raw())
                        }
                    }

                    impl <'a> From<Literal<'a>> for $token<'a> {
                        fn from(f: Literal<'a>) -> $token<'a> {
                            $token::new(f.as_raw())
                        }
                    }
                }
             )*
        }
    }

    token_wrapper! {
        Id,
        Schema,
        Comment,
        SequenceItem,
        Pattern,
        Reference,
        Version,
        Tag,
        Example,
        Item,
        Number,
        Format,
        Name,
        Email,
        Include,
    }

    #[derive(Debug)]
    pub struct MappingItem<'a> {
        key: &'a str,
        value: Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>,
    }

    impl <'a> MappingItem<'a> {
        pub(crate) fn new(key: &'a str, value: Option<MaybeQuoted<&'a str>>) -> Self {
            let value = value.map(|mq| DefinitiveOr::new(mq.item, |s| MaybeQuoted::new_maybe_quoted(Literal::new(s), mq.quote)));
            Self {
                key,
                value,
            }
        }
    }

    impl <'a> MaybeQuoted<MappingItem<'a>> {
        pub(crate) fn kv_pair(self) -> (MaybeQuoted<&'a str>, Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>) {
            let q = self.quote;
            let MappingItem {
                key,
                value
            } = self.item;
            let key = MaybeQuoted::new_maybe_quoted(key, q);
            (key, value)
        }
    }

    #[derive(Debug)]
    pub struct Inline;
    #[derive(Debug)]
    pub struct Newline {
        pub(crate) newlines: usize,
    }

    use core::marker::PhantomData;
    #[derive(Debug)]
    pub struct DescriptionLine<'a, Kind> {
        pub(crate) line: &'a str,
        pub(crate) k: Kind,
    }

    impl <'a> DescriptionLine<'a, Inline> {
        pub(crate) fn new_inline(line: &'a str) -> Self {
            Self {
                line,
                k: Inline,
            }
        }
    }

    impl <'a> DescriptionLine<'a, Newline> {
        pub(crate) fn new_newline(line: &'a str, newlines: usize) -> Self {
            Self {
                line,
                k: Newline { newlines },
            }
        }
    }

    #[derive(Debug)]
    pub struct TitleLine<'a> {
        line: &'a str,
    }

    impl <'a> TitleLine<'a> {
        pub(crate) fn new(line: &'a str) -> Self {
            Self {
                line
            }
        }

        pub(crate) fn as_raw(&self) -> &'a str {
            self.line
        }
    }

    #[derive(Debug)]
    pub struct Type<'a> {
        ty: &'a str,
    }

    impl <'a> Type<'a> {
        pub(crate) fn new(ty: &'a str) -> Self {
            Self {
                ty
            }
        }
        pub(crate) fn as_raw(&self) -> &'a str {
            self.ty
        }
    }

    #[derive(Debug)]
    pub enum VariantIdent<'a> {
        /// any leftover ident that starts with #
        Cell(&'a str),
        /// #*-cells
        Cells(&'a str),
        /// *-cells
        /// NOTE: this is zephyr specific
        CellParameters(&'a str),
        /// *-names
        Names(&'a str),
        /// *-supply
        Supply(&'a str),
        /// ___*___
        Generated(&'a str),
    }

    #[derive(Debug)]
    pub struct Node<'a> {
        pub(crate) name: &'a str,
        pub(crate) value: Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>,
        pub(crate) variant: Option<VariantIdent<'a>>,
    }

    impl <'a> Node<'a> {
        pub(crate) fn new(name: &'a str, value: Option<MaybeQuoted<&'a str>>) -> Self {
            let value = value.map(|mq| {
                let q = mq.quote;
                let m = mq.item;
                DefinitiveOr::new(m, |o| MaybeQuoted::new_maybe_quoted(Literal::new(o), q))
            });

            Self { 
                name,
                value,
                variant: None,
            }
        }

        pub(crate) fn new_with_variant(name: &'a str, value: Option<MaybeQuoted<&'a str>>, variant: Option<VariantIdent<'a>>) -> Self {
            let value = value.map(|mq| {
                let q = mq.quote;
                let m = mq.item;
                DefinitiveOr::new(m, |o| MaybeQuoted::new_maybe_quoted(Literal::new(o), q))
            });

            Self {
                name,
                value,
                variant,
            }
        }

        pub fn is_cell_params(&self) -> bool {
            matches!(self.variant, Some(VariantIdent::CellParameters(_)))
        }
    }

    impl <'a> From<Type<'a>> for Literal<'a> {
        fn from(f: Type<'a>) -> Literal<'a> {
            Literal::new(f.ty)
        }
    }

    #[derive(Debug)]
    pub struct Literal<'a> {
        pub(crate) lit: &'a str,
    }

    impl <'a> Literal<'a> {
        pub(crate) fn new(lit: &'a str) -> Self {
            Self {
                lit
            }
        }

        pub(crate) fn as_raw(&self) -> &'a str {
            self.lit
        }
    }
}

mod fmt {
    use super::*;
    macro_rules! into_node {
        ($($pattern:pat => [$name:expr, $value:expr]),*$(,)?) => {
            impl <'a> TryFrom<Token<'a>> for Indented<MaybeQuoted<Node<'a>>> {
                type Error = ();
                fn try_from(tok: Token<'a>) -> Result<Self, Self::Error> {
                    let indent = tok.indent();

                    Ok(match tok {
                        $(
                        $pattern => {
                            let node = Indented::new(MaybeQuoted::new(Node::new($name, $value)), indent.raw());
                            node
                        }
                        )*
                        t => todo!("{t:?}"),
                    })
                }
            }

            impl <'a> Token<'a> {
                pub(crate) fn into_node(self) -> Result<Indented<MaybeQuoted<Node<'a>>>, ()> {
                    TryInto::try_into(self)
                }

                pub(crate) fn into_item(self) -> Result<Indented<MaybeQuoted<Item<'a>>>, ()> {
                    let n = self.into_node()?;

                    if n.item.item.value.is_some() {
                        todo!()
                    }

                    Ok(n.map(|mq| mq.map(|lit| Item::new(lit.name))))
                }

                pub(crate) fn into_literal(self) -> Result<MaybeQuoted<Literal<'a>>, ()> {
                    let n = self.into_node()?.item;

                    if n.item.value.is_some() {
                        todo!()
                    }

                    Ok(n.map(|n| Literal::new(n.name)))
                }
            }
        };
    }

    into_node! {
       Token::Id(id) => ["$id", id.map(|i| MaybeQuoted::new(i.as_raw()))],
       Token::Maintainers => ["maintainers", None],
       Token::Schema(s) => ["$schema", s.map(|i| MaybeQuoted::new(i.as_raw()))],
       Token::Title => ["title", None],
       Token::Include(i) => ["include", i.item.map(|inc| MaybeQuoted::new(inc.item.as_raw()))],
       Token::IncludeName(n) => ["name", Some(n.item.map(|inc| inc.as_raw()))],
       Token::IncludePropertyBlocklist(n) => ["proeprty-blocklist", None],
       Token::IncludePropertyAllowlist(n) => ["property-allowlist", None],
       Token::Defs => ["$defs", None],
       Token::Description(_) => ["description", None],
       Token::Select(s) => ["select", s.item.map(|b| MaybeQuoted::new(b.as_str()))],
       Token::Compatible(s) => ["compatible", s.item.map(|b| b.into_literal())],
       Token::OneOf(_) => ["oneOf", None],
       Token::AnyOf(_) => ["anyOf", None],
       Token::AllOf(_) => ["allOf", None],
       Token::If(_) => ["if", None],
       Token::Then(_) => ["then", None],
       Token::Else(_) => ["else", None],
       Token::Properties(p) => ["properties", p.item.map(|a| a.into_literal())],
       Token::MinItems(p) => ["minItems", p.item.map(|num| num.into_literal())],
       Token::MaxItems(p) => ["maxItems", p.item.map(|num| num.into_literal())],
       Token::AdditionalItems(p) => ["additionalItems", p.item.map(|num| MaybeQuoted::new(num.as_str()))],
       Token::Items(p) => ["items", p.item.map(|num| MaybeQuoted::new(num.as_str()))],
       Token::Enum(_) => ["enum", None],
       Token::Const(_) => ["const", None],
       Token::Contains(_) => ["contains", None],
       Token::Default(d) => ["default", d.item.map(|a| a.into_literal())],
       Token::Deprecated(d) => ["deprecated", Some(MaybeQuoted::new(d.item.as_str()))],
       Token::Type(ty) => ["type", ty.item.map(DefinitiveOr::<MaybeQuoted<_>>::into_literal)],
       Token::PatternProperties(_) => ["patternProperties", None],
       Token::NodeName(_) => ["$nodeName", None],
       Token::Pattern(p) => ["pattern", p.item.map(DefinitiveOr::<MaybeQuoted<_>>::into_literal)],
       Token::Format(f) => ["format", f.item.map(DefinitiveOr::<MaybeQuoted<_>>::into_literal)],
       Token::DependentRequired(_) => ["dependentRequired", None],
       Token::Required(r) => ["required", r.item.map(|r| MaybeQuoted::new(r.as_str()))],
       Token::AdditionalProperties(r) => ["additionalProperties", r.item.map(|r| MaybeQuoted::new(r.as_str()))],
       Token::UnevaluatedProperties(r) => ["unevaluatedProperties", r.item.map(|r| MaybeQuoted::new(r.as_str()))],
       Token::UniqueItems(r) => ["uniqueItems", r.item.map(|r| MaybeQuoted::new(r.as_str()))],
       Token::TypeSize(r) => ["typeSize", Some(r.item.into_literal())],
       Token::MultipleOf(r) => ["multipleOf", Some(r.item.into_literal())],
       Token::Maximum(r) => ["maximum", Some(r.item.into_literal())],
       Token::Minimum(r) => ["minimum", Some(r.item.into_literal())],
       Token::ExclusiveMinimum(r) => ["exclusiveMinimum", Some(r.item.into_literal())],
       Token::ExclusiveMaximum(r) => ["exclusiveMaximum", Some(r.item.into_literal())],
       Token::DependentSchemas(_) => ["dependentSchemas", None],
       Token::Dependencies(_) => ["dependencies", None],
       Token::Examples => ["examples", None],
       Token::Not(n) => ["not", n.item.map(DefinitiveOr::<MaybeQuoted<_>>::into_literal)],
       Token::Node(n) => [n.item.item.name, n.item.item.value.map(DefinitiveOr::<MaybeQuoted<_>>::into_literal)],
       Token::Item(i) => [i.item.item.as_raw(), None],
    }

    impl <'a> From<&'a str> for MaybeQuoted<Literal<'a>> {
        fn from(str: &'a str) -> MaybeQuoted<Literal<'a>> {
            MaybeQuoted::new(Literal::new(str))
        }
    }
}
