macro_rules! get_uc {
    ($e:expr) => {
        unsafe { &*$e.get() }
    }
}

macro_rules! get_uc_mut {
    ($e:expr) => {
        unsafe { &mut*$e.get() }
    }
}

use crate::noder::PNode;
use core::cell::UnsafeCell;
use beef::Cow;

pub enum NodeRootKind<'a> {
    Empty(UnsafeCell<Cow<'a, str>>),
    Refrence(UnsafeCell<Cow<'a, str>>),
    Path(UnsafeCell<Cow<'a, str>>),
}

impl <'a> core::fmt::Debug for NodeRootKind<'a> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Empty(..) => write!(f, "")?,
            Self::Refrence(r) => {
                let refr = get_uc!(r);
                write!(f, "&{refr}")?;
            }
            Self::Path(p) => {
                let path = get_uc!(p);
                write!(f, "&{{ {path} }}")?;
            }
        }
        Ok(())
    }
}

pub enum Path<'a, 'b> {
    Root(NodeRootKind<'a>),
    Subnode(&'b Path<'a, 'b>, UnsafeCell<Cow<'a, str>>),
}

impl <'a, 'b> core::fmt::Debug for Path<'a, 'b> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Root(k) => k.fmt(f)?,
            Self::Subnode(p, n) => {
                p.fmt(f)?;
                write!(f, "/{}", get_uc!(n))?;
            }
        }
        Ok(())
    }
}

pub struct NodePath<'a, 'b> {
    path: &'b Path<'a, 'b>,
    visited_root: bool,
}

impl <'a, 'b> NodePath<'a, 'b> where 'b: 'a {
    fn parent(&self) -> Option<Self> {
        match self.path {
            root @ Path::Root(kind) => match kind {
                NodeRootKind::Empty(..) => None,
                _ if self.visited_root => None,
                _ => {
                    Some(NodePath{ path: root, visited_root: true })
                }
            }
            Path::Subnode(Path::Root(NodeRootKind::Empty(..)), _) => None,
            Path::Subnode(path, _) => Some(NodePath { path, visited_root: false }),
        }
    }

    fn node_name(&self) -> &'a str {
        match self.path {
            Path::Subnode(_, p) => get_uc!(p),
            Path::Root(kind) => match kind {
                NodeRootKind::Refrence(r) => get_uc!(r),
                NodeRootKind::Path(p) => get_uc!(p),
                _ => ""
            }
        }
    }

    pub(crate) fn new(path: &'b Path<'a, 'b>) -> Self {
        Self {
            path,
            visited_root: false,
        }
    }
}

pub(crate) trait IntoNodePath<'a, 'b> {
    type Output;
    type OutputMut;

    fn search(&self, tree: &'b PNode<'a, 'b>) -> Self::Output;
    fn search_mut(&self, tree: &'b mut PNode<'a, 'b>) -> Self::OutputMut;
}

impl <'a, 'b> IntoNodePath<'a, 'b> for NodePath<'a, 'b> where 'b: 'a {
    type Output = &'b PNode<'a, 'b>;
    type OutputMut = &'b mut PNode<'a, 'b>;

    fn search(&self, tree: &'b PNode<'a, 'b>) -> Self::Output {
        let node = if let Some(parent) = self.parent() {
            parent.search(tree)
        } else {
            tree
        };

        node.subnode(self.node_name()).unwrap()
    }

    fn search_mut(&self, tree: &'b mut PNode<'a, 'b>) -> Self::OutputMut {
        let node = if let Some(parent) = self.parent() {
            parent.search_mut(tree)
        } else {
            tree
        };

        node.subnode_mut(self.node_name()).unwrap()
    }
}

//TODO: implementaitons for &str 
impl <'a, 'b> IntoNodePath<'a, 'b> for &'a str where 'a: 'b {
    type Output = Option<&'b PNode<'a, 'b>>;
    type OutputMut = Option<&'b mut PNode<'a, 'b>>;

    fn search(&self, tree: &'b PNode<'a, 'b>) -> Self::Output {
        todo!()
    }
    fn search_mut(&self, tree: &'b mut PNode<'a, 'b>) -> Self::OutputMut {
        todo!()
    }
}

