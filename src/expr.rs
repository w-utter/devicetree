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

use core::cmp::{PartialEq, Eq};
use core::fmt::{Debug, Formatter, Result};

use core::cell::UnsafeCell;
#[derive(PartialEq, Eq)]
pub enum Expr<'b> {
    Num(u32),
    Unary(UnaryExpr<'b>),
    Binary(BinaryExpr<'b>),
    Ternary(TernaryExpr<'b>),
}

struct DebugExpr<'b, 'c> {
    expr: &'c Expr<'b>,
}

pub struct UnaryExpr<'b> {
    pub(crate) op: UnOp,
    pub(crate) e: &'b UnsafeCell<Expr<'b>>,
}

impl <'b> UnaryExpr<'b> {
    pub(crate) fn new(op: UnOp, e: &'b UnsafeCell<Expr<'b>>) -> Self {
        Self {
            op,
            e
        }
    }

    pub fn eval(&self) -> u32 {
        self.op.apply(self.ap().eval())
    }

    pub fn op(&self) -> &UnOp {
        &self.op
    }

    pub fn op_mut(&mut self) -> &mut UnOp {
        &mut self.op
    }

    pub fn ap(&self) -> &Expr<'b> {
        get_uc!(self.e)
    }

    pub fn ap_mut(&mut self) -> &mut Expr<'b> {
        get_uc_mut!(self.e)
    }

    pub fn precedence(&self) -> u8 {
        self.op.precedence()
    }
}

impl <'b> PartialEq for UnaryExpr<'b> {
    fn eq(&self, rhs: &Self) -> bool {
        self.op == rhs.op && self.ap() == rhs.ap()
    }
}

impl <'b> Eq for UnaryExpr<'b> {}

impl <'b, 'c> Debug for UnaryExpr<'b> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.op.as_str())?;

        let expr = self.ap();

        let needs_paren = !matches!(expr, Expr::Num(_));

        if needs_paren {
            write!(f, "(")?;
        }

        DebugExpr {
            expr,
        }.fmt(f)?;

        if !needs_paren {
            write!(f, ")")?;
        }
        Ok(())
    }
}

pub struct BinaryExpr<'b> {
    pub(crate) lhs: &'b UnsafeCell<Expr<'b>>, 
    pub(crate) op: BinOp, 
    pub(crate) rhs: &'b UnsafeCell<Expr<'b>>
}

impl <'b> BinaryExpr<'b> {
    pub(crate) fn new(lhs: &'b UnsafeCell<Expr<'b>>, op: BinOp, rhs: &'b UnsafeCell<Expr<'b>>) -> Self {
        Self {
            lhs,
            op,
            rhs,
        }
    }

    pub fn lhs(&self) -> &Expr<'b> {
        get_uc!(self.lhs)
    }

    pub fn lhs_mut(&mut self) -> &mut Expr<'b> {
        get_uc_mut!(self.lhs)
    }

    pub fn rhs(&self) -> &Expr<'b> {
        get_uc!(self.rhs)
    }

    pub fn rhs_mut(&mut self) -> &mut Expr<'b> {
        get_uc_mut!(self.rhs)
    }

    pub fn op(&self) -> &BinOp {
        &self.op
    }

    pub fn op_mut(&mut self) -> &mut BinOp {
        &mut self.op
    }

    pub fn eval(&self) -> u32 {
        self.op.apply(self.lhs().eval(), self.rhs().eval())
    }

    pub fn precedence(&self) -> u8 {
        self.op.precedence()
    }
}

impl <'b> PartialEq for BinaryExpr<'b> {
    fn eq(&self, rhs: &Self) -> bool {
        self.lhs() == rhs.lhs() && self.op == rhs.op && self.rhs() == rhs.rhs()
    }
}
impl <'b> Eq for BinaryExpr<'b> {}

impl <'b> Debug for BinaryExpr<'b> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "(")?;
        DebugExpr {
            expr: self.lhs(),
        }.fmt(f)?;

        write!(f, " {} ", self.op.as_str())?;

        DebugExpr {
            expr: self.rhs(),
        }.fmt(f)?;
        write!(f, ")")?;
        Ok(())
    }
}

pub struct TernaryExpr<'b> {
    pub(crate) condition: &'b UnsafeCell<Expr<'b>>,
    pub(crate) if_true: &'b UnsafeCell<Expr<'b>>,
    pub(crate) if_false: &'b UnsafeCell<Expr<'b>>,
}

impl <'b> TernaryExpr<'b> {
    pub(crate) fn new( condition: &'b UnsafeCell<Expr<'b>>, if_true: &'b UnsafeCell<Expr<'b>>, if_false: &'b UnsafeCell<Expr<'b>>,) -> Self {
        Self {
            condition,
            if_true,
            if_false,
        }
    }

    pub fn condition(&self) -> &Expr<'b> {
        get_uc!(self.condition)
    }

    pub fn condition_mut(&mut self) -> &mut Expr<'b> {
        get_uc_mut!(self.condition)
    }

    pub fn if_true(&self) -> &Expr<'b> {
        get_uc!(self.if_true)
    }

    pub fn if_true_mut(&mut self) -> &mut Expr<'b> {
        get_uc_mut!(self.if_true)
    }

    pub fn if_false(&self) -> &Expr<'b> {
        get_uc!(self.if_false)
    }

    pub fn if_false_mut(&mut self) -> &mut Expr<'b> {
        get_uc_mut!(self.if_false)
    }

    pub fn eval(&self) -> u32 {
        if self.condition().eval() > 0 {
            self.if_true().eval()
        } else {
            self.if_false().eval()
        }
    }

    pub fn precedence(&self) -> u8 {
        Operand::Condition.precedence()
    }
}

impl <'b> PartialEq for TernaryExpr<'b> {
    fn eq(&self, rhs: &Self) -> bool {
        self.condition() == rhs.condition() && self.if_true() == rhs.if_true() && self.if_false() == rhs.if_false()
    }
}

impl <'b> Eq for TernaryExpr<'b> {}

impl <'b> Debug for TernaryExpr<'b> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut expr = self.condition();
        let mut needs_paren = !matches!(expr, Expr::Num(_) | Expr::Binary(..));

        if needs_paren {
            write!(f, "(")?;
        }

        DebugExpr {
            expr,
        }.fmt(f)?;

        if needs_paren {
            write!(f, ")")?;
        }

        write!(f, " ? ")?;

        expr = self.if_true();
        needs_paren = !matches!(expr, Expr::Num(_) | Expr::Binary(..));

        if needs_paren {
            write!(f, "(")?;
        }

        DebugExpr {
            expr,
        }.fmt(f)?;

        if needs_paren {
            write!(f, ")")?;
        }

        write!(f, " : ")?;

        expr = self.if_false();
        needs_paren = !matches!(expr, Expr::Num(_) | Expr::Binary(..));

        if needs_paren {
            write!(f, "(")?;
        }

        DebugExpr {
            expr,
        }.fmt(f)?;

        if needs_paren {
            write!(f, ")")?;
        }

        Ok(())
    }
}

impl <'b, 'c> Debug for DebugExpr<'b, 'c> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self.expr {
            Expr::Num(n) => write!(f, "{n}")?,
            Expr::Unary(u) => u.fmt(f)?,
            Expr::Binary(b) => b.fmt(f)?,
            Expr::Ternary(t) => t.fmt(f)?,
        }
        Ok(())
    }
}

impl <'b> core::fmt::Debug for Expr<'b> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        //FIXME: add feature flag for more detailed debug info
        //
        //to better understand how exprs are, wrap everything in parenthesis 

        DebugExpr {
            expr: self,
        }.fmt(f)?;

        Ok(())
    }
}

impl <'b> Expr<'b> {
    pub fn eval(&self) -> u32 {
        match self {
            Self::Num(n) => *n,
            Self::Binary(b) => b.eval(),
            Self::Unary(u) => u.eval(),
            Self::Ternary(t) => t.eval(),
        }
    }

    pub fn precedence(&self) -> u8 {
        match self {
            Self::Num(..) => 0,
            Self::Unary(u) => u.precedence(),
            Self::Binary(b) => b.precedence(),
            Self::Ternary(t) => t.precedence(),
        }
    }
}


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum UnOp {
    //bitwise ops
    BWNot,
    //logical ops
    Not,
    // negative
    Neg,
}

use crate::token::Operand;
impl UnOp {
    pub fn as_op(&self) -> Operand {
        match self {
            Self::BWNot => Operand::BWNot,
            Self::Not => Operand::Not,
            Self::Neg => Operand::Sub,
        }
    }

    pub fn as_str(&self) -> &'static str {
        self.as_op().as_str()
    }

    pub fn apply(&self, s: u32) -> u32 {
        match self {
            Self::BWNot => !s,
            Self::Not => u32::from(!(s > 0)),
            Self::Neg => todo!(),
        }
    }

    pub fn precedence(&self) -> u8 {
        self.as_op().precedence()
    }
}


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum BinOp {
    //arithmetic ops
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    //bitwise ops
    BWAnd,
    BWOr,
    Xor,
    Shl,
    Shr,
    //logical ops
    And,
    Or,
    //relational ops
    Lt,
    Gt,
    Lte,
    Gte,
    Eq,
    Ne,
}

impl BinOp {
    pub fn as_op(&self) -> Operand {
        match self {
            Self::Add => Operand::Add,
            Self::Sub => Operand::Sub,
            Self::Mul => Operand::Mul,
            Self::Div => Operand::Div,
            Self::Mod => Operand::Mod,
            Self::BWAnd => Operand::BWAnd,
            Self::BWOr => Operand::BWOr,
            Self::Xor => Operand::Xor,
            Self::Shl => Operand::Shl,
            Self::Shr => Operand::Shr,
            Self::And => Operand::And,
            Self::Or => Operand::Or,
            Self::Lt => Operand::Lt,
            Self::Lte => Operand::Lte,
            Self::Gt => Operand::Gt,
            Self::Gte => Operand::Gte,
            Self::Eq => Operand::Eq,
            Self::Ne => Operand::Ne,
        }
    }

    pub fn as_str(&self) -> &'static str {
        self.as_op().as_str()
    }

    pub fn apply(&self, lhs: u32, rhs: u32) -> u32 {
        match self {
            Self::Add => lhs + rhs,
            Self::Sub => lhs - rhs,
            Self::Mul => lhs * rhs,
            Self::Div => lhs / rhs,
            Self::Mod => lhs % rhs,
            Self::BWAnd => lhs & rhs,
            Self::BWOr => lhs | rhs,
            Self::Xor => lhs ^ rhs,
            Self::Shl => lhs << rhs,
            Self::Shr => lhs >> rhs,
            Self::And => u32::from(lhs > 0 && rhs > 0),
            Self::Or => u32::from(lhs > 0 && rhs > 0),
            Self::Lt => u32::from(lhs < rhs),
            Self::Lte => u32::from(lhs <= rhs),
            Self::Gt => u32::from(lhs > rhs),
            Self::Gte => u32::from(lhs >= rhs),
            Self::Eq => u32::from(lhs == rhs),
            Self::Ne => u32::from(lhs != rhs),
        }
    }

    pub fn precedence(&self) -> u8 {
        self.as_op().precedence()
    }
}
