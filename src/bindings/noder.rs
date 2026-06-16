use super::lexer::{Lexer, UseComment};
use super::token::*;
use super::nested::{NestedLexer, IndentedLexer, FlattenedLexer};
use core::default::Default;

macro_rules! check_and_add {
    ($field:expr, $res:expr) => {
        {
            if $field.is_some() {
                let f = &$field;

                println!("field: {f:?}");
                println!("result: {:?}", &$res);
                todo!()
            }
            $field = Some($res);
        }
    }
}

macro_rules! check_compatible_item {
    ($field:expr, $res:expr) => {
        {
            if !$field.is_empty() {
                let f = &$field;
                println!("{f:?}");
                println!("{:?}", &$res);
                todo!()
            }
            $field = $res;
        }
    }
}

#[derive(Debug)]
pub struct Noder<'a, 'b, T> {
    pub(crate) lex: T,
    pub(crate) bump: &'b bumpalo::Bump,
    pub(crate) _p: core::marker::PhantomData<&'a ()>,
}

#[derive(Default, Debug)]
pub struct SubSchema<'a> {
    //ty: Option<PType<'a>>,
    required: Option<Required<'a>>,
    pattern_properties: Option<PatternProperties<'a>>,
    properties: Option<Properties<'a>>,
    dependencies: Dependencies<'a>,
    additional_properties: Option<Described<'a, AdditionalProperties<'a>>>,
    unevaluated_properties: Option<Described<'a, UnevaluatedProperties<'a>>>,
    nodes: Vec<Described<'a, PNode<'a>>>,
    conditional_comp: Vec<Composition<'a, Described<'a, SubSchema<'a>>>>,
    item_params: ItemParameters<'a>,
}

#[derive(Debug, Default)]
pub struct ItemParameters<'a> {
    min_items: Option<MinItems<'a>>,
    max_items: Option<MaxItems<'a>>,
    deprecated: Option<Definitive>,
    min: Option<Minimum<'a>>,
    max: Option<Maximum<'a>>,
    multiple_of: Option<Number<'a>>,
    additional_items: Option<AdditionalItems<'a>>,
    unique_items: Option<UniqueItems<'a>>,
    default: Option<Box<DefaultValue<'a>>>,
    contains: Option<Contains<'a>>,
    format: Option<ItemFormat<'a>>,
    ty: Option<Box<PType<'a>>>,
    subschema_ref: Option<Box<SubSchema<'a>>>,
    items: Option<Items<'a>>,
    value: Option<DefinitiveOr<EnumOrConst<'a>>>,
    pattern: Option<Pat<'a>>,
    conditional: Vec<Composition<'a, Described<'a, ItemParameters<'a>>>>,

    /** zephyr specific **/
    required: Option<Definitive>,
}

#[derive(Debug)]
enum Contains<'a> {
    Subschema(Box<Described<'a, SubSchema<'a>>>),
    Enum(Enum<'a>),
    Const(Const<'a>),
    //Value(Box<EnumOrConst<'a>>),
}

type AdditionalItems<'a> = ExtraItems<'a, Additional>;
type UniqueItems<'a> = ExtraItems<'a, Unique>;

#[derive(Debug)]
pub enum Pat<'a> {
    Pattern(MaybeQuoted<Pattern<'a>>),
    Subschema(Box<Described<'a, SubSchema<'a>>>),
}

#[derive(Debug)]
pub enum Const<'a> {
    Value(MaybeQuoted<Literal<'a>>),
    Subschema(Box<Described<'a, SubSchema<'a>>>),
    Definitive(Definitive),
}

#[derive(Debug)]
struct Unique;
#[derive(Debug)]
enum ExtraItems<'a, K> {
    Bool(Definitive),
    Subschema(Box<Described<'a, SubSchema<'a>>>, core::marker::PhantomData<K>),
}

impl <'a, K> ExtraItems<'a, K> {
    fn new_bool(bool: Definitive) -> Self {
        Self::Bool(bool)
    }

    fn new_schema(subschema: Described<'a, SubSchema<'a>>) -> Self {
        Self::Subschema(Box::new(subschema), core::marker::PhantomData)
    }
}

#[derive(Default, Debug)]
pub struct Enum<'a> {
    variants: Vec<MaybeQuoted<Literal<'a>>>,
}

#[derive(Debug)]
enum Items<'a> {
    Items(Box<Described<'a, ItemParameters<'a>>>),
    ItemList(Vec<Described<'a, ItemParameters<'a>>>),
    Bool(Definitive),
}

/*
#[derive(Debug)]
pub enum PropertyValue<'a, T> {
    Direct(T),
    Nested(NestedItems<'a>),
}
*/

/*
#[derive(Debug, Default)]
struct NestedItems<'a> {
    items: Vec<Described<'a, Items<'a, Vec<EnumOrConst<'a>>>>>,
}
*/

/*
impl <'a> NestedItems<'a> {
    fn assume_items(&mut self, items: NestedItems<'a>) -> Result<(), ()> {
        //TODO
        /*
        match self.items.value {
            Some(_) => {
                todo!()
            }
            None => {
                self.items.value = Some(PropertyValue::Nested(items));
            }
        }
        */
        Ok(())
    }

    fn assume_values(&mut self, value: Described<'a, Option<EnumOrConst<'a>>>) -> Result<(), ()> {
        //TODO
        /*
        match &mut self.items.value {
            Some(PropertyValue::Direct(values)) => values.push(value),
            None => self.items.value = Some(PropertyValue::Direct(vec![value])),
            Some(_) => todo!(),
        }
        */
        Ok(())
    }
}
*/

#[derive(Debug)]
enum EnumOrConst<'a> {
    Enum(Enum<'a>),
    Const(Const<'a>),
}

#[derive(Debug)]
pub struct PNode<'a> {
    name: MaybeQuoted<Node<'a>>,
    default: Option<DefaultValue<'a>>,
    typesize: Option<Number<'a>>,
    subschema: Described<'a, SubSchema<'a>>,
    //value: Option<EnumOrConst<'a>>,
}

impl <'a> PNode<'a> {
    fn new(name: MaybeQuoted<Node<'a>>) -> Self {
        Self {
            name,
            default: None,
            typesize: None,
            subschema: Described::default(),
            //value: None,
            //items: Items::default(),
        }
    }
}

pub type AdditionalProperties<'a> = ExtraProperties<'a, Additional>;
pub type UnevaluatedProperties<'a> = ExtraProperties<'a, Unevaluated>;

#[derive(Debug)]
pub struct Additional;
#[derive(Debug)]
pub struct Unevaluated;
#[derive(Debug)]
pub enum ExtraProperties<'a, Kind> {
    Bool(Definitive),
    //TODO:
    Definition((), core::marker::PhantomData<&'a Kind>)
}

#[derive(Debug)]
pub enum Select<'a> {
    Bool(Definitive),
    Schema(Described<'a, SubSchema<'a>>),
}

#[derive(Default, Debug)]
pub struct Dependencies<'a> {
    //FIXME: these should be graphs.
    dependent_required: Vec<(MaybeQuoted<Node<'a>>, Vec<MaybeQuoted<Literal<'a>>>)>,
    dependent_schemas: Vec<(MaybeQuoted<Node<'a>>, SubSchema<'a>)>
}

#[derive(Debug)]
struct MultiInclude<'a> {
    name: MaybeQuoted<Include<'a>>,
    nested: NestedInclude<'a>,
}

impl <'a> MultiInclude<'a> {
    fn try_new(name: Option<MaybeQuoted<Include<'a>>>, allowlist: Option<Vec<MaybeQuoted<Literal<'a>>>>, blocklist: Option<Vec<MaybeQuoted<Literal<'a>>>>, nested: Option<NestedInclude<'a>>) -> Result<Self, ()> {
        if let Some(name) = name {
            let nested = NestedInclude::new(allowlist, blocklist, nested);

            Ok(Self {
                name,
                nested,
            })
        } else {
            todo!()
        }
    }
}


#[derive(Debug)]
struct NestedInclude<'a> {
    allowlist: Vec<MaybeQuoted<Literal<'a>>>,
    blocklist: Vec<MaybeQuoted<Literal<'a>>>,
    child_binding: Option<Box<NestedInclude<'a>>>,
}

impl <'a> NestedInclude<'a> {
    fn new(allowlist: Option<Vec<MaybeQuoted<Literal<'a>>>>, blocklist: Option<Vec<MaybeQuoted<Literal<'a>>>>, nested: Option<NestedInclude<'a>>) -> Self {
        let allowlist = allowlist.unwrap_or_default();
        let blocklist = blocklist.unwrap_or_default();
        let child_binding = nested.map(Box::new);
        Self {
            allowlist,
            blocklist,
            child_binding,
        }
    }
}

#[derive(Default, Debug)]
pub enum IncludeHeader<'a> {
    Single(MaybeQuoted<Include<'a>>),
    Multi(Vec<MaybeQuoted<Include<'a>>>),
    MultiComplex(Vec<MultiInclude<'a>>),
    #[default]
    Empty,
}

#[derive(Debug)]
struct MultiBusDevice<'a, K> {
    buses: Vec<MaybeQuoted<Literal<'a>>>,
    _k: core::marker::PhantomData<K>,
}

#[derive(Debug)]
enum DeviceBus<'a, K> {
    Single(MaybeQuoted<Literal<'a>>),
    Multi(MultiBusDevice<'a, K>)
}

#[derive(Debug)]
struct On;

pub type Bus<'a> = DeviceBus<'a, ()>;
pub type OnBus<'a> = DeviceBus<'a, On>;

#[derive(Debug)]
struct CellParameters<'a> {
    cells: Literal<'a>,
    params: Vec<MaybeQuoted<Literal<'a>>>,
}

impl <'a> CellParameters<'a> {
    fn new(cells: &'a str) -> Self {
        let cells = Literal::new(cells);
        Self {
            cells,
            params: Vec::new(),
        }
    }
}

#[derive(Default, Debug)]
pub struct Binding<'a> {
    maintainers: Option<Maintainers<'a>>,
    version: Option<Version<'a>>,
    title: Option<BindingTitle<'a>>,
    id: Option<Id<'a>>,
    metaschema: Option<SchemaKind>,
    schema: Described<'a, SubSchema<'a>>,
    examples: Option<Vec<Example<'a>>>,
    select: Option<Select<'a>>,
    defs: Option<SubSchema<'a>>,

    /** zephyr specific **/
    include: Option<IncludeHeader<'a>>,
    child_binding: Option<Box<Described<'a, Binding<'a>>>>,
    cell_params: Vec<CellParameters<'a>>,
    bus: Option<Bus<'a>>,
    on_bus: Option<OnBus<'a>>,
    /** end zephyr specific **/
    compatible: Option<CompatibleItems<'a>>,
}

impl <'a, 'b, T>  Noder<'a, 'b, T> {
    pub fn from_lex(lex: T, bump: &'b bumpalo::Bump) -> Self {
        Self {
            lex,
            bump,
            _p: core::marker::PhantomData,
        }
    }

    pub fn as_mut(&mut self) -> Noder<'a, 'b, &mut T> {
        let lex = &mut self.lex;
        Noder {
            lex,
            bump: self.bump,
            _p: core::marker::PhantomData,
        }
    }
}

impl <'a, 'b> Noder<'a, 'b, Lexer<'a>> {
    pub fn print_tokens(&mut self) -> Result<(), ()> {
        while let Some(tok) = self.next_token()? {
            println!("{tok:?}");
        }
        self.lex.reset();
        Ok(())
    }
}

type Nested<'a, 'b, 's> = Noder<'a, 'b, FlattenedLexer<'a, 's>>;

impl <'a, 'b, L: NestedLexer<'a>> Noder<'a, 'b, L> 
where 
    'b: 'a, 
{
    pub fn flatten(&mut self) -> Noder<'a, 'b, FlattenedLexer<'a, '_>> {
        let (indent, stored_indent) = self.stack_items();
        let lex = self.lex.lexer();

        let flex = FlattenedLexer::new(lex, indent, None);

        Noder {
            lex: flex,
            bump: self.bump,
            _p: core::marker::PhantomData,
        }
    }


    pub fn node_binding(&mut self) -> Result<Described<'a, Binding<'a>>, ()> {
        let mut binding = Described::default();
        self.node_binding_with_ctx(&mut binding)?;
        Ok(binding)
    }

    fn node_binding_with_ctx(&mut self, ctx: &mut Described<'a, Binding<'a>>) -> Result<(), ()> {
        while let Some(tok) = self.next_token()? {
            self.append_binding_node(ctx, tok)?;
        }
        Ok(())
    }

    fn node_deps(&mut self) -> Result<SubSchema<'a>, ()> {
        let subsch = self.node_subschema(Indent::EMPTY)?;
        Ok(subsch.item)
    }

    fn append_binding_node(&mut self, binding: &mut Described<'a, Binding<'a>>, tok: Token<'a>) -> Result<(), ()> {
        let desc = &mut binding.desc;
        let binding = &mut binding.item;
        match tok {
            Token::Comment(_) => (),
            Token::Seperator => (),
            Token::Version(v) => check_and_add!(binding.version, v),
            Token::Maintainers => check_and_add!(binding.maintainers, self.node_maintainers()?),
            Token::Select(s) => check_and_add!(binding.select, self.node_select(s)?),
            Token::Id(i) => check_and_add!(binding.id, self.node_id(i)?),
            Token::Schema(s) => check_and_add!(binding.metaschema, self.node_metaschema(s)?),
            Token::Description(_) => check_and_add!(*desc, self.node_description()?),
            Token::Title => check_and_add!(binding.title, self.node_multiline_title()?),
            Token::Examples => check_and_add!(binding.examples, self.node_examples()?),
            Token::Defs => check_and_add!(binding.defs, self.node_deps()?),

            Token::ChildBinding(indent) => check_and_add!(binding.child_binding, Box::new(self.node_child_binding(indent)?)),
            Token::Include(i) => check_and_add!(binding.include, self.node_include(i)?),
            Token::Bus(b) => check_and_add!(binding.bus, self.node_bus(b)?),
            Token::OnBus(b) => check_and_add!(binding.on_bus, self.node_on_bus(b)?),

            Token::Node(n) if n.item.item.is_cell_params() && n.item.item.value.is_none() => binding.cell_params.push(self.node_cell_params(n)?),
            Token::Compatible(c) => check_and_add!(binding.compatible, self.node_compatible(c)?),
            t => self.append_subschema_node(&mut binding.schema, t)?,
        }
        Ok(())
    }

    fn node_bus(&mut self, bus: Indented<Option<MaybeQuoted<Literal<'a>>>>) -> Result<DeviceBus<'a, ()>, ()> {
        self.node_device_bus(bus)
    }

    fn node_on_bus(&mut self, bus: Indented<Option<MaybeQuoted<Literal<'a>>>>) -> Result<DeviceBus<'a, On>, ()> {
        self.node_device_bus(bus)
    }


    fn node_device_bus<K>(&mut self, bus: Indented<Option<MaybeQuoted<Literal<'a>>>>) -> Result<DeviceBus<'a, K>, ()> {
        Ok(if let Some(lit) = bus.item {
            DeviceBus::Single(lit)
        } else {
            let mut this = self.indented(bus.indent());
            let mut this = this.flatten();
            match this.next_token()? {
                Some(Token::SequenceStart) => {
                    let buses = this.node_literal_sequence()?;

                    DeviceBus::Multi(MultiBusDevice {
                        buses,
                        _k: core::marker::PhantomData,
                    })
                }
                _ => todo!(),
            }
        })
    }

    fn node_cell_params(&mut self, node: Indented<MaybeQuoted<Node<'a>>>) -> Result<CellParameters<'a>, ()> {
        let indent = node.indent();

        match node.item.item.variant {
            Some(VariantIdent::CellParameters(p)) => {
                let mut params = CellParameters::new(p);
                self.node_cell_params_with_ctx(indent, &mut params)?;
                Ok(params)
            }
            _ => unreachable!(),
        }
    }

    fn node_cell_params_with_ctx(&mut self, indent: Indent, ctx: &mut CellParameters<'a>) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();

        while let Some(tok) = this.next_token()? {
            match tok {
                Token::ItemSpecifier(i) => {
                    this.node_itemized(i, &|this, params: &mut Vec<_>, tok| {
                        let item = tok.into_item()?;
                        let lit = item.item.map(|it| Literal::new(it.as_raw()));
                        params.push(lit);
                        Ok(())
                    }, &mut ctx.params)?;
                }
                t => todo!("unexpected tok {t:?}"),
            }
        }
        Ok(())
    }

    fn node_child_binding(&mut self, indent: Indent) -> Result<Described<'a, Binding<'a>>, ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();
        this.node_binding()
    }

    fn node_include(&mut self, inc: Indented<Option<MaybeQuoted<Include<'a>>>>) -> Result<IncludeHeader<'a>, ()> {
        if let Some(inc) = inc.item {
            Ok(IncludeHeader::Single(inc))
        } else {
            let indent = inc.indent();
            let mut inc = IncludeHeader::default();
            self.node_include_with_ctx(&mut inc, indent)?;
            Ok(inc)
        }
    }

    fn node_include_with_ctx(&mut self, inc: &mut IncludeHeader<'a>, indent: Indent) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();
        
        match this.next_token()? {
            Some(Token::SequenceStart) => {
                let seq = this.node_include_sequence()?;
                *inc = IncludeHeader::Multi(seq);
            }
            Some(t @ Token::ItemSpecifier(_)) => {
                let mut next_tok = Some(t);

                let mut includes = Vec::new();

                while let Some(Token::ItemSpecifier(i)) = next_tok {
                    let mut name = None;
                    let mut allowlist = None;
                    let mut blocklist = None;
                    let mut nested = None;
                    let mut state = (&mut name, &mut allowlist, &mut blocklist, &mut nested);

                    this.node_itemized(i, &|this, (name, allowlist, blocklist, nested): &mut (&mut _, &mut _, &mut _, &mut _), tok| this.append_include_multi(name, allowlist, blocklist, nested, tok), &mut state)?;

                    let mut multi_inc = MultiInclude::try_new(name, allowlist, blocklist, nested)?;
                    includes.push(multi_inc);

                    next_tok = this.next_token()?;
                }
                *inc = IncludeHeader::MultiComplex(includes);
            }
            Some(t) => {
                let mut next_tok = Some(t);

                while let Some(tok) = next_tok {
                    this.skip_token(tok)?;
                    next_tok = this.next_token()?;
                }
            }
            _ => todo!()
        }
        Ok(())
    }

    fn append_include_multi(&mut self, name: &mut Option<MaybeQuoted<Include<'a>>>, allowlist: &mut Option<Vec<MaybeQuoted<Literal<'a>>>>, blocklist: &mut Option<Vec<MaybeQuoted<Literal<'a>>>>, nested: &mut Option<NestedInclude<'a>>, tok: Token<'a>) -> Result<(), ()> {
        match tok {
            Token::IncludeName(n) => check_and_add!(*name, n.item),
            t @ Token::Item(_) => {
                if name.is_some() {
                    todo!()
                }
                let lit = t.into_literal()?;
                *name = Some(lit.map(|mq| Include::new(mq.lit)));
            }
            t => self.append_child_include_multi(allowlist, blocklist, nested, t)?,
        }
        Ok(())
    }

    fn append_child_include_multi(&mut self, allowlist: &mut Option<Vec<MaybeQuoted<Literal<'a>>>>, blocklist: &mut Option<Vec<MaybeQuoted<Literal<'a>>>>, child_binding: &mut Option<NestedInclude<'a>>, tok: Token<'a>) -> Result<(), ()> {
        match tok {
            Token::ChildBinding(i) => {
                if child_binding.is_some() {
                    todo!()
                }
                let mut allowlist = None;
                let mut blocklist = None;
                let mut nested_inc = None;

                let mut this = self.indented(i);
                let mut this = this.flatten();
                while let Some(tok) = this.next_token()? {
                    this.append_child_include_multi(&mut allowlist, &mut blocklist, &mut nested_inc, tok)?;
                }

                *child_binding = Some(NestedInclude::new(allowlist, blocklist, nested_inc));
            }
            Token::IncludePropertyAllowlist(i) => {
                if allowlist.is_some() {
                    todo!()
                }
                let mut allow = Vec::new();

                let mut this = self.indented(i);
                let mut this = this.flatten();

                while let Some(Token::ItemSpecifier(i)) = this.next_token()? {
                    this.node_itemized(i, &|this, ctx: &mut Vec<_>, tok| {
                        let item = tok.into_literal()?;
                        ctx.push(item);
                        Ok(())
                    }, &mut allow)?;
                }
                *allowlist = Some(allow);
            }
            Token::IncludePropertyBlocklist(i) => {
                if blocklist.is_some() {
                    todo!()
                }
                let mut block = Vec::new();
                let mut this = self.indented(i);
                let mut this = this.flatten();

                while let Some(Token::ItemSpecifier(i)) = this.next_token()? {
                    this.node_itemized(i, &|this, ctx: &mut Vec<_>, tok| {
                        let item = tok.into_literal()?;
                        ctx.push(item);
                        Ok(())
                    }, &mut block)?;
                }

                *blocklist = Some(block);
            }
            t => self.skip_token(t)?,
        }
        Ok(())
    }



    fn node_subschema(&mut self, indent: Indent) -> Result<Described<'a, SubSchema<'a>>, ()> {
        let mut schema = Described::default();
        self.node_subschema_with_ctx(&mut schema, indent)?;
        Ok(schema)
    }

    fn node_subschema_with_ctx(&mut self, schema: &mut Described<'a, SubSchema<'a>>, indent: Indent) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();

        while let Some(tok) = this.next_token()? {
            this.append_subschema_node(schema, tok)?;
        }
        Ok(())
    }

    fn node_multiline_title(&mut self) -> Result<BindingTitle<'a>, ()> {
        let mut kind = None;
        let mut this = self.indented(Indent::EMPTY);
        let mut this = this.flatten();
        while let Some(Token::MultilineTitle(line)) = this.next_token()? {
            match kind.as_mut() {
                Some(BindingTitle::Single(t)) => {
                    kind = Some(BindingTitle::Multiline(vec![TitleLine::new(t.as_raw()), line]))
                }
                Some(BindingTitle::Multiline(m)) => m.push(line),
                None => kind = Some(BindingTitle::Single(line)),
            }
        }

        if let Some(title) = kind {
            Ok(title)
        } else {
            todo!("empty title")
        }
    }

    fn append_subschema_node(&mut self, schema: &mut Described<'a, SubSchema<'a>>, tok: Token<'a>) -> Result<(), ()> {
        let desc = &mut schema.desc;
        let schema = &mut schema.item;
        //println!("token in subschema node: {tok:?}");
        match tok {
            Token::Description(_) => check_and_add!(*desc, self.node_description()?),
            Token::Required(r) => check_and_add!(schema.required, self.node_required(r)?),
            Token::Properties(p) => check_and_add!(schema.properties, self.node_properties(p)?),
            Token::PatternProperties(p) => check_and_add!(schema.pattern_properties, self.node_pattern_properties(p)?),
            Token::Dependencies(d) => self.node_dependencies_with_ctx(d, &mut schema.dependencies)?,
            Token::DependentRequired(d) => self.node_dependent_required_with_ctx(d, &mut schema.dependencies)?,
            Token::DependentSchemas(d) => self.node_dependent_schemas_with_ctx(d, &mut schema.dependencies)?,
            Token::AdditionalProperties(a) => check_and_add!(schema.additional_properties, self.node_additional_properties(a)?),
            Token::UnevaluatedProperties(a) => check_and_add!(schema.unevaluated_properties, self.node_unevaluated_properties(a)?),
            Token::Node(n) => {
                let node = self.node_node(n)?;
                schema.nodes.push(node);
            }
            //Token::Ref(r) => check_and_add!(schema.subschema_ref, Box::new(self.handle_ref(r)?)),
            Token::OneOf(o) => {
                let oneof = self.node_oneof(&|t, ctx, tok| t.append_subschema_node(ctx, tok), o)?;
                schema.conditional_comp.push(Composition::OneOf(oneof))
            }
            Token::AllOf(o) => {
                let allof = self.node_allof(&|this, ctx, tok| this.append_subschema_node(ctx, tok), o)?;
                schema.conditional_comp.push(Composition::AllOf(allof))
            }
            Token::AnyOf(o) => {
                let anyof = self.node_anyof(&|this, ctx, tok| this.append_subschema_node(ctx, tok), o)?;
                schema.conditional_comp.push(Composition::AnyOf(anyof))
            }
            Token::If(o) => {
                let cond = self.node_conditional(&|this, ctx, tok| this.append_subschema_node(ctx, tok), o)?;
                schema.conditional_comp.push(Composition::Conditional(Box::new(cond)))
            }
            Token::Not(n) => {
                let not = self.node_not(&|this, ctx, tok| this.append_subschema_node(ctx, tok), n)?;
                schema.conditional_comp.push(Composition::Not(not))
            }
            Token::Select(s) => {
                let sel = self.node_select(s)?;
            }
            t => self.append_item_parameters(&mut schema.item_params, t)?,
        }
        Ok(())
    }

    fn node_deprecated(&mut self, depr: Indented<Definitive>) -> Result<Definitive, ()> {
        Ok(depr.item)
    }

    fn node_id(&mut self, id: Option<Id<'a>>) -> Result<Id<'a>, ()> {
        if let Some(id) = id {
            Ok(id)
        } else {
            todo!()
        }
    }

    fn node_metaschema(&mut self, metaschema: Option<Schema<'a>>) -> Result<SchemaKind, ()> {
        if let Some(schema) = metaschema {
            //TODO: actually check what the metaschema is.
            Ok(SchemaKind::Base)
        } else {
            todo!()
        }
    }

    fn node_extra_properties<K>(&mut self, indent: Indented<Option<Definitive>>) -> Result<Described<'a, ExtraProperties<'a, K>>, ()> {
        Ok(if let Some(bool) = indent.item {
            Described::new(ExtraProperties::Bool(bool), None)
        }else {
            let subsch = self.node_subschema(indent.indent());
            Described::new(ExtraProperties::Definition((), core::marker::PhantomData), None)
        })
    }

    fn node_additional_properties(&mut self, add_props: Indented<Option<Definitive>>) -> Result<Described<'a, AdditionalProperties<'a>>, ()> {
        self.node_extra_properties(add_props)
    }

    fn node_unevaluated_properties(&mut self, uneval_props: Indented<Option<Definitive>>) -> Result<Described<'a, UnevaluatedProperties<'a>>, ()> {
        self.node_extra_properties(uneval_props)
    }

    fn node_extra_items<K>(&mut self, indent: Indented<Option<Definitive>>) -> Result<ExtraItems<'a, K>, ()> {
        if let Some(bool) = indent.item {
            Ok(ExtraItems::new_bool(bool))
        } else {
            let subsch = self.node_subschema(indent.indent())?;
            Ok(ExtraItems::new_schema(subsch))
        }
    }

    fn node_additional_items(&mut self, additional: Indented<Option<Definitive>>) -> Result<AdditionalItems<'a>, ()> {
        self.node_extra_items(additional)
    }

    fn node_unique_items(&mut self, unique: Indented<Option<Definitive>>) -> Result<UniqueItems<'a>, ()> {
        self.node_extra_items(unique)
    }

    fn node_typesize(&mut self, ts: Indented<DefinitiveOr<Number<'a>>>) -> Result<Number<'a>, ()> {
        match ts.item {
            DefinitiveOr::Other(num) => Ok(num),
            _ => todo!(),
        }
    }

    fn node_examples(&mut self) -> Result<Vec<Example<'a>>, ()> {
        let mut examples = Vec::new();
        while let Some(tok) = self.peek_token()? {
            match tok {
                Token::Example(_) => {
                    let ex = self.pop_saved_token().unwrap();
                    match ex {
                        Token::Example(e) => {
                            examples.push(e)
                        }
                        _ => unreachable!(),
                    }
                }
                _ => break,
            }
        }
        Ok(examples)
    }

    fn node_select(&mut self, select: Indented<Option<Definitive>>) -> Result<Select<'a>, ()> {
        let kind = if let Some(bool) = select.item {
            Select::Bool(bool)
        } else {
            let schema = self.node_subschema(select.indent())?;
            Select::Schema(schema)
        };

        Ok(kind)
    }

    fn append_dependent_schema(&mut self, node: Indented<MaybeQuoted<Node<'a>>>, deps: &mut Dependencies<'a>) -> Result<(), ()> {
        let schema = self.node_subschema(node.indent())?;
        deps.dependent_schemas.push((node.item, schema.item));
        Ok(())
    }

    fn append_dependent_required(&mut self, node: Indented<MaybeQuoted<Node<'a>>>, deps: &mut Dependencies<'a>) -> Result<(), ()> {
        let mut dependents = Vec::new();
        let mut this = self.indented(node.indent());
        let mut this = this.flatten();

        //let next_token = this.next_token()?;
        //println!("next token: {next_token:?}");

        while let Some(tok) = this.next_token()? {
            match tok {
                Token::SequenceStart => dependents.extend(this.node_literal_sequence()?),
                Token::ItemSpecifier(i) => this.node_itemized(i, &|this, deps: &mut Vec<_>, tok| Ok(deps.push(tok.into_item()?.item.map(Into::into))), &mut dependents)?,
                tok => {
                    let mut this = this.indented(node.indent());
                    let mut this = this.flatten();
                    let item = tok.into_item()?;
                    dependents.push(item.item.map(|i| i.into()));

                    while let Some(tok) = this.next_token()? {
                        let item = tok.into_item()?;
                        dependents.push(item.item.map(|i| i.into()));
                    }
                }
            }
        }
        deps.dependent_required.push((node.item, dependents));
        Ok(())
    }

    fn append_dependency(&mut self, node: Indented<MaybeQuoted<Node<'a>>>, deps: &mut Dependencies<'a>) -> Result<(), ()> {
        if let Some(tok) = self.peek_token()? {
            if let Token::SequenceStart = tok {
                self.pop_saved_token();
                self.append_dependent_required(node, deps)?;
            } else {
                self.append_dependent_schema(node, deps)?;
            }
        }
        Ok(())
    }

    fn node_dependencies_with_ctx(&mut self, indent: Indent, deps: &mut Dependencies<'a>) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();
        while let Some(tok) = this.next_token()? {
            let node = tok.into_node()?;

            if let Some(v) = node.item.item.value.as_ref() {
                println!("skipping {node:?}");
                continue;
            }

            /*
            let mut this = this.indented(node.indent());
            let mut this = this.flatten();
            */

            let mut lex = this.lexer();
            let peeked = lex.peek_token()?;
            //let mut this = this.indented(Indent::EMPTY);

            //println!("peeked token: {peeked:?}");

            match peeked {
                Some(Token::ItemSpecifier(_) | Token::SequenceStart) => this.append_dependent_required(node, deps)?,
                Some(_) => this.append_dependent_schema(node, deps)?,
                None => todo!(),
            }
        }
        Ok(())
    }

    fn node_dependent_required_with_ctx(&mut self, indent: Indent, deps: &mut Dependencies<'a>) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();
        while let Some(tok) = this.next_token()? {
            let node = tok.into_node()?;

            if let Some(v) = node.item.item.value.as_ref() {
                println!("skipping {node:?}");
                continue;
            }

            this.append_dependent_required(node, deps)?;
            //this.erase_stored();
        }
        Ok(())
    }

    fn node_dependent_schemas_with_ctx(&mut self, indent: Indent, ctx: &mut Dependencies<'a>) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();
        while let Some(tok) = this.next_token()? {
            let node = tok.into_node()?;

            if let Some(v) = node.item.item.value.as_ref() {
                println!("skipping {node:?}");
                continue;
            }

            this.append_dependent_schema(node, ctx)?;
        }
        Ok(())
    }

    fn node_maintainers(&mut self) -> Result<Maintainers<'a>, ()> {
        let mut maintainers = Vec::new();
        let mut this = self.indented(Indent::EMPTY);
        let mut this = this.flatten();
        let mut first = true;

        let mut contacts = Vec::new();
        let mut name = None;

        while let Some(tok) = this.next_token()? {
            match tok {
                Token::Maintainer => {
                    if !first {
                        let emails = core::mem::take(&mut contacts);
                        let name = core::mem::take(&mut name);

                        maintainers.push(Maintainer::new(name, emails))
                    } else {
                        first = false;
                    }
                }
                Token::MaintainerName(n) => check_and_add!(name, n),
                Token::MaintainerContact(e) => contacts.push(e),
                Token::Comma => (),
                _ => todo!()
            }
        }
        Ok(Maintainers { maintainers })
    }

    fn append_properties(&mut self, props: &mut SubschemaProperties<'a>, tok: Token<'a>) -> Result<(), ()> {
        match tok {
            Token::Node(n) => {
                let node = self.node_node(n)?;
                props.props.push(node);
            }
            Token::NodeName(n) => check_and_add!(props.name, self.node_nodename(n)?),
            Token::Compatible(c) => check_and_add!(props.compatible, self.node_compatible(c)?),
            Token::PatternProperties(p) => check_and_add!(props.pattern_properties, self.node_pattern_properties(p)?),
            Token::Format(f) => check_and_add!(props.format, self.node_format(f)?),
            t => {
                let node = self.node_node(t.into_node()?)?;
                props.props.push(node);
            }
        }
        Ok(())
    }

    fn node_properties_with_ctx(&mut self, it: Indent, props: &mut SubschemaProperties<'a>) -> Result<(), ()> {
        let mut this = self.indented(it);
        let mut this = this.flatten();
        while let Some(tok) = this.next_token()? {
            this.append_properties(props, tok)?;
        }
        Ok(())
    }

    fn node_properties(&mut self, it: Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>) -> Result<Properties<'a>, ()> {
        if let Some(it) = it.item {
            match it {
                DefinitiveOr::Definite(d) => Ok(Properties::Bool(d)),
                _ => todo!(),
            }
        } else {
            let mut properties = SubschemaProperties::default();
            self.node_properties_with_ctx(it.indent(), &mut properties)?;
            Ok(Properties::Schema(properties))
        }
    }

    fn node_enum_with_ctx(&mut self, indent: Indent, enm: &mut Enum<'a>) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();
        while let Some(tok) = this.next_token()? {
            this.append_enum(tok, enm)?;
        }
        Ok(())
    }

    fn append_enum(&mut self, token: Token<'a>, enm: &mut Enum<'a>) -> Result<(), ()> {
        match token {
            Token::SequenceStart => {
                let seq = self.node_literal_sequence()?;
                enm.variants = seq;
            }
            Token::Items(i) => {
                let items = self.node_items(i)?;
            }
            Token::Type(ty) => {
                let ty = self.node_type(ty)?;
            }
            Token::ItemSpecifier(i) => {
                self.node_itemized(i, &|this, variants: &mut Vec<MaybeQuoted<Literal>>, tok| {
                    let item = tok.into_item()?;
                    variants.push(item.item.map(Into::into));
                    Ok(())
                }, &mut enm.variants)?;
            }
            t => {
                println!("skipping token in enum");
                self.skip_token(t)?
            }
        }
        Ok(())
    }

    fn node_enum(&mut self, indent: Indent) -> Result<Enum<'a>, ()> {
        let mut enm = Enum::default();
        self.node_enum_with_ctx(indent, &mut enm)?;
        Ok(enm)
    }

    fn node_max_items(&mut self, i: Indented<Option<DefinitiveOr<Number<'a>>>>) -> Result<MaxItems<'a>, ()> {
        self.node_item_limit(i)
    }

    fn node_item_limit<K>(&mut self, i: Indented<Option<DefinitiveOr<Number<'a>>>>) -> Result<ItemLimit<'a, K>, ()> {
        if let Some(num) = i.item {
            match num {
                DefinitiveOr::Other(num) => Ok(ItemLimit::Value(num)),
                _ => todo!(),
            }
        } else {
            let mut min = None;
            let mut max = None;
            let mut value = None;

            let mut this = self.indented(i.indent());
            let mut this = this.flatten();
            while let Some(tok) = this.next_token()? {
                match tok {
                    Token::Minimum(num) => {
                        if value.is_some() {
                            todo!()
                        }
                        check_and_add!(min, this.node_minimum(num)?);
                    }
                    Token::ExclusiveMinimum(num) => {
                        if value.is_some() {
                            todo!()
                        }
                        check_and_add!(min, this.node_minimum_exclusive(num)?);
                    }
                    Token::Maximum(num) => {
                        if value.is_some() {
                            todo!()
                        }
                        check_and_add!(max, this.node_maximum(num)?);
                    }
                    Token::ExclusiveMaximum(num) => {
                        if value.is_some() {
                            todo!()
                        }
                        check_and_add!(max, this.node_maximum_exclusive(num)?);

                    }
                    Token::Const(val) => {
                        if min.is_some() || max.is_some() {
                            todo!()
                        }

                        match val.item {
                            Some(DefinitiveOr::Other(num)) => value = Some(Number::new(num.item.lit)),
                            _ => todo!(),
                        }
                    }
                    t => {
                        println!("skipping token in item limit");
                        this.skip_token(t)?
                    }
                }
            }

            Ok(if min.is_some() || max.is_some() {
                ItemLimit::Range {
                    min,
                    max,
                    _k: core::marker::PhantomData,
                }
            } else if let Some(v) = value {
                ItemLimit::Value(v)
            } else {
                todo!()
            })
        }
    }

    fn node_multiple_of(&mut self, i: Indented<DefinitiveOr<Number<'a>>>) -> Result<Number<'a>, ()> {
        match i.item {
            DefinitiveOr::Other(o) => Ok(o),
            _ => todo!()
        }
    }

    fn node_min_items(&mut self, i: Indented<Option<DefinitiveOr<Number<'a>>>>) -> Result<MinItems<'a>, ()> {
        self.node_item_limit(i)
    }

    fn node_default(&mut self, def: Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>) -> Result<DefaultValue<'a>, ()> {
        if let Some(def) = def.item {
            match def {
                DefinitiveOr::Other(d) => Ok(DefaultValue::Literal(d)),
                DefinitiveOr::Definite(d) => Ok(DefaultValue::Definite(d)),
            }
        } else {
            let mut ty = None;
            let mut val = None;
            let mut vals = None;
            let mut this = self.indented(def.indent());
            let mut this = this.flatten();
            while let Some(tok) = this.next_token()? {
                match tok {
                    Token::Type(t) => check_and_add!(ty, this.node_type(t)?),
                    Token::Const(c) => {
                        if let Some(v) = c.item {
                            match v {
                                DefinitiveOr::Other(c) => check_and_add!(val, c),
                                _ => todo!(),
                            }
                        } else {
                            todo!()
                        }
                    }
                    Token::SequenceStart => {
                        let seq = this.node_literal_sequence()?;
                        check_and_add!(vals, seq);
                    }
                    t => {
                        println!("skipping token in default");
                        this.skip_token(t)?
                    }
                }
            }
            match (ty, val, vals) {
                (Some(ty), None, None) => Ok(DefaultValue::Type(ty)),
                (None, Some(val), None) => Ok(DefaultValue::Literal(val)),
                (None, None, Some(vals)) => Ok(DefaultValue::Array(vals)),
                _ => todo!()
            }
        }
    }

    fn node_pattern_properties(&mut self, prop_indent: Indent) -> Result<PatternProperties<'a>, ()> {
        let mut patterns = Vec::new();
        let mut this = self.indented(prop_indent);
        let mut this = this.flatten();

        while let Some(tok) = this.next_token()? {
            match tok {
                Token::Node(n) => {
                    let n = this.node_node(n)?;
                }
                Token::Ref(refr) => {
                    let subsch = this.handle_ref(refr)?;
                }
                t => {
                    println!("skipping token in pattern properties");
                    this.skip_token(t)?
                }
            }
        }
        Ok(PatternProperties { patterns, reference: None, })
    }

    fn node_nodename(&mut self, nodename_indent: Indent) -> Result<Described<'a, NodeName<'a>>, ()> {
        let mut descr = Described::default();

        let mut this = self.indented(nodename_indent);
        let mut this = this.flatten();

        while let Some(tok) = this.next_token()? {
            match tok {
                Token::Description(_) => check_and_add!(descr.desc, this.node_description()?),
                t => this.append_item_parameters(&mut descr.item, t)?,
            }
        }

        Ok(descr.map(|params| NodeName { params }))
    }

    fn node_type(&mut self, ty: Indented<Option<DefinitiveOr<MaybeQuoted<Type<'a>>>>>) -> Result<PType<'a>, ()> {
        if let Some(t) = ty.item {
            match t {
                DefinitiveOr::Other(o) => return Ok(PType::Single(o)),
                _ => todo!(),
            }
        } else {
            let mut this = self.indented(ty.indent());
            let mut this = this.flatten();

            if let Some(tok) = this.next_token()? {
                match tok {
                    Token::SequenceStart => {
                        let seq = this.node_type_sequence()?;
                        Ok(PType::Multi(seq))
                    }
                    t => {
                        let mut descr = Described::default();

                        let mut next_tok = Some(t);

                        while let Some(tok) = next_tok {
                            match tok {
                                Token::Description(_) => check_and_add!(descr.desc, this.node_description()?),
                                t => this.append_item_parameters(&mut descr.item, t)?,
                            }
                            next_tok = this.next_token()?;
                        }
                        Ok(PType::Items(descr))
                    }
                }
            } else {
                todo!()
            }
        }
    }

    fn node_include_sequence(&mut self) -> Result<Vec<MaybeQuoted<Include<'a>>>, ()> {
        let mut seq = Vec::new();
        let mut has_comma = true;
        while let Some(tok) = self.next_token()? {
            match tok {
                Token::SequenceItem(i) => {
                    if !has_comma {
                        todo!()
                    }
                    has_comma = false;

                    seq.push(i.map(|str| Include::new(str.as_raw())));
                }
                Token::Comma => {
                    if has_comma {
                        todo!()
                    }
                    has_comma = true;
                }
                Token::SequenceEnd => break,
                _ => todo!(),
            }
        }
        Ok(seq)
    }

    fn node_type_sequence(&mut self) -> Result<Vec<MaybeQuoted<Type<'a>>>, ()> {
        let mut seq = Vec::new();
        let mut has_comma = true;
        while let Some(tok) = self.next_token()? {
            match tok {
                Token::SequenceItem(i) => {
                    if !has_comma {
                        todo!()
                    }
                    has_comma = false;

                    seq.push(i.map(|str| Type::new(str.as_raw())));
                }
                Token::Comma => {
                    if has_comma {
                        todo!()
                    }
                    has_comma = true;
                }
                Token::SequenceEnd => break,
                _ => todo!(),
            }
        }
        Ok(seq)
    }

    fn node_item_param_mapping(&mut self, params: &mut ItemParameters<'a>) -> Result<(), ()> {

        let mut has_comma = true;
        while let Some(tok) = self.next_token()? {
            match tok {
                Token::MappingItem(m) => {
                    if !has_comma {
                        todo!()
                    }

                    let (key, value) = m.kv_pair();
                    
                    if let Some(value) = value {
                        match key.item {
                            "$ref" => {
                                let r = self.handle_ref(Indented::new(Some(value.map(|mq| mq.map(|lit| lit.into()))), 0))?;
                                check_and_add!(params.subschema_ref, Box::new(r));
                            }
                            "type" => {
                                let ty = self.node_type(Indented::new(Some(value.map(|mq| mq.map(|lit| Type::new(lit.lit)))), 0))?;
                                check_and_add!(params.ty, Box::new(ty));
                            }
                            key => todo!("missed key: {key:?}"),
                        }
                    }

                    has_comma = false;
                }
                Token::Comma => {
                    if has_comma {
                        todo!()
                    }
                    has_comma = true;
                }
                Token::MappingEnd => break,
                t => unreachable!("unreachable: {t:?}"),
            }
        }
        Ok(())
    }

    fn node_literal_sequence(&mut self) -> Result<Vec<MaybeQuoted<Literal<'a>>>, ()> {
        let mut seq = Vec::new();
        let mut has_comma = true;
        while let Some(tok) = self.next_token()? {
            match tok {
                Token::SequenceItem(i) => {
                    if !has_comma {
                        todo!()
                    }
                    has_comma = false;

                    seq.push(i.map(|str| Literal::new(str.as_raw())));
                }
                Token::Comma => {
                    if has_comma {
                        todo!()
                    }
                    has_comma = true;
                }
                Token::SequenceEnd => break,
                t => todo!("{t:?}"),
            }
        }
        Ok(seq)
    }

    fn node_description(&mut self) -> Result<Description<'a>, ()> {
        let mut lines = Vec::new();
        while let Some(tok) = self.lex.peek_token()? {
            match tok {
                Token::NewlineDescriptionLine(_) => {
                    let tok = self.lex.pop_saved_token().unwrap();
                    match tok {
                        Token::NewlineDescriptionLine(l) => {
                            let DescriptionLine {
                                line,
                                k,
                            } = l;

                            //SAFETY: newlines will always be > 0
                            let newlines = unsafe {
                                NonZeroUsize::new_unchecked(k.newlines)
                            };

                            lines.push((line, Some(newlines)));
                        }
                        _ => unreachable!(),
                    }
                }
                Token::InlineDescriptionLine(_) => {
                    let tok = self.lex.pop_saved_token().unwrap();
                    match tok {
                        Token::InlineDescriptionLine(l) => {
                            let DescriptionLine {
                                line,
                                ..
                            } = l;
                            lines.push((line, None));
                        }
                        _ => unreachable!(),
                    }
                }
                _ => break,
            }
        }
        Ok(Description {
            lines
        })
    }

    fn node_compatible(&mut self, comp: Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>) -> Result<CompatibleItems<'a>, ()> {
        let compatible = if let Some(bool) = comp.item {
            //println!("\n\ncomp value: {bool:?}\n\n");
            //self.lexer().skipped_any_token = true;
            CompatibleItems::Any
        } else {
            let mut described = Described::default();

            let mut this = self.indented(comp.indent());
            let mut this = this.flatten();

            while let Some(tok) = this.next_token()? {
                match tok {
                    Token::Description(_) => check_and_add!(described.desc, this.node_description()?),
                    t => this.append_item_parameters(&mut described.item, t)?,
                }
            }
            CompatibleItems::Items(described)
        };
        Ok(compatible)
    }

    fn append_node(&mut self, tok: Token<'a>, node: &mut Described<'a, PNode<'a>>) -> Result<(), ()> {
        let desc = &mut node.desc;
        let node = &mut node.item;

        match tok {
            Token::Description(_) => check_and_add!(*desc, self.node_description()?),
            Token::Default(d) => check_and_add!(node.default, self.node_default(d)?),
            Token::TypeSize(ts) => check_and_add!(node.typesize, self.node_typesize(ts)?),
            t => self.append_subschema_node(&mut node.subschema, t)?,
        }
        Ok(())
    }

    fn node_pattern(&mut self, pat: Indented<Option<DefinitiveOr<MaybeQuoted<Pattern<'a>>>>>) -> Result<Pat<'a>, ()> {
        if let Some(pat) = pat.item {
            match pat {
                DefinitiveOr::Other(p) => Ok(Pat::Pattern(p)),
                _ => todo!(),
            }
        } else {
            let subsch = self.node_subschema(pat.indent())?;
            Ok(Pat::Subschema(Box::new(subsch)))
        }
    }

    fn node_limit<K>(&mut self, lim: Indented<DefinitiveOr<Number<'a>>>, inclusive: bool) -> Result<Limit<'a, K>, ()> {
        match lim.item {
            DefinitiveOr::Other(o) => Ok(Limit::new(o, inclusive)),
            _ => todo!(),
        }
    }

    fn node_minimum(&mut self, min: Indented<DefinitiveOr<Number<'a>>>) -> Result<Minimum<'a>, ()> {
        self.node_limit(min, true)
    }

    fn node_minimum_exclusive(&mut self, min: Indented<DefinitiveOr<Number<'a>>>) -> Result<Minimum<'a>, ()> {
        self.node_limit(min, true)
    }

    fn node_maximum(&mut self, max: Indented<DefinitiveOr<Number<'a>>>) -> Result<Maximum<'a>, ()> {
        self.node_limit(max, true)
    }

    fn node_maximum_exclusive(&mut self, max: Indented<DefinitiveOr<Number<'a>>>) -> Result<Maximum<'a>, ()> {
        self.node_limit(max, false)
    }

    fn node_const(&mut self, c: Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>) -> Result<Const<'a>, ()> {
        if let Some(lit) = c.item {
            //println!("{lit:?}");
            Ok(match lit {
                DefinitiveOr::Other(c) => Const::Value(c),
                DefinitiveOr::Definite(d) => Const::Definitive(d),
            })
        } else {
            let subsch = self.node_subschema(c.indent())?;
            Ok(Const::Subschema(Box::new(subsch)))
        }
    }

    fn node_node_with_ctx(&mut self, indent: Indent, node: &mut Described<'a, PNode<'a>>) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();
        while let Some(tok) = this.next_token()? {
            this.append_node(tok, node)?;
        }
        Ok(())
    }

    fn node_node(&mut self, indented: Indented<MaybeQuoted<Node<'a>>>) -> Result<Described<'a, PNode<'a>>, ()> {
        //println!("noding node");
        let indent = indented.indent();
        let mut node = Described::new(PNode::new(indented.item), None);
        self.node_node_with_ctx(indent, &mut node)?;
        Ok(node)
    }

    fn node_anyof<T: Default, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(&mut self, f: &F, indent: Indent) -> Result<AnyOf<'a, T>, ()> {
        self.node_comp(f, indent)
    }

    fn node_allof<T: Default, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(&mut self, f: &F, indent: Indent) -> Result<AllOf<'a, T>, ()> {
        self.node_comp(f, indent)
    }

    fn node_oneof<T: Default, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(&mut self, f: &F, indent: Indent) -> Result<OneOf<'a, T>, ()> {
        self.node_comp(f, indent)
    }

    fn node_comp<T: Default, K, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(&mut self, f: &F, indent: Indent) -> Result<Comp<'a, T, K>, ()> {
        let mut comp = Comp::default();
        self.node_comp_with_ctx(f, &mut comp, indent)?;
        Ok(comp)
    }

    fn node_comp_with_ctx<T: Default, K, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(& mut self, f: &F, t: &mut Comp<'a, T, K>, indent: Indent) -> Result<(), ()> {
        let mut this = self.indented(indent.clone());
        let mut this = this.flatten();

        let mut specifier = false;
        let mut raw = false;

        let mut def = None;
        while let Some(tok) = this.next_token()? {
            match tok {
                Token::ItemSpecifier(i) => {
                    if raw {
                        todo!("mixing items and normal in composites :(")
                    }
                    let mut wrap = (&mut def, &mut*t);
                    this.node_itemized(i, &|this, (def, comp): &mut (&mut _, &mut _), tok| this.append_comp(f, comp, tok, def), &mut wrap);

                    if let Some(def) = core::mem::take(&mut def) {
                        t.variants.push(Composition::Item(def));
                    }
                    specifier = true;
                }
                tok => {
                    if specifier {
                        todo!("mixing items and normal in composites :(")
                    }

                    this.append_comp(f, &mut*t, tok, &mut def)?;
                    raw = true;
                }
            }
        }

        if specifier {
            Ok(())
        } else if raw {
            if let Some(def) = core::mem::take(&mut def) {
                t.variants.push(Composition::Item(def));
                Ok(())
            } else {
                todo!()
            }
        } else {
            todo!()
        }
    }

    /*
    fn node_comp_item<T: Default, K, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(& mut self, f: &F, t: &mut Comp<'a, T, K>, indent: Indent) -> Result<(), ()> {

        
    }
    */


    fn node_condition(&mut self, if_indent: Indent) -> Result<Described<'a, SubSchema<'a>>, ()> {
        let mut this = self.indented(if_indent);
        let mut this = this.flatten();

        let mut subsch = Described::default();

        while let Some(tok) = this.next_token()? {
            this.append_subschema_node(&mut subsch, tok)?;
        }
        Ok(subsch)
    }

    fn node_result<T: Default, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(&mut self, f: &F) -> Result<T, ()> {
        let mut def = T::default();
        //self.erase_stored();
        match self.next_token()? {
            Some(Token::Then(t)) => {
                let mut this = self.indented(t);
                let mut this = this.flatten();
                while let Some(tok) = this.next_token()? {
                    f(&mut this, &mut def, tok)?;
                }
            }
            _ => (),
        }
        Ok(def)
    }

    fn node_else<T: Default, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(&mut self, f: &F) -> Result<Option<T>, ()> {
        let def = match self.peek_token()? {
            Some(Token::Else(e)) => {
                let indent = e.clone();
                let _ = self.pop_saved_token();
                let mut def = T::default();
                let mut this = self.indented(indent);
                let mut this = this.flatten();
                while let Some(tok) = this.next_token()? {
                    f(&mut this, &mut def, tok)?;
                }
                Some(def)
            }
            _ => None,
        };
        Ok(def)
    }
    fn node_conditional<T: Default, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(&mut self, f: &F, indent: Indent) -> Result<Conditional<'a, T>, ()> {
        let condition = self.node_condition(indent.clone())?;

        let result = self.node_result(f)?;

        let alt = self.node_else(f)?;

        Ok(Conditional::new(condition, result, alt))
    }

    fn node_not<T: Default, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(&mut self, f: &F, indented: Indented<Option<DefinitiveOr<MaybeQuoted<Literal<'a>>>>>) -> Result<Not<'a, T>, ()> {
        if let Some(item) = indented.item {
            Ok(Not::new(Composition::Item(T::default())))
        } else {
            let mut this = self.indented(indented.indent());
            let mut this = this.flatten();
            if let Some(tok) = this.next_token()? {
                let comp = match tok {
                    Token::OneOf(o) => Composition::OneOf(this.node_oneof(f, o)?),
                    Token::AllOf(o) => Composition::AllOf(this.node_allof(f, o)?),
                    Token::AnyOf(o) => Composition::AnyOf(this.node_anyof(f, o)?),
                    Token::If(i) => {
                        todo!()
                    }
                    Token::Not(n) => Composition::Not(this.node_not(f, n)?),
                    tok => {
                        let mut def = T::default();

                        let mut flat = this.flatten();
                        f(&mut flat, &mut def, tok)?;

                        while let Some(tok) = flat.next_token()? {
                            f(&mut flat, &mut def, tok)?;
                        }
                        Composition::Item(def)
                    }
                };

                while let Some(tok) = this.next_token()? {
                    println!("skiping token in not");
                    this.skip_token(tok)?;
                }

                Ok(Not::new(comp))
            } else {
                todo!()
            }
        }
    }

    fn append_comp<T: Default, K, F: Fn(&mut Nested<'a, 'b, '_>, &mut T, Token<'a>) -> Result<(), ()>>(&mut self, f: &F, comp: &mut Comp<'a, T, K>, tok: Token<'a>, def: &mut Option<T>) -> Result<(), ()> {
        match tok {
            Token::OneOf(o) => {
                let oneof = self.node_oneof(f, o)?;
                comp.variants.push(Composition::OneOf(oneof));
            }
            Token::Any(_) => comp.variants.push(Composition::Any),
            Token::None(_) => comp.variants.push(Composition::None),
            Token::All(_) => comp.variants.push(Composition::All),
            Token::AllOf(o) => {
                let allof = self.node_allof(f, o)?;
                comp.variants.push(Composition::AllOf(allof));
            }
            Token::AnyOf(o) => {
                let anyof = self.node_anyof(f, o)?;
                comp.variants.push(Composition::AnyOf(anyof));
            }
            Token::If(i) => {
                let cond = self.node_conditional(f, i)?;
                comp.variants.push(Composition::Conditional(Box::new(cond)));
            }
            Token::Not(n) => {
                let not = self.node_not(f, n)?;
                comp.variants.push(Composition::Not(not))
            }
            tok => {
                let mut this = self.indented(tok.indent());
                let mut this = this.flatten();

                if let Some(def) = def {
                    f(&mut this, def, tok)?;
                } else {
                    let mut s = T::default();
                    f(&mut this, &mut s, tok)?;
                    *def = Some(s);
                }
            }
        }
        Ok(())
    }

    fn append_item_constraint(&mut self, constraint: &mut Described<'a, ItemParameters<'a>>, token: Token<'a>) -> Result<(), ()> {
        let mut params = &mut constraint.item;
        let mut desc = &mut constraint.desc;

        match token {
            Token::Description(_) => check_and_add!(*desc, self.node_description()?),
            t => self.append_item_parameters(params, t)?,
        }
        Ok(())
    }

    fn append_item_parameters(&mut self, item_params: &mut ItemParameters<'a>, tok: Token<'a>) -> Result<(), ()> {
        let comp_fn = |this: &mut Nested<'a, 'b, '_>, ctx: &mut Described<'a, ItemParameters<'a>>, tok| {
            match tok {
                Token::Description(_) => check_and_add!(ctx.desc, this.node_description()?),
                t => this.append_item_parameters(&mut ctx.item, t)?,
            }
            Ok(())
        };

        match tok {
            Token::MinItems(m) => check_and_add!(item_params.min_items, self.node_min_items(m)?),
            Token::MaxItems(m) => check_and_add!(item_params.max_items, self.node_max_items(m)?),
            Token::Minimum(m) => check_and_add!(item_params.min, self.node_minimum(m)?),
            Token::ExclusiveMinimum(m) => check_and_add!(item_params.min, self.node_minimum_exclusive(m)?),
            Token::Maximum(m) => check_and_add!(item_params.max, self.node_maximum(m)?),
            Token::ExclusiveMaximum(m) => check_and_add!(item_params.max, self.node_maximum_exclusive(m)?),
            Token::MultipleOf(m) => check_and_add!(item_params.multiple_of, self.node_multiple_of(m)?),

            Token::Deprecated(d) => check_and_add!(item_params.deprecated, d.item),

            Token::Required(d) if d.item.is_some() => check_and_add!(item_params.required, d.item.unwrap()),

            Token::Type(ty) => check_and_add!(item_params.ty, Box::new(self.node_type(ty)?)),
            Token::Ref(r) => check_and_add!(item_params.subschema_ref, Box::new(self.handle_ref(r)?)),

            Token::AdditionalItems(a) => check_and_add!(item_params.additional_items, self.node_additional_items(a)?),
            Token::UniqueItems(u) => check_and_add!(item_params.unique_items, self.node_unique_items(u)?),

            Token::Contains(c) => check_and_add!(item_params.contains, self.node_contains(c)?),
            Token::Format(f) => check_and_add!(item_params.format, self.node_format(f)?),

            Token::Items(i) => check_and_add!(item_params.items, self.node_items(i)?),

            Token::Enum(e) => check_and_add!(item_params.value, DefinitiveOr::Other(EnumOrConst::Enum(self.node_enum(e)?))),
            Token::Const(c) => check_and_add!(item_params.value, DefinitiveOr::Other(EnumOrConst::Const(self.node_const(c)?))),
            Token::Any(_) => check_and_add!(item_params.value, DefinitiveOr::Definite::<EnumOrConst>(Definitive::Any)),
            Token::None(_) => check_and_add!(item_params.value, DefinitiveOr::Definite::<EnumOrConst>(Definitive::None)),
            Token::All(_) => check_and_add!(item_params.value, DefinitiveOr::Definite::<EnumOrConst>(Definitive::All)),

            Token::Default(d) => check_and_add!(item_params.default, Box::new(self.node_default(d)?)),

            Token::Pattern(p) => check_and_add!(item_params.pattern, self.node_pattern(p)?),

            Token::OneOf(o) => {
                let oneof = self.node_oneof(&comp_fn, o)?;
                item_params.conditional.push(Composition::OneOf(oneof));
            }
            Token::AllOf(o) => {
                let allof = self.node_allof(&comp_fn, o)?;
                item_params.conditional.push(Composition::AllOf(allof));
            }
            Token::AnyOf(o) => {
                let anyof = self.node_anyof(&comp_fn, o)?;
                item_params.conditional.push(Composition::AnyOf(anyof));
            }
            Token::If(o) => {
                let conditional = self.node_conditional(&comp_fn, o)?;
                item_params.conditional.push(Composition::Conditional(Box::new(conditional)));
            }
            Token::Not(o) => {
                let not = self.node_not(&comp_fn, o)?;
                item_params.conditional.push(Composition::Not(not));
            }

            Token::MappingStart => self.node_item_param_mapping(item_params)?,
            t => {
                println!("skipping token in item parameters");
                self.skip_token(t)?;
            }
        }

        Ok(())
    }

    fn handle_ref(&mut self, refr: Indented<Option<DefinitiveOr<MaybeQuoted<Reference<'a>>>>>) -> Result<SubSchema<'a>, ()> {
        if let Some(t) = refr.item {
            //TODO: handle item
            Ok(SubSchema::default())
        } else {
            let subsch = self.node_subschema(refr.indent())?;
            Ok(subsch.item)
        }
    }

    fn node_contains(&mut self, indent: Indent) -> Result<Contains<'a>, ()> {
        let lex = self.lexer();

        let contains = match lex.peek_token()? {
            Some(Token::Enum(e)) => {
                if let Some(Token::Enum(e)) = lex.pop_saved_token() {
                    let e = self.node_enum(e)?;
                    Contains::Enum(e)
                } else {
                    unreachable!()
                }
            }
            Some(Token::Const(c)) => {
                if let Some(Token::Const(c)) = lex.pop_saved_token() {
                    let c = self.node_const(c)?;
                    Contains::Const(c)
                } else {
                    unreachable!()
                }
            }
            _ => {
                let subsch = self.node_subschema(indent)?;
                Contains::Subschema(Box::new(subsch))
            }
        };
        Ok(contains)
    }

    fn node_format(&mut self, f: Indented<Option<DefinitiveOr<MaybeQuoted<Format<'a>>>>>) -> Result<ItemFormat<'a>, ()> {
        if let Some(t) = f.item {
            match t {
                DefinitiveOr::Other(f) => Ok(ItemFormat::Format(f)),
                _ => todo!()
            }
        } else {
            let schema = self.node_subschema(f.indent())?;
            Ok(ItemFormat::Schema(Box::new(schema)))
        }
    }



    fn node_items(&mut self, items_def: Indented<Option<Definitive>>) -> Result<Items<'a>, ()> {
        if let Some(bool) = items_def.item {
            Ok(Items::Bool(bool))
        } else {
            let mut items = None;
            let mut desc = None;
            self.node_items_with_ctx(&mut items, &mut desc, items_def.indent())?;

            match items.as_mut() {
                Some(Items::Items(i)) => core::mem::swap(&mut i.desc, &mut desc),
                None if desc.is_some() => {
                    let mut descr = Described::default();
                    core::mem::swap(&mut descr.desc, &mut desc);
                    items = Some(Items::Items(Box::new(descr)))
                }
                Some(_) => (),
                None => todo!(),
            }
            Ok(items.unwrap())
        }
    }

    fn node_items_with_ctx(&mut self, items: &mut Option<Items<'a>>, desc: &mut Option<Description<'a>>, indent: Indent) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut this = this.flatten();
        while let Some(tok) = this.next_token()? {
            this.append_items(items, desc, tok)?;
        }
        Ok(())
    }

    fn append_items(&mut self, items: &mut Option<Items<'a>>, desc: &mut Option<Description<'a>>, token: Token<'a>) -> Result<(), ()> {
        match token {
            Token::ItemSpecifier(i) =>{
                if desc.is_some() {
                    todo!()
                }
                match items {
                    Some(Items::ItemList(l)) => {
                        let mut item = Described::default();
                        self.node_itemized(i, &|this, item, tok| this.append_item_constraint(item, tok), &mut item)?;
                        l.push(item)
                    }
                    None => {
                        let mut item = Described::default();
                        self.node_itemized(i, &|this, item, tok| this.append_item_constraint(item, tok), &mut item)?;
                        let mut list = vec![item];
                        *items = Some(Items::ItemList(list));
                    }
                    _ => todo!(),
                }
            }
            Token::Description(_) => {
                let descr = self.node_description()?;
                check_and_add!(*desc, descr)
            }
            t => {
                match items {
                    Some(Items::Items(i)) => self.append_item_parameters(&mut i.item, t)?,
                    None => {
                        let mut params = Described::default();
                        self.append_item_parameters(&mut params.item, t)?;
                        *items = Some(Items::Items(Box::new(params)))
                    }
                    _ => todo!(),
                }
            }
        }
        Ok(())
    }

    fn node_itemized<U, F: Fn(&mut Nested<'a, 'b, '_>, &mut U, Token<'a>) -> Result<(), ()>>(&mut self, indent: Indent, f: &F, t: &mut U) -> Result<(), ()> {
        let mut this = self.indented(indent);
        let mut flat = this.flatten();
        while let Some(tok) = flat.next_token()? {
            f(&mut flat, t, tok)?;
        }
        Ok(())
    }

    fn node_required(&mut self, req: Indented<Option<Definitive>>) -> Result<Required<'a>, ()> {
        let mut items = Vec::new();
        let mut has_sequence = false;

        if let Some(bool) = req.item {
            Ok(Required::Bool(bool))
        } else {
            let mut this = self.indented(req.indent());
            let mut this = this.flatten();
            while let Some(tok) = this.next_token()? {
                match tok {
                    Token::ItemSpecifier(i) => {
                        this.node_itemized(i, &|this, items: &mut Vec<MaybeQuoted<Literal>>, tok: Token| Ok(items.push(tok.into_literal()?)), &mut items)?;
                    }
                    Token::SequenceStart => {
                        if !items.is_empty() {
                            todo!()
                        }
                        items = this.node_literal_sequence()?;
                        has_sequence = true;
                    }
                    t => {
                        println!("skipping token in required");
                        this.skip_token(t)?
                    }
                }
            }
            Ok(Required::Dependents(items))
        }
    }

    fn skip_token(&mut self, token: Token<'a>) -> Result<(), ()> {
        let lex = self.lexer();
        lex.skipped_any_token = true;

        println!("skipping token: {token:?}");
        let mut this = self.indented(token.indent());
        this.lex.skip_token();
        Ok(())
    }
}

#[derive(Debug)]
pub enum DefaultValue<'a> {
    Type(PType<'a>),
    Definite(Definitive),
    Literal(MaybeQuoted<Literal<'a>>),
    Array(Vec<MaybeQuoted<Literal<'a>>>),
}

pub struct DependentRequired<'a> {
    deps: Vec<(MaybeQuoted<Node<'a>>, Vec<MaybeQuoted<Literal<'a>>>)>,
}

impl <'a> DependentRequired<'a> {
    fn new(deps: Vec<(MaybeQuoted<Node<'a>>, Vec<MaybeQuoted<Literal<'a>>>)>) -> Self {
        Self {
            deps
        }
    }
}

#[derive(Debug)]
pub enum Required<'a> {
    Bool(Definitive),
    Dependents(Vec<MaybeQuoted<Literal<'a>>>),
}

#[derive(Debug)]
pub struct Maintainers<'a> {
    maintainers: Vec<Maintainer<'a>>,
}

#[derive(Debug)]
pub struct Maintainer<'a> {
    name: Option<MaybeQuoted<Name<'a>>>,
    contacts: Vec<Email<'a>>,
}

impl <'a> Maintainer<'a> {
    fn new( name: Option<MaybeQuoted<Name<'a>>>, contacts: Vec<Email<'a>>) -> Self {
        Self {
            name,
            contacts,
        }
    }
}

#[derive(Debug)]
pub enum Properties<'a> {
    Bool(Definitive),
    Schema(SubschemaProperties<'a>),
}

#[derive(Default, Debug)]
pub struct SubschemaProperties<'a> {
    name: Option<Described<'a, NodeName<'a>>>,
    props: Vec<Described<'a, PNode<'a>>>,
    format: Option<ItemFormat<'a>>,
    compatible: Option<CompatibleItems<'a>>,
    pattern_properties: Option<PatternProperties<'a>>,
}

#[derive(Debug)]
struct PatternProperty<'a> {
    pattern: MaybeQuoted<Pattern<'a>>,
}

#[derive(Debug)]
struct PatternProperties<'a> {
    reference: Option<Box<SubSchema<'a>>>,
    patterns: Vec<PatternProperty<'a>>,
}

#[derive(Debug)]
struct Property<'a> {
    name: MaybeQuoted<&'a str>,
    default: Option<Literal<'a>>,
    value: Option<Literal<'a>>,
}

#[derive(Debug, Default)]

pub struct NodeName<'a> {
    params: ItemParameters<'a>,
}

use core::num::NonZeroUsize;

#[derive(Debug)]
pub struct Description<'a> {
    lines: Vec<(&'a str, Option<NonZeroUsize>)>,
}

#[derive(Debug, Default)]
pub struct Described<'a, T> {
    item: T,
    desc: Option<Description<'a>>,
}

impl <'a, T> Described<'a, T> {
    pub(crate) fn new(item: T, desc: Option<Description<'a>>) -> Self {
        Self {
            item,
            desc,
        }
    }

    pub(crate) fn map<U>(self, f: impl FnOnce(T) -> U) -> Described<'a, U>{
        let Self {
            item,
            desc,
        } = self;
        let mapped = f(item);
        Described::new(mapped, desc)
    }
}

pub struct Ty<'a> {
    ty: MaybeQuoted<Type<'a>>,
}

#[derive(Debug)]
enum SchemaKind {
    Core,
    Base,
}


#[derive(Debug)]
pub struct Limit<'a, Kind> {
    num: Number<'a>,
    inclusive: bool,
    _k: core::marker::PhantomData<Kind>,
}

#[derive(Debug)]
pub struct Min;
#[derive(Debug)]
pub struct Max;

pub type Minimum<'a> = Limit<'a, Min>;
pub type Maximum<'a> = Limit<'a, Max>;

impl <'a, K> Limit<'a, K> {
    fn new(num: Number<'a>, inclusive: bool) -> Self {
        Self {
            num,
            inclusive,
            _k: core::marker::PhantomData,
        }
    }
}

impl <'a> Limit<'a, Min> {
    fn new_min(num: Number<'a>, inclusive: bool) -> Self {
        Self {
            num,
            inclusive,
            _k: core::marker::PhantomData,
        }
    }
}

impl <'a> Limit<'a, Max> {
    fn new_max(num: Number<'a>, inclusive: bool) -> Self {
        Self {
            num,
            inclusive,
            _k: core::marker::PhantomData,
        }
    }
}

#[derive(Debug)]
pub struct Compatible<'a> {
    opts: ItemParameters<'a>,
}

#[derive(Debug)]
pub enum CompatibleKind<'a> {
    Enum(Vec<Literal<'a>>),
    Const(Literal<'a>),
    Pattern(Pattern<'a>),
    OneOf(Vec<CompatibleKind<'a>>),
    AllOf(Vec<CompatibleKind<'a>>),
    AnyOf(Vec<CompatibleKind<'a>>),
}

#[derive(Debug)]
struct One;
pub type OneOf<'a, T> = Comp<'a, T, One>;
#[derive(Debug)]
struct Any;
pub type AnyOf<'a, T> = Comp<'a, T, Any>;
#[derive(Debug)]
struct All;
pub type AllOf<'a, T> = Comp<'a, T, All>;

#[derive(Debug)]
struct Conditional<'a, T> {
    condition: Described<'a, SubSchema<'a>>,
    if_true: T,
    if_false: Option<T>,
}

impl <'a, T> Conditional<'a, T> {
    fn new(condition: Described<'a, SubSchema<'a>>, if_true: T, if_false: Option<T>) -> Self {
        Self {
            condition,
            if_true,
            if_false,
        }
    }

    fn map<U, F: Fn(T) -> U>(self, f: &F) -> Conditional<'a, U> {
        let Self {
            condition,
            if_true,
            if_false,
        } = self;

        let if_true = f(if_true);
        let if_false = if_false.map(|t| f(t));
        Conditional {
            condition,
            if_true,
            if_false,
        }
    }
}

#[derive(Debug)]
enum Composition<'a, T> {
    OneOf(OneOf<'a, T>),
    AllOf(AllOf<'a, T>),
    AnyOf(AnyOf<'a, T>),
    Conditional(Box<Conditional<'a, T>>),
    Not(Not<'a, T>),
    Any,
    None,
    All,
    Item(T),
}

impl <'a, T> Composition<'a, T> {
    fn map<U, F: Fn(T) -> U>(self, f: &F) -> Composition<'a, U> {
        match self {
            Self::OneOf(o) => Composition::OneOf(o.map(f)),
            Self::AnyOf(o) => Composition::AnyOf(o.map(f)),
            Self::AllOf(o) => Composition::AllOf(o.map(f)),
            Self::Conditional(c) => Composition::Conditional(Box::new(c.map(f))),
            Self::Not(n) => Composition::Not(n.map(f)),
            Self::Item(i) => Composition::Item(f(i)),
            Self::Any => Composition::Any,
            Self::None => Composition::None,
            Self::All => Composition::All,
        }
    }
}

#[derive(Debug)]
struct Comp<'a, T, Kind> {
    variants: Vec<Composition<'a, T>>,
    _k: core::marker::PhantomData<&'a Kind>,
}

impl <'a, T, K> Comp<'a ,T, K> {
    fn map<U, F: Fn(T) -> U>(self, f: &F) -> Comp<'a, U, K> {
        let variants = self.variants.into_iter().map(|c| c.map(f)).collect();
        Comp {
            variants,
            _k: core::marker::PhantomData,
        }
    }
}

#[derive(Debug)]
struct Not<'a, T> {
    not: Box<Composition<'a, T>>,
}

impl <'a, T> Not<'a, T> {
    fn new(not: Composition<'a, T>) -> Self {
        Self {
            not: Box::new(not),
        }
    }

    fn map<U, F: Fn(T) -> U>(self, f: &F) -> Not<'a, U> {
        let not = Box::new(self.not.map(f));
        Not { not }
    }
}

impl <'a, T, Kind> Default for Comp<'a, T, Kind> {
    fn default() -> Self {
        Self {
            variants: Vec::new(),
            _k: core::marker::PhantomData,
        }
    }
}

#[derive(Debug)]
pub enum ItemLimit<'a, Kind> {
    Range {
        min: Option<Minimum<'a>>,
        max: Option<Maximum<'a>>,
        _k: core::marker::PhantomData<Kind>,
    },
    Value(Number<'a>),
}

#[derive(Debug)]
pub enum C<'a, T> {
    A(&'a T)
}

trait RangeKind<'a> {
    type Min;
    type Max;
}

//TODO: implement default for the two.
pub struct Range<'a, K: RangeKind<'a>> {
    min: Option<K::Min>,
    max: Option<K::Max>,
}

type ValueRange<'a> = Range<'a, Value>;
type ItemRange<'a> = Range<'a, Item>;

struct Value;
impl <'a> RangeKind<'a> for Value{
    type Min = Minimum<'a>;
    type Max = Maximum<'a>;
}

struct Item;
impl <'a> RangeKind<'a> for Item {
    type Min = MinItems<'a>;
    type Max = MaxItems<'a>;
}

pub type MinItems<'a> = ItemLimit<'a, Min>;
pub type MaxItems<'a> = ItemLimit<'a, Max>;

#[derive(Debug)]
pub enum PType<'a> {
    Single(MaybeQuoted<Type<'a>>),
    Multi(Vec<MaybeQuoted<Type<'a>>>),
    Items(Described<'a, ItemParameters<'a>>),
}

#[derive(Debug)]
enum CompatibleItems<'a> {
    Any,
    Items(Described<'a, ItemParameters<'a>>),
}

#[derive(Debug)]
enum ItemFormat<'a> {
    Format(MaybeQuoted<Format<'a>>),
    Schema(Box<Described<'a, SubSchema<'a>>>),
}

#[derive(Debug, Default)]
enum CompatibleItem<'a> {
    Enum(Enum<'a>),
    Const(Const<'a>),
    Items(Items<'a>),
    Schema(SubSchema<'a>),
    Contains(Contains<'a>),
    Pattern(Pat<'a>),
    Composition(Box<Composition<'a, Described<'a, CompatibleItem<'a>>>>),
    #[default]
    Empty,
}

impl <'a> CompatibleItem<'a> {
    fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
}

#[derive(Debug)]
enum BindingTitle<'a> {
    Single(TitleLine<'a>),
    Multiline(Vec<TitleLine<'a>>),
}
