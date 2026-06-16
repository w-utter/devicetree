#[derive(Debug, PartialEq, Eq)]
pub struct FlattenedLex<'a> {
    bytes: &'a [u8],
    offset: usize,
    ctx: FLCtx,
    ignore_nop: bool,
}

impl <'a> FlattenedLex<'a> {
    pub fn from_bytes(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            offset: 0,
            ctx: FLCtx::default(),
            ignore_nop: false,
        }
    }

    pub fn ignore_nop(mut self) -> Self {
        self.ignore_nop = true;
        self
    }

    pub fn next_token(&mut self) -> Result<Option<Token<'a>>, RPErr<'a>> {
        let token = match &mut self.ctx {
            FLCtx::Header => {
                let (header, _len) = take_header(self.bytes)?;
                self.ctx.into_memreserve(&header);
                Token::Header(header)
            }
            FLCtx::Memreserve(ctx) => {
                if let Some(m) = take_memreserve(&self.bytes[ctx.memreserve_offset + self.offset..])? {
                    self.offset += 16;
                    Token::Memreserve(m)
                } else {
                    self.offset = 0;
                    self.ctx.into_structure();

                    return self.next_token();
                }
            }
            FLCtx::Structure(ctx, depth) => {
                let (structure, len) = take_structure_block(&self.bytes[ctx.struct_offset + self.offset..])?;
                self.offset += len;

                match structure {
                    StructureNode::Nop if self.ignore_nop => return self.next_token(),
                    StructureNode::Nop => Token::Nop,

                    StructureNode::BeginNode(b) => {
                        *depth += 1;
                        Token::BeginNode(b)
                    }
                    StructureNode::EndNode => {
                        if let Some(sub) = depth.checked_sub(1) {
                            *depth = sub;
                        } else {
                            todo!()
                        }
                        Token::EndNode
                    }
                    StructureNode::Property(p) => Token::Property(p),

                    StructureNode::EndStructure => {
                        self.ctx.into_strings();
                        return Ok(None)
                    }
                }
            }
            FLCtx::Strings(_) => return Ok(None)
        };
        Ok(Some(token))
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub enum FLCtx {
    #[default]
    Header,
    Memreserve(HeaderCtx),
    Structure(HeaderCtx, usize),
    Strings(HeaderCtx),
}

impl FLCtx {
    fn into_memreserve(&mut self, header: &Header) {
        *self = Self::Memreserve(HeaderCtx::from_header(header))
    }

    fn into_structure(&mut self) {
        match self {
            Self::Memreserve(hctx) => *self = Self::Structure(*hctx, 0),
            _ => unreachable!(),
        }
    }

    fn into_strings(&mut self) {
        match self {
            Self::Structure(hctx, 0) => *self = Self::Strings(*hctx),
            _ => unreachable!(),
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct HeaderCtx {
    struct_offset: usize,
    strings_offset: usize,
    memreserve_offset: usize,
}

impl HeaderCtx {
    fn from_header(header: &Header) -> Self {
        let Header {
            structure_offset,
            strings_offset,
            memreserve_offset,
            ..
        } = header;

        Self {
            struct_offset: *structure_offset as _,
            strings_offset: *strings_offset as _,
            memreserve_offset: *memreserve_offset as _,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub enum Path<'a, 'b> {
    #[default]
    Root,
    Subnode(&'b Path<'a, 'b>, &'a str),
}

#[derive(Default)]
struct FPCtx<'a, 'b> {
    path: Option<&'b Path<'a, 'b>>,
    memreserves: Vec<Memreserve>,
}

pub struct FlattenedParser<'a, 'b> {
    fpctx: FPCtx<'a, 'b>,
    lex: FlattenedLex<'a>,
    bump: &'b Bump,
}

#[derive(Debug)]
pub struct Node<'a, 'b> {
    name: &'a str,
    memaddr: Option<&'a str>,
    path: &'b Path<'a, 'b>,
    properties: Vec<PProp<'a>>,
    subnodes: Vec<Node<'a, 'b>>,
}

use bumpalo::Bump;

impl <'a, 'b> Node<'a, 'b> {
    fn new(path: &'b Path<'a, 'b>, properties: Vec<PProp<'a>>, subnodes: Vec<Node<'a, 'b>>, name: &'a str, memaddr: Option<&'a str>) -> Self {
        Self {
            path,
            properties,
            subnodes,
            name,
            memaddr,
        }
    }
}

impl <'a, 'b> FlattenedParser<'a, 'b> {
    pub fn from_lex(lex: FlattenedLex<'a>, bump: &'b Bump) -> Self {
        Self {
            lex,
            fpctx: Default::default(),
            bump,
        }
    }

    pub fn parse_lex(&mut self) -> Result<Option<Node<'a, 'b>>, RPErr<'a>> {
        let mut out = None;
        while let Some(tok) = self.lex.next_token()? {
            match tok {
                Token::BeginNode(n) => {
                    //TODO check if the root node is empty
                    if out.is_some() {
                        todo!()
                    }
                    out = Some(self.parse_lex_first(&Path::Root)?);
                }
                Token::Property(p) => {
                    todo!()
                }
                Token::EndNode => todo!(),
                Token::Memreserve(m) => {
                    self.fpctx.memreserves.push(m)
                }
                _ => (),
            }
        }
        Ok(out)
    }

    //FIXME: have a better storage method than just vec's
    fn parse_lex_first(&mut self, path: &'b Path<'a, 'b>) -> Result<Node<'a, 'b>, RPErr<'a>> {
        let mut properties = Vec::new();
        let mut subnodes = Vec::new();

        while let Some(tok) = self.lex.next_token()? {
            match tok {
                Token::BeginNode(n) => {
                    let subnode = self.parse_lex_with_ctx(&path, n.name, n.memaddr)?;
                    subnodes.push(subnode);
                }
                Token::Property(p) => {
                    properties.push(p.resolve(&self.lex)?)
                }
                Token::EndNode => return Ok(Node::new(path, properties, subnodes, "", None)),
                _ => (),
            }
        }
        todo!()
    }

    fn parse_lex_with_ctx(&mut self, path: &'b Path<'a, 'b>, name: &'a str, memaddr: Option<&'a str>) -> Result<Node<'a, 'b>, RPErr<'a>> {
        let path = self.bump.alloc(Path::Subnode(path, name));
        let mut properties = Vec::new();
        let mut subnodes = Vec::new();

        while let Some(tok) = self.lex.next_token()? {
            match tok {
                Token::BeginNode(n) => {
                    let subnode = self.parse_lex_with_ctx(path, n.name, n.memaddr)?;
                    subnodes.push(subnode);
                }
                Token::Property(p) => {
                    properties.push(p.resolve(&self.lex)?)
                }
                Token::EndNode => return Ok(Node::new(path, properties, subnodes, name, memaddr)),
                _ => (),
            }
        }
        todo!("uh oh no end node")
    }
}




#[derive(Debug, PartialEq, Eq)]
pub struct Memreserve {
    addr: u64,
    len: u64,
}

impl Memreserve {
    fn new(addr: u64, len: u64) -> Self {
        Self {
            addr,
            len,
        }
    }
}

fn take_memreserve<'a>(data: &'a [u8]) -> Result<Option<Memreserve>, RPErr<'a>> {
    if data.len() < 16 {
        todo!()
    }

    let addr = take_u64(data)?;
    let len = take_u64(&data[8..])?;

    if addr == 0 && len == 0 {
        Ok(None)
    } else {
        Ok(Some(Memreserve::new(addr, len)))
    }
}

use core::ffi::CStr;

#[derive(Debug, PartialEq, Eq)]
pub struct BeginNode<'a> {
    name: &'a str,
    memaddr: Option<&'a str>,
}

impl<'a> BeginNode<'a> {
    fn new(name: &'a str, memaddr: Option<&'a str>) -> Self {
        Self { name, memaddr }
    }
}

fn take_nstr<'a>(data: &'a [u8]) -> Result<&'a str, RPErr<'a>> {
    Ok(CStr::from_bytes_until_nul(data)?.to_str()?)
}

fn take_node_name<'a>(data: &'a [u8]) -> Result<(&'a str, Option<&'a str>), RPErr<'a>> {
    let str = take_nstr(data)?;
    let memaddr = str.find('@').map(|idx| &str[idx + 1..]);
    Ok((str, memaddr))
}

fn take_begin_node<'a>(data: &'a [u8]) -> Result<(BeginNode<'a>, usize), RPErr<'a>> {
    let (name, memaddr) = take_node_name(data)?;
    let len = name.len() + 1;
    Ok((BeginNode::new(name, memaddr), size_to_align_u32(len)))
}

#[derive(Debug)]
pub enum RPErr<'a> {
    MissingLen(usize),
    A(&'a ()),
}

impl <'a> std::error::Error for RPErr<'a> {}

impl <'a> std::fmt::Display for RPErr<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}

use core::ffi::FromBytesUntilNulError;
use std::array::TryFromSliceError;

impl<'a> From<TryFromSliceError> for RPErr<'a> {
    fn from(f: TryFromSliceError) -> RPErr<'a> {
        todo!()
    }
}

use std::str::Utf8Error;
impl<'a> From<Utf8Error> for RPErr<'a> {
    fn from(f: Utf8Error) -> RPErr<'a> {
        todo!()
    }
}

impl<'a> From<FromBytesUntilNulError> for RPErr<'a> {
    fn from(f: FromBytesUntilNulError) -> RPErr<'a> {
        todo!()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Token<'a> {
    Header(Header),
    Memreserve(Memreserve),
    BeginNode(BeginNode<'a>),
    EndNode,
    Property(Property<'a>),
    Nop,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Header {
    magic: u32,
    len: u32,
    structure_offset: u32,
    strings_offset: u32,
    memreserve_offset: u32,
    version: u32,
    lowest_compatible_version: u32,
    cpu_boot_id: Option<u32>,
    strings_len: Option<u32>,
    structure_len: Option<u32>,
}

impl Header {
    fn new(
        magic: u32,
        len: u32,
        structure_offset: u32,
        strings_offset: u32,
        memreserve_offset: u32,
        version: u32,
        lowest_compatible_version: u32,
        cpu_boot_id: Option<u32>,
        strings_len: Option<u32>,
        structure_len: Option<u32>,
    ) -> Self {
        Self {
            magic,
            len,
            structure_offset,
            strings_offset,
            memreserve_offset,
            version,
            lowest_compatible_version,
            cpu_boot_id,
            strings_len,
            structure_len,
        }
    }
}

fn take_header<'a>(data: &'a [u8]) -> Result<(Header, usize), RPErr<'a>> {
    if data.len() < 28 {
        todo!()
    }

    let magic = take_u32(data)?;
    let len = take_u32(&data[4..])?;
    let structure_offset = take_u32(&data[8..])?;
    let strings_offset = take_u32(&data[12..])?;
    let memreserve_offset = take_u32(&data[16..])?;
    let version = take_u32(&data[20..])?;
    let lowest_compatible_version = take_u32(&data[24..])?;

    if version > 17 {
        todo!()
    }

    let extra_len = match version {
        0..2 => 0,
        2..3 => 4,
        3..17 => 8,
        17.. => 12,
    };

    if data.len() < 28 + extra_len {
        todo!()
    }

    let cpu_boot_id = if version >= 2 {
        Some(take_u32(&data[28..])?)
    } else {
        None
    };

    let strings_len = if version >= 3 {
        Some(take_u32(&data[32..])?)
    } else {
        None
    };

    let structure_len = if version >= 17 {
        Some(take_u32(&data[36..])?)
    } else {
        None
    };

    Ok((Header::new(
        magic,
        len,
        structure_offset,
        strings_offset,
        memreserve_offset,
        version,
        lowest_compatible_version,
        cpu_boot_id,
        strings_len,
        structure_len,
    ), extra_len + 28))
}

fn take_u32(data: &[u8]) -> Result<u32, TryFromSliceError> {
    Ok(u32::from_be_bytes((&data[..4]).try_into()?))
}

fn take_u64(data: &[u8]) -> Result<u64, TryFromSliceError> {
    Ok(u64::from_be_bytes((&data[..8]).try_into()?))
}

fn size_to_align_u32(offset: usize) -> usize {
    offset + (4 - (offset % 4)) % 4
}

fn take_structure_block<'a>(data: &'a [u8]) -> Result<(StructureNode<'a>, usize), RPErr<'a>> {
    let kind = take_u32(data)?;

    let (node, len) = match kind {
        0x00000001 => {
            let (node, len) = take_begin_node(&data[4..])?;
            (StructureNode::BeginNode(node), len)
        }
        0x00000002 => (StructureNode::EndNode, 0),
        0x00000003 => {
            let (prop, len) = take_property(&data[4..])?;
            (StructureNode::Property(prop), len)
        }
        0x00000004 => (StructureNode::Nop, 0),
        0x00000009 => (StructureNode::EndStructure, 0),
        _ => todo!(),
    };

    Ok((node, len + 4))
}

fn take_property<'a>(data: &'a [u8]) -> Result<(Property<'a>, usize), RPErr<'a>> {
    if data.len() < 8 {
        //needs to be at least 8 bytes (4 for len, 4 for nameoff)
        todo!();
    }
    let property_len = take_u32(data)?;
    let name_offset = take_u32(&data[4..])?;

    if data.len() < 8 + property_len as usize {
        todo!()
    }

    let property = match property_len {
        0 => None,
        len => Some(&data[8..len as usize + 8]),
    };

    let align_size = size_to_align_u32(property_len as usize);
    Ok((Property::new(property, name_offset), align_size + 8))
}

#[derive(Debug, PartialEq, Eq)]
pub struct Property<'a> {
    pub(crate) value: Option<&'a [u8]>,
    pub(crate) name_offset: u32,
}

#[derive(Debug, PartialEq, Eq)]
struct PProp<'a> {
    value: Option<&'a [u8]>,
    name: &'a str,
}



impl<'a> Property<'a> {
    fn new(value: Option<&'a [u8]>, name_offset: u32) -> Self {
        Self { value, name_offset }
    }

    pub fn resolve(self, lex: &FlattenedLex<'a>) -> Result<PProp<'a>, RPErr<'a>> {
        let name = self.name(lex)?;
        Ok(PProp {
            value: self.value,
            name,
        })
    }

    pub fn name(&self, lex: &FlattenedLex<'a>) -> Result<&'a str, RPErr<'a>> {
        let offset = match lex.ctx {
            FLCtx::Header => todo!(),
            FLCtx::Memreserve(HeaderCtx{strings_offset, ..})
                | 
            FLCtx::Structure(HeaderCtx{strings_offset, ..}, _)
            |
            FLCtx::Strings(HeaderCtx{strings_offset, ..}) => strings_offset,
        };

        let string_offset = offset + self.name_offset as usize;

        let a = take_nstr(&lex.bytes[string_offset..])?;
        Ok(a)
    }
}

enum StructureNode<'a> {
    BeginNode(BeginNode<'a>),
    EndNode,
    Property(Property<'a>),
    Nop,
    EndStructure,
}

