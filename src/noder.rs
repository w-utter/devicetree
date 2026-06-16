use crate::lexer::Lexer;
use crate::token::*;

use crate::path;
use path::{Path, NodeRootKind};


use crate::{PErr, PErrKind};
use std::collections::{HashMap, HashSet};

use core::cell::UnsafeCell;

pub struct Noder<'a, 'b> {
    pctx: PCtx<'a, 'b>,
    bump: &'b bumpalo::Bump,
    lex: Lexer<'a>,
}

macro_rules! get_uc_mut {
    ($e:expr) => {
        unsafe { &mut*$e.get() }
    }
}

macro_rules! get_uc {
    ($e:expr) => {
        unsafe { &*$e.get() }
    }
}

#[derive(PartialEq, Eq, Debug)]
pub enum OmitIfNoRefCtx<'a> {
    Label(Label<'a>),
    Reference(NodeRef<'a>),
}

impl <'a> core::hash::Hash for OmitIfNoRefCtx<'a> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        match self {
            Self::Label(l) => l.name.hash(state),
            Self::Reference(r) => r.refr.hash(state),
        }
    }
}

#[derive(Debug)]
pub enum DeleteNodeCtx<'a, 'b> {
    Reference(Reference<'a>),
    Path(Option<&'b Path<'a, 'b>>, NodePath<'a>),
    Name(&'b UnsafeCell<Vec<PNode<'a, 'b>>>, Name<'a>)
}

#[derive(Default, Debug)]
pub struct PCtx<'a, 'b> {
    /// maps each label to its respective reference (node, property, etc.)
    label_to_reference: HashMap<Label<'a>, LabelReference<'a, 'b>>,
    /// get rid of these nodes if theres no references to them when parsing
    pub(crate) omit_if_no_refs: HashMap<OmitIfNoRefCtx<'a>, u32>,
    /// list of nodes to delete
    pub(crate) delete_nodes: Vec<DeleteNodeCtx<'a, 'b>>,
    /// list of properties to delete
    pub(crate) delete_properties: Vec<(&'b UnsafeCell<Vec<PProp<'a, 'b>>>, Name<'a>)>,


    /// maps the aliases in /aliases to nodes
    //alias_to_node: HashMap<&'a str, PNode<'a, 'b>>,

    /// all memreserves 
    memreserves: Vec<PMemreserve>,

    ///  the ones that arent the actual root node but are at the root.
    /// e.g &label { ... } and &{path/to/node} { ... }
    refr_roots: Vec<PNode<'a, 'b>>,

    //delete_properties: Vec<

    root: Option<PNode<'a, 'b>>,
}

impl <'a, 'b> Noder<'a, 'b> where 'b: 'a {
    pub fn from_lex(lex: Lexer<'a>, bump: &'b bumpalo::Bump) -> Self {
        Self {
            lex,
            pctx: Default::default(),
            bump,
        }
    }

    pub fn parse_lex<'c>(&'c mut self) -> Result<ParsedLex<'a, 'b, 'c>, PErr<'a>> {
        let mut labels: Vec<Label> = Vec::new();

        while let Some(tok) = self.lex.next_token()? {
            match tok {
                Token::Label(l) => {
                    /*
                    if labels.is_empty() {
                        if let Some(t) = self.lex.peek_token()? {
                            match t {
                                Token::Label(_) => {
                                    labels.push(l);
                                    continue;
                                }
                                //skip having to push them to a vec, add it immediately
                                _ => todo!(),
                            }
                        }
                    } else {
                        labels.push(l)
                    }
                    */
                    labels.push(l);
                }
                Token::OmitIfNoRef => {
                    let orc = match self.lex.peek_token()? {
                        Some(Token::Label(l)) => OmitIfNoRefCtx::Label(Label::new(l.name)),
                        Some(Token::NodeRef(r)) => OmitIfNoRefCtx::Reference(NodeRef::new(r.refr)),
                        _ => todo!(),
                    };

                    self.add_omit_if_no_ref(orc);
                }
                Token::DeleteNode(n) => {
                    let ctx = match n {
                        DeleteNode::Reference(r) => DeleteNodeCtx::Reference(r),
                        DeleteNode::NodePath(p) => DeleteNodeCtx::Path(None, p),
                        _ => todo!(),
                    };
                    self.add_delete_node(ctx);
                }
                Token::MemReserve(m) => {
                    match m {
                        MemReserve::AddrLen{addr, len} => {
                            let addr = addr.parse::<u64>()?;
                            let len = len.parse::<u64>()?;

                            self.pctx.memreserves.push(PMemreserve::new(addr, len))
                        }
                        _ => todo!()
                    }
                }
                Token::RootNode => {
                    if self.pctx.root.is_some() {
                        todo!()
                    }
                    let node = self.parse_lex_first(self.bump.alloc(Path::Root(NodeRootKind::Empty(UnsafeCell::new("".into())))))?;
                    self.pctx.root = Some(node.into());
                }
                Token::NodeRef(nref) => {
                    let node = self.parse_lex_first(self.bump.alloc(Path::Root(NodeRootKind::Refrence(UnsafeCell::new(nref.refr.into())))))?;
                    self.pctx.refr_roots.push(node.into());
                }
                Token::NodePath(npath) => {
                    let node = self.parse_lex_first(self.bump.alloc(Path::Root(NodeRootKind::Path(UnsafeCell::new(npath.path.into())))))?;
                    self.pctx.refr_roots.push(node.into());
                }
                t => panic!("{t:?}"),
            }
        }

        Ok(ParsedLex {
            pctx: &mut self.pctx
        })
    }

    fn parse_lex_first(&mut self, path: &'b Path<'a, 'b>) -> Result<PNode<'a, 'b>, PErr<'a>> {
        let properties = self.bump.alloc(UnsafeCell::new(Vec::new()));
        let subnodes = self.bump.alloc(UnsafeCell::new(Vec::new()));
        let mut labels = Vec::new();

        let mut pidx = 0;
        let mut sidx = 0;
        

        while let Some(tok) = self.lex.next_token()? {
            match tok {
                Token::OmitIfNoRef => {
                    let orc = match self.lex.peek_token()? {
                        Some(Token::Label(l)) => OmitIfNoRefCtx::Label(Label::new(l.name)),
                        Some(Token::NodeRef(r)) => OmitIfNoRefCtx::Reference(NodeRef::new(r.refr)),
                        _ => todo!(),
                    };

                    self.add_omit_if_no_ref(orc);
                }
                Token::DeleteNode(n) => {
                    let ctx = match n {
                        DeleteNode::Reference(r) => DeleteNodeCtx::Reference(r),
                        DeleteNode::NodePath(p) => DeleteNodeCtx::Path(Some(path), p),
                        DeleteNode::NodeName(n) => DeleteNodeCtx::Name(subnodes, n),
                    };
                    self.add_delete_node(ctx);
                }
                Token::DeleteProperty(p) => {
                    self.add_delete_property(properties, p)
                }
                Token::Subnode(a) => {
                    let subnode = self.parse_lex_with_ctx(&path, a.name, a.memaddr)?;

                    get_uc_mut!(subnodes).push(subnode);

                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::Node(PNodeReference::new(subnodes, sidx))))?;
                    sidx += 1;
                }
                Token::Property(p) => {
                    let mut prop = PProp::new(p.prop, None);

                    if p.values {
                        self.lex.expect_token(Token::Equals)?;
                        prop.values = Some(self.parse_property_values()?);
                    }

                    get_uc_mut!(properties).push(prop);
                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::Property(PPropReference::new(properties, pidx))))?;
                    pidx += 1;
                }
                Token::Label(l) => {
                    /*
                    if labels.is_empty() {
                        if let Some(t) = self.lex.peek_token()? {
                            match t {
                                Token::Label(_) => {
                                    labels.push(l);
                                    continue;
                                }
                                //skip having to push them to a vec, add it immediately
                                _ => todo!(),
                            }
                        }
                    } else {
                    }
                    */
                    labels.push(l)
                }
                Token::CurlyBraceR => {
                    self.lex.expect_token(Token::Semicolon)?;
                    return Ok(PNode::new(path, subnodes, properties, "", None))
                }
                _ => (),
            }
        }
        todo!()
    }

    fn parse_lex_with_ctx(&mut self, path: &'b Path<'a, 'b>, name: &'a str, memaddr: Option<&'a str>) -> Result<PNode<'a, 'b>, PErr<'a>> {
        let path = self.bump.alloc(Path::Subnode(path, UnsafeCell::new(name.into())));

        let properties = self.bump.alloc(UnsafeCell::new(Vec::new()));
        let subnodes = self.bump.alloc(UnsafeCell::new(Vec::new()));
        let mut labels = Vec::new();

        let mut pidx = 0;
        let mut sidx = 0;

        while let Some(tok) = self.lex.next_token()? {
            match tok {
                Token::OmitIfNoRef => {
                    let orc = match self.lex.peek_token()? {
                        Some(Token::Label(l)) => OmitIfNoRefCtx::Label(Label::new(l.name)),
                        Some(Token::NodeRef(r)) => OmitIfNoRefCtx::Reference(NodeRef::new(r.refr)),
                        t => todo!("{t:?}"),
                    };

                    self.add_omit_if_no_ref(orc);
                }
                Token::DeleteNode(n) => {
                    let ctx = match n {
                        DeleteNode::Reference(r) => DeleteNodeCtx::Reference(r),
                        DeleteNode::NodePath(p) => DeleteNodeCtx::Path(Some(path), p),
                        DeleteNode::NodeName(n) => DeleteNodeCtx::Name(subnodes, n),
                    };
                    self.add_delete_node(ctx);
                }
                Token::DeleteProperty(p) => {
                    self.add_delete_property(properties, p)
                }
                Token::Subnode(a) => {
                    let subnode = self.parse_lex_with_ctx(path, a.name, a.memaddr)?;

                    get_uc_mut!(subnodes).push(subnode);

                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::Node(PNodeReference::new(subnodes, sidx))))?;
                    sidx += 1;
                }
                Token::Property(p) => {
                    let mut prop = PProp::new(p.prop, None);

                    if p.values {
                        self.lex.expect_token(Token::Equals)?;
                        prop.values = Some(self.parse_property_values()?);
                    }

                    get_uc_mut!(properties).push(prop);
                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::Property(PPropReference::new(properties, pidx))))?;
                    pidx += 1;
                }
                Token::Label(l) => {
                    labels.push(l)
                }
                Token::CurlyBraceR => {
                    self.lex.expect_token(Token::Semicolon)?;
                    return Ok(PNode::new(path, subnodes, properties, name, memaddr))
                }
                _ => (),
            }
        }
        todo!()
    }

    fn parse_bytes(&mut self, values: &'b UnsafeCell<PropertyValues<'a, 'b>>, pidx: usize) -> Result<Vec<u8>, PErr<'a>> {
        let mut labels = Vec::new();
        let mut bytes = Vec::new();
        let mut idx = 0;

        while let Some(token) = self.lex.next_token()? {
            match token {
                Token::Label(l) => {
                    labels.push(l);
                }
                Token::PropertyValue(PropertyValue::Byte(b)) => {
                    let byte = u8::from_str_radix(b, 16)?;
                    bytes.push(byte);

                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::Byte(PByte::new(values, pidx, idx)))))?;
                    idx += 1;
                }
                Token::BracketR => {
                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::Empty)))?;
                    return Ok(bytes)
                }
                _ => todo!()
            }
        }
        todo!()
    }

    pub fn move_node(&mut self, node: &mut PNode<'a, 'b>) -> Result<(), PErr<'a>> {
        todo!()
    }

    pub fn labels(&self) -> impl Iterator<Item = &Label<'a>> {
        self.pctx.label_to_reference.keys()
    }

    pub fn label_count(&self) -> usize {
        self.pctx.label_to_reference.len()
    }

    pub fn refr_label(&self, label: &Label<'a>) -> Option<&LabelReference<'a, 'b>> {
        self.pctx.label_to_reference.get(label)
    }

    pub fn refr_label_mut(&mut self, label: Label<'a>) -> Option<&mut LabelReference<'a, 'b>> {
        self.pctx.label_to_reference.get_mut(&label)
    }

    pub(crate) fn add_omit_if_no_ref(&mut self, label: OmitIfNoRefCtx<'a>) {
        self.pctx.omit_if_no_refs.insert(label, 0);
    }

    pub(crate) fn add_delete_node(&mut self, delete_node: DeleteNodeCtx<'a, 'b>) {
        self.pctx.delete_nodes.push(delete_node);
    }

    pub(crate) fn add_delete_property(&mut self, properties: &'b UnsafeCell<Vec<PProp<'a, 'b>>>, prop_name: Name<'a>) {
        self.pctx.delete_properties.push((properties, prop_name));
    }

    fn parse_property_values(&mut self) -> Result<&'b UnsafeCell<PropertyValues<'a, 'b>>, PErr<'a>> {
        let mut labels = Vec::new();
        let properties = self.bump.alloc(UnsafeCell::new(PropertyValues::Empty));

        let mut pvidx = 0;
        let mut has_comma = true;

        while let Some(tok) = self.lex.next_token()? {
            match tok {
                Token::BracketL => {
                    if !has_comma {
                        todo!()
                    }
                    has_comma = false;
                    let bytes = self.parse_bytes(properties, pvidx)?;

                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::Bytes(LabelRef::new(properties, pvidx)))))?;
                    PropertyValues::add_value(properties, PPropValue::Bytes(bytes));

                    pvidx += 1;
                }
                Token::AngleBracketL => {
                    if !has_comma {
                        todo!()
                    }
                    has_comma = false;
                    //TODO: check for /bits/
                    let cell_array = self.parse_cell_array(properties, pvidx)?;

                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(match &cell_array {
                        PPropValue::U32(_) => PPropValueReference::U32(LabelRef::new(properties, pvidx)),
                        PPropValue::U64(_) => PPropValueReference::U64(LabelRef::new(properties, pvidx)),
                        PPropValue::IntArray(_) => PPropValueReference::IntArray(LabelRef::new(properties, pvidx)),
                        PPropValue::PHandle(_) => PPropValueReference::PHandle(PHandleRef::new(properties, pvidx, 0)),
                        PPropValue::PHandleArray(_) => PPropValueReference::PHandleArray(LabelRef::new(properties, pvidx)),
                        PPropValue::NodePath(_) => PPropValueReference::NodePath(LabelRef::new(properties, pvidx)),
                        PPropValue::PHandles(_) => PPropValueReference::PHandles(LabelRef::new(properties, pvidx)),
                        _ => unreachable!(),
                    })))?;
                    PropertyValues::add_value(properties, cell_array);

                    pvidx += 1;
                }
                Token::PropertyValue(pv) => {
                    if !has_comma {
                        todo!()
                    }
                    has_comma = false;
                    use crate::token::PropertyValue;
                    let ppv = match pv {
                        PropertyValue::String(s) => {
                            self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::String(LabelRef::new(properties, pvidx)))))?;
                            PPropValue::String(s.into())
                        }
                        PropertyValue::Reference(r) => {
                            self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::Reference(LabelRef::new(properties, pvidx)))))?;
                            PPropValue::Reference(r.into())
                        }
                        _ => todo!(),
                    }; 
                    PropertyValues::add_value(properties, ppv);
                    pvidx += 1;
                }
                Token::Label(label) => {
                    labels.push(label)
                }
                Token::Comma => {
                    if has_comma {
                        todo!()
                    }
                    has_comma = true;
                }
                Token::Semicolon => {
                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::Empty)))?;
                    if matches!(get_uc!(properties), PropertyValues::Empty) {
                        todo!()
                    } else {
                        return Ok(properties)
                    }
                }
                t => todo!("{t:?}"),
            }
        }
        todo!()
    }

    pub fn parse_cell_array(&mut self, values: &'b UnsafeCell<PropertyValues<'a, 'b>>, pidx: usize) -> Result<PPropValue<'a, 'b>, PErr<'a>> {
        let mut phandle = None;
        let mut cells = Vec::new();
        let mut labels = Vec::new();

        let mut phandles = Vec::new();
        let mut nidx = 0;

        while let Some(tok) = self.lex.next_token()? {
            match tok {
                Token::PropertyValue(PropertyValue::PHandle(p)) => {
                    if !cells.is_empty() {
                        todo!()
                    }

                    if !phandles.is_empty() {
                        phandles.push(p.into())
                    } else if let Some(first) = core::mem::take(&mut phandle) {
                        phandles = vec![first, p.into()];
                    } else {
                        phandle = Some(p.into());
                    }
                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::PHandle(PHandleRef::new(values, pidx, nidx)))))?;
                    nidx += 1;
                }
                Token::ParenthesisL => {
                    if !phandles.is_empty() {
                        todo!()
                    }
                    let out = match self.parse_expr()? {
                        Expr::Num(n) => ExprOrU32::U32(n),
                        e => ExprOrU32::Expr(e),
                    };

                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::InlineNum(InlineNumber::new(values, pidx, nidx)))))?;

                    cells.push(out);
                    nidx += 1;
                }
                Token::PropertyValue(PropertyValue::Int(i)) => {
                    if !phandles.is_empty() {
                        todo!()
                    }
                    let parsed = parse_u32(i)?;
                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::InlineNum(InlineNumber::new(values, pidx, nidx)))))?;
                    cells.push(ExprOrU32::U32(parsed));
                    nidx += 1;
                }
                Token::PropertyValue(PropertyValue::Char(c)) => {
                    if !phandles.is_empty() {
                        todo!()
                    }
                    //TODO: better parsing of char literals
                    //see rust compiler docs
                    let p = u32::from_str_radix(c, 16)?;
                    if let Some(char) = char::from_u32(p) {
                        cells.push(ExprOrU32::Char(char));
                    } else {
                        todo!("couldnt parse char")
                    }
                    self.insert_labels(&mut labels, |label, map| map.insert(label, LabelReference::PropertyValue(PPropValueReference::InlineNum(InlineNumber::new(values, pidx, nidx)))))?;
                    nidx += 1;
                }
                Token::Label(l) => {
                    labels.push(l);
                }
                Token::AngleBracketR => {
                    if let Some(phandle) = core::mem::take(&mut phandle) {
                        if !cells.is_empty() {
                            return Ok(PPropValue::PHandleArray((phandle, cells)));
                        } else {
                            return Ok(PPropValue::PHandle(phandle));
                        }
                    } else if !cells.is_empty() {
                        if cells.len() == 1 {
                            let u32 = cells.pop().unwrap();
                            return Ok(PPropValue::U32(u32))
                        } else if cells.len() == 2 {
                            let last = cells.pop().unwrap();
                            let first = cells.pop().unwrap();
                            return Ok(PPropValue::U64(ExprsOrU64::new(first, last)));
                        } else {
                            return Ok(PPropValue::IntArray(cells))
                        }
                    } else if !phandles.is_empty() {
                        return Ok(PPropValue::PHandles(phandles));
                    } else {
                        todo!()
                    }
                }
                _ => todo!(),
            }
        }
        todo!()
    }

    fn parse_expr(&mut self) -> Result<Expr<'b>, PErr<'a>> {
        let mut stored_op = None;

        let mut stored_unop_expr = None;
        let mut unop_ptr: Option<&UnsafeCell<Expr>> = None;

        let mut stored_expr = None;
        let mut rhs_ptr = None;
        while let Some(tok) = self.lex.next_token()? {
            match tok {
                Token::Operand(Operand::Condition) => {
                    if stored_op.is_some() {
                        //smth like 1 + ? 
                        todo!()
                    }

                    if let Some(cond_expr) = core::mem::take(&mut stored_expr) {
                        let (branch_true, branch_false) = self.parse_ternary_expr()?;
                        stored_expr = Some(Expr::Ternary(TernaryExpr::new(self.bump.alloc(UnsafeCell::new(cond_expr)), self.bump.alloc(UnsafeCell::new(branch_true)), self.bump.alloc(UnsafeCell::new(branch_false)))));
                    } else {
                        //no number before
                        //ex: '? 2 : 3'
                        todo!()
                    }
                }
                Token::Operand(op) => {
                    match (stored_op.as_ref(), stored_expr.as_ref()) {
                        (None, None) => {
                            if let Some(unop) = op.as_unop() {
                                if let Some(ptr) = unop_ptr {
                                    let refr = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));
                                    *get_uc_mut!(ptr) = Expr::Unary(UnaryExpr::new(unop, refr));
                                    unop_ptr = Some(refr);
                                } else {
                                    let num = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));

                                    unop_ptr = Some(&*num);
                                    stored_unop_expr = Some(Expr::Unary(UnaryExpr::new(unop, num)));
                                }
                            } else {
                                //this would be like +2 * 3
                                todo!()
                            }
                        }
                        (None, Some(_)) => {
                            if let Some(binop) = op.as_binop() {
                                stored_op = Some(binop);
                            } else {
                                //this would be like 2 + 3 !
                                todo!()
                            }
                        }
                        (Some(_), Some(_)) => {
                            if let Some(unop) = op.as_unop() {
                                if let Some(ptr) = unop_ptr {
                                    let refr = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));
                                    *get_uc_mut!(ptr) = Expr::Unary(UnaryExpr::new(unop, refr));
                                    unop_ptr = Some(refr);
                                } else {
                                    let num = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));

                                    unop_ptr = Some(&*num);
                                    stored_unop_expr = Some(Expr::Unary(UnaryExpr::new(unop, num)));
                                }
                            } else {
                                //this would be like 2 */ 3
                                todo!()
                            }
                        }
                        _ => todo!(),
                    }
                }
                Token::ParenthesisL => {
                    let expr = self.parse_expr()?;

                    take_expr(expr, &mut unop_ptr, &mut stored_unop_expr, &mut stored_expr, &mut rhs_ptr, &mut stored_op, self.bump)
                    /*
                    if let Some(ptr) = unop_ptr {
                        *get_uc_mut!(ptr) = expr;
                        expr = core::mem::take(&mut stored_unop_expr).unwrap();
                        unop_ptr = None;
                    }

                    match (stored_expr.as_mut(), rhs_ptr.as_mut(), core::mem::take(&mut stored_op)) {
                        (None, None, None) => {
                            stored_expr = Some(expr);
                        }
                        (Some(Expr::Binary(lhs)), None, Some(op_rhs)) if op_rhs.precedence() >= lhs.precedence() => {
                            let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                            let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(BinaryExpr::new(lhs.rhs, op_rhs, new_rhs))));
                            lhs.rhs = new_expr;
                            rhs_ptr = Some(&*new_expr);
                        }
                        /*
                        (Some(Expr::Binary(_, op_lhs, old_rhs)), None, Some(op_rhs)) if op_rhs.precedence() >= op_lhs.precedence() => {
                            let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                            let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(old_rhs, op_rhs, new_rhs)));
                            *old_rhs = new_expr;

                            rhs_ptr = Some(&*new_expr);
                        }
                        */
                        (Some(Expr::Binary(lhs)), Some(ptr), Some(op_rhs)) => {
                            match get_uc_mut!(ptr) {
                                Expr::Binary(p) => {
                                    if op_rhs.precedence() >= p.precedence() {
                                        let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(BinaryExpr::new(p.rhs, op_rhs, new_rhs))));
                                        p.rhs = new_expr;

                                        rhs_ptr = Some(&*new_expr);
                                    } else if op_rhs.precedence() > lhs.precedence() {
                                        todo!("below definately does not work")

                                        /*
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr, op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        //just need to move the lhs down a bit
                                        *ptr = new_expr;
                                        */
                                    } else {
                                        stored_expr = stored_expr.map(|e| Expr::Binary(BinaryExpr::new(self.bump.alloc(UnsafeCell::new(e)), op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        rhs_ptr = None;
                                    }
                                }
                                //NOTE: this should be unreachable
                                _ => todo!()
                            }
                        }
                        /*
                        (Some(Expr::Binary(_, op_lhs, _)), Some(ptr), Some(op_rhs)) => {
                            match get_uc_mut!(ptr) {
                                Expr::Binary(_, ptr_op, ptr_rhs) => {
                                    if op_rhs.precedence() >= ptr_op.precedence() {
                                        let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr_rhs, op_rhs, new_rhs)));
                                        *ptr_rhs = new_expr;

                                        rhs_ptr = Some(&*new_expr);
                                    } else if op_rhs.precedence() > op_lhs.precedence() {
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr, op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        //just need to move the lhs down a bit
                                        *ptr = new_expr;
                                    } else {
                                        stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op_rhs, self.bump.alloc(UnsafeCell::new(expr))));
                                        rhs_ptr = None;
                                    }
                                }
                                //NOTE: this should be unreachable
                                _ => todo!()
                            }
                        }
                        */
                        (Some(_), None, Some(op)) => {
                            stored_expr = stored_expr.map(|e| Expr::Binary(BinaryExpr::new(self.bump.alloc(UnsafeCell::new(e)), op, self.bump.alloc(UnsafeCell::new(expr)))));

                            //stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op, self.bump.alloc(UnsafeCell::new(expr))));
                        }
                        _ => todo!()
                    }
                    */  
                }
                Token::PropertyValue(PropertyValue::Int(i)) => {
                    let parsed = parse_u32(i)?;
                    let expr = Expr::Num(parsed);

                    take_expr(expr, &mut unop_ptr, &mut stored_unop_expr, &mut stored_expr, &mut rhs_ptr, &mut stored_op, self.bump);
                    /*
                    if let Some(ptr) = unop_ptr {
                        *get_uc_mut!(ptr) = expr;
                        expr = core::mem::take(&mut stored_unop_expr).unwrap();
                        unop_ptr = None;
                    }

                    match (stored_expr.as_mut(), rhs_ptr.as_mut(), core::mem::take(&mut stored_op)) {
                        (None, None, None) => {
                            stored_expr = Some(expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, old_rhs)), None, Some(op_rhs)) if op_rhs.precedence() >= op_lhs.precedence() => {
                            let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                            let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(old_rhs, op_rhs, new_rhs)));
                            *old_rhs = new_expr;

                            rhs_ptr = Some(&*new_expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, _)), Some(ptr), Some(op_rhs)) => {
                            match get_uc_mut!(ptr) {
                                Expr::Binary(_, ptr_op, ptr_rhs) => {
                                    if op_rhs.precedence() >= ptr_op.precedence() {
                                        let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr_rhs, op_rhs, new_rhs)));
                                        *ptr_rhs = new_expr;

                                        rhs_ptr = Some(&*new_expr);
                                    } else if op_rhs.precedence() > op_lhs.precedence() {
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr, op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        //just need to move the lhs down a bit
                                        *ptr = new_expr;
                                    } else {
                                        stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op_rhs, self.bump.alloc(UnsafeCell::new(expr))));
                                        rhs_ptr = None;
                                    }
                                }
                                //NOTE: this should be unreachable
                                _ => todo!()
                            }
                        }
                        (Some(_), None, Some(op)) => {
                            stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op, self.bump.alloc(UnsafeCell::new(expr))));
                        }
                        _ => todo!()
                    }
                    */

                }
                Token::ParenthesisR => {
                    if let Some(expr) = core::mem::take(&mut stored_expr) {
                        if unop_ptr.is_some() {
                            todo!()
                        }
                        return Ok(expr)
                    } else {
                        todo!()
                    }
                }
                _ => todo!(),
            }
        }
        todo!()
    }

    fn parse_ternary_expr(&mut self) -> Result<(Expr<'b>, Expr<'b>), PErr<'a>> {
        //this is pretty much the same thing as parse_expr
        //except with the ctx that we have a '?' already

        self.lex.pop_saved_token();

        let mut stored_op = None;

        let mut stored_unop_expr = None;
        let mut unop_ptr: Option<&UnsafeCell<Expr>> = None;

        let mut stored_expr = None;
        let mut rhs_ptr = None;
        while let Some(tok) = self.lex.peek_token()? {
            match tok {
                Token::Operand(Operand::Condition) => {
                    if stored_op.is_some() {
                        //smth like 1 + ? 
                        todo!()
                    }
                    if let Some(cond_expr) = core::mem::take(&mut stored_expr) {
                        let (branch_true, branch_false) = self.parse_ternary_expr()?;
                        stored_expr = Some(Expr::Ternary(TernaryExpr::new(self.bump.alloc(UnsafeCell::new(cond_expr)), self.bump.alloc(UnsafeCell::new(branch_true)), self.bump.alloc(UnsafeCell::new(branch_false)))));
                        continue;
                    } else {
                        todo!()
                    }
                }
                Token::Operand(Operand::Branch) => {
                    if let Some(branch_true) = core::mem::take(&mut stored_expr) {
                        let branch_false = self.parse_ternary_branch_expr()?;
                        return Ok((branch_true, branch_false))
                    } else {
                        todo!()
                    }
                }
                Token::Operand(op) => {
                    match (stored_op.as_ref(), stored_expr.as_ref()) {
                        (None, None) => {
                            if let Some(unop) = op.as_unop() {
                                if let Some(ptr) = unop_ptr {
                                    let refr = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));
                                    *get_uc_mut!(ptr) = Expr::Unary(UnaryExpr::new(unop, refr));
                                    unop_ptr = Some(refr);
                                } else {
                                    let num = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));

                                    unop_ptr = Some(&*num);
                                    stored_unop_expr = Some(Expr::Unary(UnaryExpr::new(unop, num)));
                                }
                            } else {
                                //this would be like +2 * 3
                                todo!()
                            }
                        }
                        (None, Some(_)) => {
                            if let Some(binop) = op.as_binop() {
                                stored_op = Some(binop);
                            } else {
                                //this would be like 2 + 3 !
                                todo!()
                            }
                        }
                        (Some(_), Some(_)) => {
                            if let Some(unop) = op.as_unop() {
                                if let Some(ptr) = unop_ptr {
                                    let refr = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));
                                    *get_uc_mut!(ptr) = Expr::Unary(UnaryExpr::new(unop, refr));
                                    unop_ptr = Some(refr);
                                } else {
                                    let num = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));

                                    unop_ptr = Some(&*num);
                                    stored_unop_expr = Some(Expr::Unary(UnaryExpr::new(unop, num)));
                                }
                            } else {
                                //this would be like 2 */ 3
                                todo!()
                            }
                        }
                        _ => todo!(),
                    }
                }
                Token::ParenthesisL => {
                    let mut expr = self.parse_expr()?;

                    take_expr(expr, &mut unop_ptr, &mut stored_unop_expr, &mut stored_expr, &mut rhs_ptr, &mut stored_op, self.bump);

                    /*
                    if let Some(ptr) = unop_ptr {
                        *get_uc_mut!(ptr) = expr;
                        expr = core::mem::take(&mut stored_unop_expr).unwrap();
                        unop_ptr = None;
                    }

                    match (stored_expr.as_mut(), rhs_ptr.as_mut(), core::mem::take(&mut stored_op)) {
                        (None, None, None) => {
                            stored_expr = Some(expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, old_rhs)), None, Some(op_rhs)) if op_rhs.precedence() >= op_lhs.precedence() => {
                            let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                            let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(old_rhs, op_rhs, new_rhs)));
                            *old_rhs = new_expr;

                            rhs_ptr = Some(&*new_expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, _)), Some(ptr), Some(op_rhs)) => {
                            match get_uc_mut!(ptr) {
                                Expr::Binary(_, ptr_op, ptr_rhs) => {
                                    if op_rhs.precedence() >= ptr_op.precedence() {
                                        let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr_rhs, op_rhs, new_rhs)));
                                        *ptr_rhs = new_expr;

                                        rhs_ptr = Some(&*new_expr);
                                    } else if op_rhs.precedence() > op_lhs.precedence() {
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr, op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        //just need to move the lhs down a bit
                                        *ptr = new_expr;
                                    } else {
                                        stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op_rhs, self.bump.alloc(UnsafeCell::new(expr))));
                                        rhs_ptr = None;
                                    }
                                }
                                //NOTE: this should be unreachable
                                _ => todo!()
                            }
                        }
                        (Some(_), None, Some(op)) => {
                            stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op, self.bump.alloc(UnsafeCell::new(expr))));
                        }
                        _ => todo!()
                    }
                    */
                }
                Token::PropertyValue(PropertyValue::Int(i)) => {
                    let parsed = parse_u32(i)?;
                    let mut expr = Expr::Num(parsed);

                    take_expr(expr, &mut unop_ptr, &mut stored_unop_expr, &mut stored_expr, &mut rhs_ptr, &mut stored_op, self.bump);

                    /*
                    if let Some(ptr) = unop_ptr {
                        *get_uc_mut!(ptr) = expr;
                        expr = core::mem::take(&mut stored_unop_expr).unwrap();
                        unop_ptr = None;
                    }

                    match (stored_expr.as_mut(), rhs_ptr.as_mut(), core::mem::take(&mut stored_op)) {
                        (None, None, None) => {
                            stored_expr = Some(expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, old_rhs)), None, Some(op_rhs)) if op_rhs.precedence() >= op_lhs.precedence() => {
                            let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                            let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(old_rhs, op_rhs, new_rhs)));
                            *old_rhs = new_expr;

                            rhs_ptr = Some(&*new_expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, _)), Some(ptr), Some(op_rhs)) => {
                            match get_uc_mut!(ptr) {
                                Expr::Binary(_, ptr_op, ptr_rhs) => {
                                    if op_rhs.precedence() >= ptr_op.precedence() {
                                        let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr_rhs, op_rhs, new_rhs)));
                                        *ptr_rhs = new_expr;

                                        rhs_ptr = Some(&*new_expr);
                                    } else if op_rhs.precedence() > op_lhs.precedence() {
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr, op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        //just need to move the lhs down a bit
                                        *ptr = new_expr;
                                    } else {
                                        stored_expr = stored_expr.map(|e| Expr::Binary(BinaryExpr::new(self.bump.alloc(UnsafeCell::new(e)), op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        rhs_ptr = None;
                                    }
                                }
                                //NOTE: this should be unreachable
                                _ => todo!()
                            }
                        }
                        (Some(_), None, Some(op)) => {
                            stored_expr = stored_expr.map(|e| Expr::Binary(BinaryExpr::new(self.bump.alloc(UnsafeCell::new(e)), op, self.bump.alloc(UnsafeCell::new(expr)))));
                        }
                        _ => todo!()
                    }
                    */
                }
                Token::ParenthesisR => {
                    todo!("unexpected")
                }
                _ => todo!(),
            }
            self.lex.pop_saved_token();
        }
        todo!()
    }

    fn parse_ternary_branch_expr(&mut self) -> Result<Expr<'b>, PErr<'a>> {
        //this is pretty much the same thing as parse_ternary_expr
        //except with the ctx that we have a ':' already

        self.lex.pop_saved_token();

        let mut stored_op = None;

        let mut stored_unop_expr = None;
        let mut unop_ptr: Option<&UnsafeCell<Expr>> = None;

        let mut stored_expr = None;
        let mut rhs_ptr = None;
        while let Some(tok) = self.lex.peek_token()? {
            match tok {
                Token::Operand(Operand::Condition) => {
                    if stored_op.is_some() {
                        //smth like 1 + ? 
                        todo!()
                    }

                    if let Some(cond_expr) = core::mem::take(&mut stored_expr) {
                        let (branch_true, branch_false) = self.parse_ternary_expr()?;

                        return Ok(Expr::Ternary(TernaryExpr::new(self.bump.alloc(UnsafeCell::new(cond_expr)), self.bump.alloc(UnsafeCell::new(branch_true)), self.bump.alloc(UnsafeCell::new(branch_false)))))
                    } else {
                        todo!()
                    }
                }
                Token::Operand(Operand::Branch) => {
                    if let Some(expr) = core::mem::take(&mut stored_expr) {
                        return Ok(expr)
                    } else {
                        todo!()
                    }
                }
                Token::Operand(op) => {
                    match (stored_op.as_ref(), stored_expr.as_ref()) {
                        (None, None) => {
                            if let Some(unop) = op.as_unop() {
                                if let Some(ptr) = unop_ptr {
                                    let refr = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));
                                    *get_uc_mut!(ptr) = Expr::Unary(UnaryExpr::new(unop, refr));
                                    unop_ptr = Some(refr);
                                } else {
                                    let num = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));

                                    unop_ptr = Some(&*num);
                                    stored_unop_expr = Some(Expr::Unary(UnaryExpr::new(unop, num)));
                                }
                            } else {
                                //this would be like +2 * 3
                                todo!()
                            }
                        }
                        (None, Some(_)) => {
                            if let Some(binop) = op.as_binop() {
                                stored_op = Some(binop);
                            } else {
                                //this would be like 2 + 3 !
                                todo!()
                            }
                        }
                        (Some(_), Some(_)) => {
                            if let Some(unop) = op.as_unop() {
                                if let Some(ptr) = unop_ptr {
                                    let refr = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));
                                    *get_uc_mut!(ptr) = Expr::Unary(UnaryExpr::new(unop, refr));
                                    unop_ptr = Some(refr);
                                } else {
                                    let num = self.bump.alloc(UnsafeCell::new(Expr::Num(0)));

                                    unop_ptr = Some(&*num);
                                    stored_unop_expr = Some(Expr::Unary(UnaryExpr::new(unop, num)));
                                }
                            } else {
                                //this would be like 2 */ 3
                                todo!()
                            }
                        }
                        _ => todo!(),
                    }
                }
                Token::ParenthesisL => {
                    let mut expr = self.parse_expr()?;


                    take_expr(expr, &mut unop_ptr, &mut stored_unop_expr, &mut stored_expr, &mut rhs_ptr, &mut stored_op, self.bump);

                    /*
                    if let Some(ptr) = unop_ptr {
                        *get_uc_mut!(ptr) = expr;
                        expr = core::mem::take(&mut stored_unop_expr).unwrap();
                        unop_ptr = None;
                    }

                    match (stored_expr.as_mut(), rhs_ptr.as_mut(), core::mem::take(&mut stored_op)) {
                        (None, None, None) => {
                            stored_expr = Some(expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, old_rhs)), None, Some(op_rhs)) if op_rhs.precedence() >= op_lhs.precedence() => {
                            let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                            let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(old_rhs, op_rhs, new_rhs)));
                            *old_rhs = new_expr;

                            rhs_ptr = Some(&*new_expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, _)), Some(ptr), Some(op_rhs)) => {
                            match get_uc_mut!(ptr) {
                                Expr::Binary(_, ptr_op, ptr_rhs) => {
                                    if op_rhs.precedence() >= ptr_op.precedence() {
                                        let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr_rhs, op_rhs, new_rhs)));
                                        *ptr_rhs = new_expr;

                                        rhs_ptr = Some(&*new_expr);
                                    } else if op_rhs.precedence() > op_lhs.precedence() {
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr, op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        //just need to move the lhs down a bit
                                        *ptr = new_expr;
                                    } else {
                                        stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op_rhs, self.bump.alloc(UnsafeCell::new(expr))));
                                        rhs_ptr = None;
                                    }
                                }
                                //NOTE: this should be unreachable
                                _ => todo!()
                            }
                        }
                        (Some(_), None, Some(op)) => {
                            stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op, self.bump.alloc(UnsafeCell::new(expr))));
                        }
                        _ => todo!()
                    }
                    */
                }
                Token::PropertyValue(PropertyValue::Int(i)) => {
                    let parsed = parse_u32(i)?;
                    let mut expr = Expr::Num(parsed);

                    take_expr(expr, &mut unop_ptr, &mut stored_unop_expr, &mut stored_expr, &mut rhs_ptr, &mut stored_op, self.bump);

                    /*
                    if let Some(ptr) = unop_ptr {
                        *get_uc_mut!(ptr) = expr;
                        expr = core::mem::take(&mut stored_unop_expr).unwrap();
                        unop_ptr = None;
                    }

                    match (stored_expr.as_mut(), rhs_ptr.as_mut(), core::mem::take(&mut stored_op)) {
                        (None, None, None) => {
                            stored_expr = Some(expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, old_rhs)), None, Some(op_rhs)) if op_rhs.precedence() >= op_lhs.precedence() => {
                            let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                            let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(old_rhs, op_rhs, new_rhs)));
                            *old_rhs = new_expr;

                            rhs_ptr = Some(&*new_expr);
                        }
                        (Some(Expr::Binary(_, op_lhs, _)), Some(ptr), Some(op_rhs)) => {
                            match get_uc_mut!(ptr) {
                                Expr::Binary(_, ptr_op, ptr_rhs) => {
                                    if op_rhs.precedence() >= ptr_op.precedence() {
                                        let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr_rhs, op_rhs, new_rhs)));
                                        *ptr_rhs = new_expr;

                                        rhs_ptr = Some(&*new_expr);
                                    } else if op_rhs.precedence() > op_lhs.precedence() {
                                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr, op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        //just need to move the lhs down a bit
                                        *ptr = new_expr;
                                    } else {
                                        stored_expr = stored_expr.map(|e| Expr::Binary(BinaryExpr::new(self.bump.alloc(UnsafeCell::new(e)), op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                                        rhs_ptr = None;
                                    }
                                }
                                //NOTE: this should be unreachable
                                _ => todo!()
                            }
                        }
                        (Some(_), None, Some(op)) => {


                            stored_expr = stored_expr.map(|e| Expr::Binary(BinaryExpr::new(self.bump.alloc(UnsafeCell::new(e)), op, self.bump.alloc(UnsafeCell::new(expr)))));
                        }
                        _ => todo!()
                    }
                    */
                }
                Token::ParenthesisR => {
                    if let Some(expr) = core::mem::take(&mut stored_expr) {
                        if unop_ptr.is_some() {
                            todo!()
                        }
                        return Ok(expr)
                    } else {
                        todo!()
                    }
                }
                _ => todo!(),
            }
            self.lex.pop_saved_token();
        }
        todo!()
    }

    fn insert_labels(&mut self, labels: &mut Vec<Label<'a>>, mut f: impl FnMut(Label<'a>, &mut HashMap<Label<'a>, LabelReference<'a, 'b>>) -> Option<LabelReference<'a, 'b>>) -> Result<(), PErr<'a>> {
        for label in labels.iter() {
            if let Some(refr) = f(Label::new(label.name), &mut self.pctx.label_to_reference) {
                todo!("duplicate labels");
            }
        }
        labels.clear();
        Ok(())
    }
}


fn take_expr<'b>(mut expr: Expr<'b>, unop_ptr: &mut Option<&UnsafeCell<Expr<'b>>>, stored_unop_expr: &mut Option<Expr<'b>>, stored_expr: &mut Option<Expr<'b>>, rhs_ptr: &mut Option<&UnsafeCell<Expr<'b>>>, stored_op: &mut Option<crate::expr::BinOp>, bump: &'b bumpalo::Bump) {
    if let Some(ptr) = core::mem::take(unop_ptr) {
        *get_uc_mut!(ptr) = expr;
        expr = core::mem::take(stored_unop_expr).unwrap();
    }

    match (stored_expr.as_mut(), rhs_ptr.as_mut(), core::mem::take(stored_op)) {
        (None, None, None) => {
            *stored_expr = Some(expr);
        }
        (Some(Expr::Binary(lhs)), None, Some(op_rhs)) if op_rhs.precedence() >= lhs.precedence() => {
            let new_rhs = bump.alloc(UnsafeCell::new(expr));
            let new_expr = bump.alloc(UnsafeCell::new(Expr::Binary(BinaryExpr::new(lhs.rhs, op_rhs, new_rhs))));
            lhs.rhs = new_expr;
            *rhs_ptr = Some(&*new_expr);
        }
        /*
        (Some(Expr::Binary(_, op_lhs, old_rhs)), None, Some(op_rhs)) if op_rhs.precedence() >= op_lhs.precedence() => {
            let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
            let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(old_rhs, op_rhs, new_rhs)));
            *old_rhs = new_expr;

            rhs_ptr = Some(&*new_expr);
        }
        */
        (Some(Expr::Binary(lhs)), Some(ptr), Some(op_rhs)) => {
            match get_uc_mut!(ptr) {
                Expr::Binary(p) => {
                    if op_rhs.precedence() >= p.precedence() {
                        let new_rhs = bump.alloc(UnsafeCell::new(expr));
                        let new_expr = bump.alloc(UnsafeCell::new(Expr::Binary(BinaryExpr::new(p.rhs, op_rhs, new_rhs))));
                        p.rhs = new_expr;

                        *rhs_ptr = Some(&*new_expr);
                    } else if op_rhs.precedence() > lhs.precedence() {
                        todo!("below definately does not work")

                        /*
                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr, op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                        //just need to move the lhs down a bit
                        *ptr = new_expr;
                        */
                    } else {
                        *stored_expr = core::mem::take(stored_expr).map(|e| Expr::Binary(BinaryExpr::new(bump.alloc(UnsafeCell::new(e)), op_rhs, bump.alloc(UnsafeCell::new(expr)))));
                        *rhs_ptr = None;
                    }
                }
                //NOTE: this should be unreachable
                _ => todo!()
            }
        }
        /*
        (Some(Expr::Binary(_, op_lhs, _)), Some(ptr), Some(op_rhs)) => {
            match get_uc_mut!(ptr) {
                Expr::Binary(_, ptr_op, ptr_rhs) => {
                    if op_rhs.precedence() >= ptr_op.precedence() {
                        let new_rhs = self.bump.alloc(UnsafeCell::new(expr));
                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr_rhs, op_rhs, new_rhs)));
                        *ptr_rhs = new_expr;

                        rhs_ptr = Some(&*new_expr);
                    } else if op_rhs.precedence() > op_lhs.precedence() {
                        let new_expr = self.bump.alloc(UnsafeCell::new(Expr::Binary(ptr, op_rhs, self.bump.alloc(UnsafeCell::new(expr)))));
                        //just need to move the lhs down a bit
                        *ptr = new_expr;
                    } else {
                        stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op_rhs, self.bump.alloc(UnsafeCell::new(expr))));
                        rhs_ptr = None;
                    }
                }
                //NOTE: this should be unreachable
                _ => todo!()
            }
        }
        */
        (Some(_), None, Some(op)) => {
            *stored_expr = core::mem::take(stored_expr).map(|e| Expr::Binary(BinaryExpr::new(bump.alloc(UnsafeCell::new(e)), op, bump.alloc(UnsafeCell::new(expr)))));

            //stored_expr = stored_expr.map(|e| Expr::Binary(self.bump.alloc(UnsafeCell::new(e)), op, self.bump.alloc(UnsafeCell::new(expr))));
        }
        _ => todo!()
    }
}

#[derive(Debug)]
pub struct ParsedLex<'a, 'b, 'c> {
    pub(crate) pctx: &'c mut PCtx<'a, 'b>,
}

impl <'a, 'b, 'c> ParsedLex<'a, 'b, 'c> where 'b: 'a {
    pub fn labels(&self) -> impl Iterator<Item = &Label<'a>> {
        self.pctx.label_to_reference.keys()
    }

    pub fn label_count(&self) -> usize {
        self.pctx.label_to_reference.len()
    }

    pub fn refr_label(&self, label: &Label<'a>) -> Option<&LabelReference<'a, 'b>> {
        self.pctx.label_to_reference.get(label)
    }
}

use crate::ref_tag::{LabelReference, InlineNumber, PPropValueReference, PHandleRef, LabelRef, PByte, PPropReference, PNodeReference};

use beef::Cow;
pub use parsed::*;
use crate::Expr;
use crate::expr::{BinaryExpr, UnaryExpr, TernaryExpr};

mod parsed {
    use crate::PErr;
    use super::NodeRootKind;
    use beef::Cow;
    use crate::token::*;
    use core::cell::UnsafeCell;
    use crate::path;

    #[derive(PartialEq, Eq, Debug)]
    pub struct PReference<'a> {
        refr: Cow<'a, str>,
    }

    impl <'a> From<Reference<'a>> for PReference<'a> {
        fn from(f: Reference<'a>) -> PReference<'a> {
            PReference {
                refr: f.refr.into()
            }
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct PPHandle<'a> {
        handle: Cow<'a, str>,
    }

    impl <'a> From<PHandle<'a>> for PPHandle<'a> {
        fn from(f: PHandle<'a>) -> PPHandle<'a> {
            PPHandle {
                handle: f.handle.into(),
            }
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub struct PNodePath<'a> {
        path: Cow<'a, str>,
    }




    impl <'a> From<NodePath<'a>> for PNodePath<'a> {
        fn from(f: NodePath<'a>) -> PNodePath<'a> {
            PNodePath {
                path: f.path.into(),
            }
        }
    }

    use crate::path::Path;

    pub struct PNode<'a, 'b> {
        //NOTE: were not storing labels here cause why would we lmao
        // its better to just have them all in one spot
        memaddr: Option<&'a str>,
        path: &'b Path<'a, 'b>,
        name: &'b UnsafeCell<Cow<'a, str>>,
        subnodes: &'b UnsafeCell<Vec<PNode<'a, 'b>>>,
        properties: &'b UnsafeCell<Vec<PProp<'a, 'b>>>,
    }


    impl <'a, 'b> PNode<'a, 'b> where 'b: 'a {
        pub(crate) fn new( path: &'b Path<'a, 'b>, subnodes: &'b UnsafeCell<Vec<PNode<'a, 'b>>>, properties: &'a UnsafeCell<Vec<PProp<'a, 'b>>>, name: &'a str, memaddr: Option<&'a str>) -> Self {
            let name = match path {
                Path::Subnode(_, a) => a,
                Path::Root(r) => match r {
                    NodeRootKind::Path(p) => p,
                    NodeRootKind::Refrence(r) => r,
                    NodeRootKind::Empty(e) => e,
                }
            };
            
            Self {
                path,
                name,
                subnodes,
                properties,
                memaddr,
            }
        }

        pub fn name(&self) -> &str {
            get_uc!(self.name)
        }

        pub fn replace_name(&mut self, name: &'a str) -> Result<(), PErr<'a>> {
            //FIXME: check if chars are valid

            let memaddr = name.chars().position(|a| a == '@').map(|pos| &name[pos..]);
            let n = get_uc_mut!(self.name);

            *n = beef::Cow::borrowed(name);
            self.memaddr = memaddr;
            Ok(())
        }

        pub fn set_name(&mut self, name: &str) -> Result<(), PErr<'a>> {
            //NOTE: might be good to save the pos instead of the str in the memaddr
            //or have a custom type for it
            todo!()
            /*
            let pos = name.chars().position(|a| a == '@');
            let n = get_uc_mut!(self.name);

            let owned = name.to_owned();

            let memaddr = pos.map(|p| &owned[p..]);

            *n = beef::Cow::owned(name.to_owned());
            self.memaddr = memaddr;
            Ok(())
            */
        }

        pub fn subnode(&self, name: &str) -> Option<&Self> {
            get_uc!(self.subnodes).iter().find(|subnode| subnode.name() == name)
        }

        pub fn subnode_mut(&mut self, name: &str) -> Option<&mut Self> {
            get_uc_mut!(self.subnodes).iter_mut().find(|subnode| subnode.name() == name)
        }

        pub fn is_root(&self) -> Option<&NodeRootKind<'a>> {
            match self.path {
                Path::Root(kind) => Some(kind),
                _ => None,
            }
        }

        /*
        pub fn move_node(&mut self, path: impl IntoNodePath<'a>) -> Result<(), PErr<'a>> {
            if self.is_root().is_some() {
                todo!()
            }

            let mut segments = path.into_path_segments();
            segments.next();

            self.move_node_inner(segments)?;
            Ok(())
        }
        */

        fn move_node_inner(&mut self, mut path: impl Iterator<Item = &'a str>) -> Result<(), PErr<'a>> {
            let p = &mut path;
            if let Some(segment) = p.next() {
                if let Some(node) = self.subnode_mut(segment) {
                    node.move_node_inner(path)
                } else {
                    todo!()
                }
            } else {



                Ok(())
            }
        }

        pub fn memaddr(&self) -> Option<&'a str> {
            self.memaddr
        }

        /*
        pub fn find_node<'c>(&'c self, path: impl IntoNodePath<'a>) -> Option<&'c Self> {
            let mut segments = path.into_path_segments();
            segments.next();

            let mut node = self;

            while let Some(path) = segments.next() {
                if let Some(new_node) = node.subnode(path) {
                    node = new_node;
                } else {
                    return None;
                }
            }
            return Some(node)
        }
        */

        pub fn path(&self) -> path::NodePath<'a, 'b> {
            path::NodePath::new(self.path)
        }

        /*
        pub fn find_node_mut<'c>(&'c mut self, path: impl IntoNodePath<'a>) -> Option<&'c mut Self> {
            let mut segments = path.into_path_segments();
            segments.next();

            let mut node = self;

            while let Some(path) = segments.next() {
                if let Some(new_node) = node.subnode_mut(path) {
                    node = new_node;
                } else {
                    return None;
                }
            }
            return Some(node)
        }
        */
    }



    impl <'a, 'b> core::fmt::Debug for PNode<'a, 'b> {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            //FIXME: add a feature flag to not print out all of the subnodes (as it can get quite large)
            let subnodes = get_uc!(self.subnodes);
            let properties = get_uc!(self.properties);
            let name = get_uc!(self.name);

            f.debug_struct("PNode")
                .field("name", &name)
                .field("memaddr", &self.memaddr)
                .field("path", &self.path)
                .field("properties", &properties)
                .field("subnodes", &subnodes)
                .finish()?;
            Ok(())
        }
    }

    use super::PropertyValues;

    pub struct PProp<'a, 'b> {
        name: Cow<'a, str>,
        pub(crate) values: Option<&'b UnsafeCell<PropertyValues<'a, 'b>>>
    }

    impl <'a, 'b> core::fmt::Debug for PProp<'a, 'b> {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            let values = self.values.map(|v| get_uc!(v));

            f.debug_struct("PNode")
                .field("name", &self.name)
                .field("values", &values)
                .finish()?;
            Ok(())
        }
    }

    impl <'a, 'b> core::cmp::PartialEq for PProp<'a, 'b> {
        fn eq(&self, rhs: &Self) -> bool {
            self.name == rhs.name && self.values.map(|a| get_uc!(a)) == rhs.values.map(|b| get_uc!(b))
        }
    }

    impl <'a, 'b> PProp<'a, 'b> {
        pub(crate) fn new(name: &'a str, values: Option<&'b UnsafeCell<PropertyValues<'a, 'b>>>) -> Self {
            Self {
                name: Cow::borrowed(name),
                values,
            }
        }
    }

    #[derive(Debug)]
    pub struct PMemreserve {
        addr: u64,
        len: u64,
    }

    impl PMemreserve {
        pub(crate) fn new(addr: u64, len: u64) -> Self {
            Self {
                addr,
                len,
            }
        }
    }

    use crate::Expr;
#[derive(Debug, PartialEq, Eq)]
pub enum ExprOrU32<'b> {
    U32(u32),
    Expr(Expr<'b>),
    Char(char),
}

impl <'b> ExprOrU32<'b> {
    pub fn as_u32(&self) -> u32 {
        match self {
            Self::U32(n) => *n,
            Self::Expr(e) => e.eval(),
            Self::Char(c) => (*c).into(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ExprsOrU64<'b> {
    pub(crate) inner: (ExprOrU32<'b>, ExprOrU32<'b>),
}

impl <'b> ExprsOrU64<'b> {
    pub(crate) fn new(first: ExprOrU32<'b>, last: ExprOrU32<'b>) -> Self {
        Self {
            inner: (first, last),
        }
    }
}

impl <'b> ExprsOrU64<'b> {
    pub fn as_u64(&self) -> u64 {
        (self.inner.0.as_u32() as u64) << 32 + (self.inner.1.as_u32() as u64)
    }
}

#[derive(PartialEq, Eq, Debug)]
pub enum MultiProperty<'a, 'b> {
    BytesArray(Vec<Vec<u8>>),
    StringArray(Vec<Cow<'a, str>>),
    ReferenceArray(Vec<PReference<'a>>),
    PHandleArray(Vec<PPHandle<'a>>),
    PHandlesArray(Vec<Vec<PPHandle<'a>>>),
    NodePathArray(Vec<PNodePath<'a>>),
    PHandleArrayArray(Vec<(PPHandle<'a>, Vec<ExprOrU32<'b>>)>),
    U32Array(Vec<ExprOrU32<'b>>),
    U64Array(Vec<ExprsOrU64<'b>>),
    IntArrayArray(Vec<Vec<ExprOrU32<'b>>>),
}


}


#[derive(PartialEq, Eq, Debug)]
pub enum PropertyValues<'a, 'b> {
    Empty,
    Single(PPropValue<'a, 'b>),
    Multi(MultiProperty<'a, 'b>),
    Mixed(Vec<PPropValue<'a, 'b>>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum PPropValue<'a, 'b> {
    Bytes(Vec<u8>),
    String(Cow<'a, str>),
    Reference(PReference<'a>),
    PHandle(PPHandle<'a>),
    PHandles(Vec<PPHandle<'a>>),
    NodePath(PNodePath<'a>),
    PHandleArray((PPHandle<'a>, Vec<ExprOrU32<'b>>)),
    U32(ExprOrU32<'b>),
    U64(ExprsOrU64<'b>),
    IntArray(Vec<ExprOrU32<'b>>),
}

use paste::paste;

macro_rules! multi_prop_push {
    ($($kind:ident),*$(,)?) => {
        paste!{
            impl <'a, 'b> MultiProperty<'a, 'b> {
                fn try_push(&mut self, value: PPropValue<'a, 'b>) -> Result<(), Vec<PPropValue<'a, 'b>>> {
                    match (&mut *self, value) {
                        $(
                            (Self::[<$kind Array>](arr), PPropValue::$kind(s)) => {
                                arr.push(s);
                                Ok(())
                            }
                            (Self::[<$kind Array>](_), other) => {
                                let a = core::mem::replace(self, Self::BytesArray(Vec::new()));

                                if let Self::[<$kind Array>](arr) = a {
                                    let mut out = arr.into_iter().map(|it| PPropValue::$kind(it)).collect::<Vec<_>>();
                                    out.push(other);
                                    Err(out)
                                } else {
                                    unreachable!()
                                }
                            }
                         )*
                    }
                }
            }

            impl <'a, 'b> PropertyValues<'a, 'b> {
                //TODO: do more complicated checking of multiple values
                //like if theres multiple numbers just change it to one big numbers
                // or same for phandles
                fn add_value(values: &'b UnsafeCell<Self>, value: PPropValue<'a, 'b>) {

                    let r = get_uc_mut!(values);

                    match r {
                        PropertyValues::Empty => *r = PropertyValues::Single(value),
                        
                        PropertyValues::Single(p) => match (core::mem::replace(p, PPropValue::String("".into())), value) {
                            $(
                                (PPropValue::$kind(v1), PPropValue::$kind(v2)) => *r = PropertyValues::Multi(MultiProperty::[<$kind Array>](vec![v1.into(), v2.into()])),
                             )*
                            (v1, v2) =>   *get_uc_mut!(values) = PropertyValues::Mixed(vec![v1, v2]),
                        }
                        PropertyValues::Multi(m) => {
                            if let Err(mixed) = m.try_push(value) {
                                *r = PropertyValues::Mixed(mixed)
                            }
                        }
                        PropertyValues::Mixed(m) => {
                            m.push(value)
                        }
                    }
                }
            }
        }
    }
}

multi_prop_push! {
    Bytes,
    String,
    Reference,
    PHandle,
    PHandles,
    NodePath,
    PHandleArray,
    U32,
    U64,
    IntArray,
}

fn parse_u32(str: &str) -> Result<u32, std::num::ParseIntError> {
    if str.len() > 2 && &str[..2] == "0x" {
        u32::from_str_radix(&str[2..], 16)
    } else {
        u32::from_str_radix(str, 10)
    }
}
