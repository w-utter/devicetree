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

use crate::noder::{PropertyValues, PPropValue, MultiProperty};

#[derive(Debug)]
pub enum LabelReference<'a, 'b> {
    //TODO: replace node and property with LabelRef's
    Node(PNodeReference<'a, 'b>),
    Property(PPropReference<'a, 'b>),
    PropertyValue(PPropValueReference<'a, 'b>),
}

use paste::paste;

macro_rules! get_ref_impl {
    ($($kind:ident => $ret:ty),*$(,)?) => {
        paste! {
            $(
                #[derive(Debug)]
                pub struct $kind;

                impl <'a, 'b> GetReference<PropertyValues<'a, 'b>> for $kind {
                    type Target = $ret;
                    fn get<'c>(refr: &'c PropertyValues<'a, 'b>, idx: usize) -> &'c Self::Target {
                        match refr {
                            PropertyValues::Single(PPropValue::$kind(r)) => r,
                            PropertyValues::Multi(m) => {
                                match m {
                                    MultiProperty::[<$kind Array>](arr) => arr.get(idx).unwrap(),
                                    _ => unreachable!(),
                                }
                            }
                            PropertyValues::Mixed(m) => {
                                match m.get(idx).unwrap() {
                                    PPropValue::$kind(r) => r,
                                    _ => unreachable!()
                                }
                            }
                            _ => unreachable!(),
                        }
                    }

                    fn get_mut<'c>(refr: &'c mut PropertyValues<'a, 'b>, idx: usize) -> &'c mut Self::Target {
                        match refr {
                            PropertyValues::Single(PPropValue::$kind(r)) => r,
                            PropertyValues::Multi(m) => {
                                match m {
                                    MultiProperty::[<$kind Array>](arr) => arr.get_mut(idx).unwrap(),
                                    _ => unreachable!(),
                                }
                            }
                            PropertyValues::Mixed(m) => {
                                match m.get_mut(idx).unwrap() {
                                    PPropValue::$kind(r) => r,
                                    _ => unreachable!()
                                }
                            }
                            _ => unreachable!(),
                        }
                    }
                }
             )*

            #[derive(Debug)]
            pub enum PPropValueReference<'a, 'b> {
                $(
                    $kind(LabelRef<'b, $kind, PropertyValues<'a, 'b>>),

                 )*
                Byte(PByte<'a, 'b>),
                InlineNum(InlineNumber<'a, 'b>),
                PHandle(PHandleRef<'a, 'b>),
                Empty,
            }
        }
    }
}

use beef::Cow;

use crate::noder::*;

get_ref_impl! {
    Bytes => Vec<u8>,
    String => Cow<'a, str>,
    Reference => PReference<'a>,
    NodePath => PNodePath<'a>,
    PHandleArray => (PPHandle<'a>, Vec<ExprOrU32<'b>>),
    PHandles => Vec<PPHandle<'a>>,
    U32 => ExprOrU32<'b>,
    U64 => ExprsOrU64<'b>,
    IntArray => Vec<ExprOrU32<'b>>,
}

use core::cell::UnsafeCell;


pub trait GetReference<S> {
    type Target;
    fn get(refr: &S, idx: usize) -> &Self::Target;
    fn get_mut(refr: &mut S, idx: usize) -> &mut Self::Target;
}

pub struct LabelRef<'b, K: GetReference<S>, S> {
    pub(crate) refr: &'b UnsafeCell<S>,
    pub(crate) idx: usize,
    _t: core::marker::PhantomData<K>,
}

impl <'b, S, K: GetReference<S>> LabelRef<'b, K, S> {
    pub fn get(&self) -> &K::Target {
        K::get(get_uc!(self.refr), self.idx)
    }

    pub fn get_mut(&self) -> &mut K::Target {
        K::get_mut(get_uc_mut!(self.refr), self.idx)
    }
    pub(crate) fn new(refr: &'b UnsafeCell<S>, idx: usize) -> Self {
        Self {
            refr,
            idx,
            _t: core::marker::PhantomData,
        }
    }
}

impl <'b, S, T: GetReference<S>> core::fmt::Debug for LabelRef<'b, T, S> where <T as GetReference<S>>::Target: core::fmt::Debug {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.get().fmt(f)
    }
}

pub struct PByte<'a, 'b> {
   pub(crate) refr: &'b core::cell::UnsafeCell<PropertyValues<'a, 'b>>,
   pub(crate) pvidx: usize,
   pub(crate) bidx: usize,
}

impl <'a, 'b> core::fmt::Debug for PByte<'a, 'b> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let refr = self.get();
        write!(f, "{refr:?}")?;
        Ok(())
    }
}

impl <'a, 'b> PByte<'a, 'b> {
    pub(crate) fn new(refr: &'b core::cell::UnsafeCell<PropertyValues<'a, 'b>>, pvidx: usize, bidx: usize) -> Self {
        Self {
            refr,
            pvidx,
            bidx,
        }
    }

    pub fn get(&self) -> &u8 {
        match get_uc!(self.refr) {
            PropertyValues::Single(PPropValue::Bytes(r)) => r.get(self.bidx).unwrap(),
            PropertyValues::Multi(m) => {
                match m {
                    MultiProperty::BytesArray(arr) => arr.get(self.pvidx).unwrap().get(self.bidx).unwrap(),
                    _ => unreachable!(),
                }
            }
            PropertyValues::Mixed(m) => {
                match m.get(self.pvidx).unwrap() {
                    PPropValue::Bytes(r) => r.get(self.bidx).unwrap(),
                    _ => unreachable!()
                }
            }
            _ => unreachable!(),
        }
    }

    pub fn get_mut(&mut self) -> &mut u8 {
        match get_uc_mut!(self.refr) {
            PropertyValues::Single(PPropValue::Bytes(r)) => r.get_mut(self.bidx).unwrap(),
            PropertyValues::Multi(m) => {
                match m {
                    MultiProperty::BytesArray(arr) => arr.get_mut(self.pvidx).unwrap().get_mut(self.bidx).unwrap(),
                    _ => unreachable!(),
                }
            }
            PropertyValues::Mixed(m) => {
                match m.get_mut(self.pvidx).unwrap() {
                    PPropValue::Bytes(r) => r.get_mut(self.bidx).unwrap(),
                    _ => unreachable!()
                }
            }
            _ => unreachable!(),
        }
    }
}

pub struct PHandleRef<'a, 'b> {
   pub(crate) refr: &'b core::cell::UnsafeCell<PropertyValues<'a, 'b>>,
   pub(crate) pvidx: usize,
   pub(crate) nidx: usize,
}

impl <'a, 'b> core::fmt::Debug for PHandleRef<'a, 'b> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let refr = self.get();
        write!(f, "{refr:?}")?;
        Ok(())
    }
}


impl <'a, 'b> PHandleRef<'a, 'b> {
    pub(crate) fn new(refr: &'b core::cell::UnsafeCell<PropertyValues<'a, 'b>>, pvidx: usize, nidx: usize) -> Self {
        Self {
            refr,
            pvidx,
            nidx,
        }
    }

    pub fn get(&self) -> &PPHandle<'a> {
        match get_uc!(self.refr) {
            PropertyValues::Single(s) => match s {
                PPropValue::PHandle(p) => {
                    if self.nidx != 0 {
                        todo!()
                    }

                    p
                }
                PPropValue::PHandles(arr) => arr.get(self.nidx).unwrap(),
                PPropValue::PHandleArray((p, _)) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    p
                }
                _ => unreachable!(),
            }
            PropertyValues::Multi(m) => match m {
                MultiProperty::PHandleArray(arr) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    arr.get(self.pvidx).unwrap()
                }
                MultiProperty::PHandlesArray(arr) => arr.get(self.pvidx).unwrap().get(self.nidx).unwrap(),
                MultiProperty::PHandleArrayArray(arr) => {
                    let (p, _) = arr.get(self.pvidx).unwrap();

                    if self.nidx != 0 {
                        todo!()
                    }
                    p
                }
                _ => unreachable!(),
            }
            PropertyValues::Mixed(m) => match m.get(self.pvidx).unwrap() {
                PPropValue::PHandle(p) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    p
                }
                PPropValue::PHandles(arr) => arr.get(self.nidx).unwrap(),
                PPropValue::PHandleArray((p, _)) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    p
                }
                _ => todo!(),
            }
            _ => unreachable!(),
        }
    }

    pub fn get_mut(&mut self) -> &mut PPHandle<'a> {
        match get_uc_mut!(self.refr) {
            PropertyValues::Single(s) => match s {
                PPropValue::PHandle(p) => {
                    if self.nidx != 0 {
                        todo!()
                    }

                    p
                }
                PPropValue::PHandles(arr) => arr.get_mut(self.nidx).unwrap(),
                PPropValue::PHandleArray((p, _)) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    p
                }
                _ => unreachable!(),
            }
            PropertyValues::Multi(m) => match m {
                MultiProperty::PHandleArray(arr) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    arr.get_mut(self.pvidx).unwrap()
                }
                MultiProperty::PHandlesArray(arr) => arr.get_mut(self.pvidx).unwrap().get_mut(self.nidx).unwrap(),
                MultiProperty::PHandleArrayArray(arr) => {
                    let (p, _) = arr.get_mut(self.pvidx).unwrap();

                    if self.nidx != 0 {
                        todo!()
                    }
                    p
                }
                _ => unreachable!(),
            }
            PropertyValues::Mixed(m) => match m.get_mut(self.pvidx).unwrap() {
                PPropValue::PHandle(p) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    p
                }
                PPropValue::PHandles(arr) => arr.get_mut(self.nidx).unwrap(),
                PPropValue::PHandleArray((p, _)) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    p
                }
                _ => todo!(),
            }
            _ => unreachable!(),
        }
    }
}


pub struct InlineNumber<'a, 'b> {
   pub(crate) refr: &'b core::cell::UnsafeCell<PropertyValues<'a, 'b>>,
   pub(crate) pvidx: usize,
   pub(crate) nidx: usize,
}

impl <'a, 'b> core::fmt::Debug for InlineNumber<'a, 'b> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let refr = self.get();
        write!(f, "{refr:?}")?;
        Ok(())
    }
}


//this will always be a U32OrExpr.
impl <'a, 'b> InlineNumber<'a, 'b> {
    pub(crate) fn new(refr: &'b core::cell::UnsafeCell<PropertyValues<'a, 'b>>, pvidx: usize, nidx: usize) -> Self {
        Self {
            refr,
            pvidx,
            nidx,
        }
    }

    pub fn get(&self) -> &ExprOrU32<'b> {
        match get_uc!(self.refr) {
            PropertyValues::Single(s) => match s {
                PPropValue::U32(a) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    a
                }
                PPropValue::U64(ExprsOrU64 { inner: (f, s)}) => {
                    match self.nidx {
                        0 => f,
                        1 => s,
                        _ => todo!(),
                    }
                }
                PPropValue::IntArray(arr) => arr.get(self.nidx).unwrap(),
                PPropValue::PHandleArray((_, arr)) => arr.get(self.nidx).unwrap(),
                _ => unreachable!(),
            }
            PropertyValues::Multi(m) => {
                match m {
                    MultiProperty::U32Array(arr) => {
                        let u = arr.get(self.pvidx).unwrap();
                        if self.nidx != 0 {
                            todo!()
                        }
                        u
                    }
                    MultiProperty::U64Array(arr) => {
                        let ExprsOrU64 { inner: (f, s)} = arr.get(self.pvidx).unwrap();

                        match self.nidx {
                            0 => f,
                            1 => s,
                            _ => todo!(),
                        }
                    }
                    MultiProperty::IntArrayArray(arr) => arr.get(self.pvidx).unwrap().get(self.nidx).unwrap(),
                    MultiProperty::PHandleArrayArray(arr) => {
                        let (_, vals) = arr.get(self.pvidx).unwrap();
                        vals.get(self.nidx).unwrap()
                    }
                    _ => unreachable!(),
                }
            }
            PropertyValues::Mixed(m) => {
                match m.get(self.pvidx).unwrap() {
                    PPropValue::U32(u) => {
                        if self.nidx != 0 {
                            todo!()
                        }
                        u
                    }
                    PPropValue::U64 (ExprsOrU64 { inner: (f, s)}) => {
                        match self.nidx {
                            0 => f,
                            1 => s,
                            _ => todo!(),
                        }
                    }
                    PPropValue::IntArray(arr) => arr.get(self.nidx).unwrap(),
                    PPropValue::PHandleArray((_, arr)) => arr.get(self.nidx).unwrap(),
                    _ => unreachable!()
                }
            }
            _ => unreachable!(),
        }
    }

    pub fn get_mut(&mut self) -> &mut ExprOrU32<'b> {
        match get_uc_mut!(self.refr) {
            PropertyValues::Single(s) => match s {
                PPropValue::U32(a) => {
                    if self.nidx != 0 {
                        todo!()
                    }
                    a
                }
                PPropValue::U64(ExprsOrU64 { inner: (f, s)}) => {
                    match self.nidx {
                        0 => f,
                        1 => s,
                        _ => todo!(),
                    }
                }
                PPropValue::IntArray(arr) => arr.get_mut(self.nidx).unwrap(),
                PPropValue::PHandleArray((_, arr)) => arr.get_mut(self.nidx).unwrap(),
                _ => unreachable!(),
            }
            PropertyValues::Multi(m) => {
                match m {
                    MultiProperty::U32Array(arr) => {
                        let u = arr.get_mut(self.pvidx).unwrap();
                        if self.nidx != 0 {
                            todo!()
                        }
                        u
                    }
                    MultiProperty::U64Array(arr) => {
                        let ExprsOrU64 { inner: (f, s)} = arr.get_mut(self.pvidx).unwrap();

                        match self.nidx {
                            0 => f,
                            1 => s,
                            _ => todo!(),
                        }
                    }
                    MultiProperty::IntArrayArray(arr) => arr.get_mut(self.pvidx).unwrap().get_mut(self.nidx).unwrap(),
                    MultiProperty::PHandleArrayArray(arr) => {
                        let (_, vals) = arr.get_mut(self.pvidx).unwrap();
                        vals.get_mut(self.nidx).unwrap()
                    }
                    _ => unreachable!(),
                }
            }
            PropertyValues::Mixed(m) => {
                match m.get_mut(self.pvidx).unwrap() {
                    PPropValue::U32(u) => {
                        if self.nidx != 0 {
                            todo!()
                        }
                        u
                    }
                    PPropValue::U64 (ExprsOrU64 { inner: (f, s)}) => {
                        match self.nidx {
                            0 => f,
                            1 => s,
                            _ => todo!(),
                        }
                    }
                    PPropValue::IntArray(arr) => arr.get_mut(self.nidx).unwrap(),
                    PPropValue::PHandleArray((_, arr)) => arr.get_mut(self.nidx).unwrap(),
                    _ => unreachable!()
                }
            }
            _ => unreachable!(),
        }
    }
}


//TODO: implement these using GetReference

pub struct PNodeReference<'a, 'b> {
    references: &'b UnsafeCell<Vec<PNode<'a, 'b>>>,
    index: usize,
}

impl <'a, 'b> core::fmt::Debug for PNodeReference<'a, 'b> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let refr = get_uc!(self.references).get(self.index).unwrap();
        write!(f, "{refr:?}")?;
        Ok(())
    }
}

impl <'a, 'b> PNodeReference<'a, 'b> {
    pub(crate) fn new( references: &'b UnsafeCell<Vec<PNode<'a, 'b>>>, index: usize,) -> Self {
        Self {
            references,
            index
        }
    }
}

pub struct PPropReference<'a, 'b> {
    references: &'b UnsafeCell<Vec<PProp<'a, 'b>>>,
    index: usize,
}

impl <'a, 'b> core::fmt::Debug for PPropReference<'a, 'b> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let refr = get_uc!(self.references).get(self.index).unwrap();
        write!(f, "{refr:?}")?;
        Ok(())
    }
}

impl <'a, 'b> PPropReference<'a, 'b> {
    pub(crate) fn new( references: &'b UnsafeCell<Vec<PProp<'a, 'b>>>, index: usize,) -> Self {
        Self {
            references,
            index
        }
    }
}
