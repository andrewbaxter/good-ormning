#[cfg(feature = "chrono")]
use chrono::{
    DateTime,
    FixedOffset,
    Utc,
};
use crate::{
    sqlite::{
        types::{
            Type,
            to_rust_types,
            unify_types,
            SimpleSimpleType,
            SimpleType,
        },
        query::utils::{
            SqliteQueryCtx,
            QueryBody,
        },
        schema::{
            field::FieldRef,
            table::TableRef,
        },
    },
    utils::{
        Tokens,
        sanitize_ident,
        Errs,
    },
};
#[cfg(feature = "jiff")]
use jiff::Timestamp;
use {
    quote::{
        ToTokens,
        format_ident,
        quote,
    },
    serde::{
        Deserialize,
        Serialize,
    },
    std::{
        collections::HashMap,
        fmt::Display,
        rc::Rc,
    },
    super::select::{
        Order,
        Select,
    },
    syn::Path,
};

macro_rules! empty_type{
    ($out: expr, $t: expr) => {
        (ExprType(vec![(Binding::empty(), Type {
            type_: SimpleType {
                type_: $t,
                custom: None,
            },
            opt: false,
            arr: false,
        })]), $out)
    };
}

trait FlatWithIndex<T>: Iterator<Item = T> {
    fn flat_with_index<
        R: Iterator,
        F: FnMut(usize, T) -> R,
    >(self, f: F) -> std::iter::Flatten<WithIndex<Self, F, T, R>>
    where
        Self: Sized;
}

impl<I: Iterator<Item = T>, T> FlatWithIndex<T> for I {
    fn flat_with_index<
        R: Iterator,
        F: FnMut(usize, T) -> R,
    >(self, f: F) -> std::iter::Flatten<WithIndex<Self, F, T, R>>
    where
        Self: Sized {
        return WithIndex {
            iter: self,
            f: f,
            i: 0,
            _phantom: std::marker::PhantomData,
        }.flatten();
    }
}

#[derive(Clone, Hash, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Binding {
    pub id: String,
    pub table_id: String,
}

impl Binding {
    pub fn empty() -> Self {
        return Binding {
            table_id: "".into(),
            id: "".into(),
        };
    }

    pub fn field(f: &FieldRef) -> Self {
        return Binding {
            table_id: f.table_id.clone(),
            id: f.field_id.clone(),
        };
    }

    pub fn local(name: String) -> Self {
        return Binding {
            table_id: "".into(),
            id: name,
        };
    }

    pub fn with_alias(&self, s: &str) -> Binding {
        return Binding {
            table_id: s.into(),
            id: self.id.clone(),
        };
    }
}

impl Display for Binding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.table_id.is_empty() {
            return Display::fmt(&self.id, f);
        } else {
            return Display::fmt(&format!("{}.{}", self.table_id, self.id), f);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExprParent {
    Other,
    Comparison,
    InList,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum BinOp {
    And,
    BitwiseAnd,
    BitwiseOr,
    BitwiseShiftLeft,
    BitwiseShiftRight,
    BitwiseXor,
    Divide,
    Equals,
    Glob,
    GreaterThan,
    GreaterThanEqualTo,
    In,
    Is,
    IsDistinctFrom,
    IsNot,
    IsNotDistinctFrom,
    LessThan,
    LessThanEqualTo,
    Like,
    Match,
    Minus,
    Mod,
    Multiply,
    NotEquals,
    NotIn,
    Or,
    Plus,
    Regexp,
    StringConcat,
}

pub fn is_sql_literal(e: &Expr) -> bool {
    return match e {
        Expr::LitAnyFloat(_) |
        Expr::LitAnyInt(_) |
        Expr::LitAuto(_) |
        Expr::LitBool(_) |
        Expr::LitBytes(_) |
        Expr::LitF32(_) |
        Expr::LitF64(_) |
        Expr::LitI16(_) |
        Expr::LitI32(_) |
        Expr::LitI64(_) |
        Expr::LitNull(_) |
        Expr::LitString(_) |
        Expr::LitU32(_) => true,
        #[cfg(feature = "chrono")]
        Expr::LitFixedOffsetTimeChrono(_) => true,
        #[cfg(feature = "chrono")]
        Expr::LitUtcTimeMsChrono(_) => true,
        #[cfg(feature = "jiff")]
        Expr::LitUtcTimeMsJiff(_) => true,
        #[cfg(feature = "chrono")]
        Expr::LitUtcTimeSChrono(_) => true,
        #[cfg(feature = "jiff")]
        Expr::LitUtcTimeSJiff(_) => true,
        Expr::LitArray(elements) => elements.iter().all(is_sql_literal),
        Expr::Paren(e) => is_sql_literal(e),
        Expr::PrefixOp { op: PrefixOp::Minus, right } => is_sql_literal(right),
        _ => false,
    };
}

pub fn check_assignable(
    errs: &mut Errs,
    path: &rpds::Vector<String>,
    left: &Type,
    right: &ExprType,
    source: Option<&Expr>,
) {
    let Some(right) = right.assert_scalar(errs, path) else {
        return;
    };
    check_general_same_type_assignable(errs, path, left, &right, source.is_some_and(is_sql_literal));
}

pub fn check_bool(ctx: &mut SqliteQueryCtx, path: &rpds::Vector<String>, t: &ExprType) {
    check_general_same(ctx, path, t, &ExprType(vec![(Binding::empty(), Type {
        type_: SimpleType {
            type_: SimpleSimpleType::Bool,
            custom: None,
        },
        opt: false,
        arr: false,
    })]));
}

pub fn check_general_same(
    ctx: &mut SqliteQueryCtx,
    path: &rpds::Vector<String>,
    left: &ExprType,
    right: &ExprType,
) -> ExprType {
    if left.0.len() != right.0.len() {
        ctx
            .errs
            .err(
                path,
                format!(
                    "Operator arms record type lengths don't match: left has {} fields and right has {}",
                    left.0.len(),
                    right.0.len()
                ),
            );
        return left.clone();
    } else if left.0.len() == 1 && right.0.len() == 1 {
        return ExprType(
            vec![(left.0[0].0.clone(), check_general_same_type(ctx, path, &left.0[0].1, &right.0[0].1))],
        );
    } else {
        let mut out = vec![];
        for (i, (left, right)) in left.0.iter().zip(right.0.iter()).enumerate() {
            out.push(
                (
                    left.0.clone(),
                    check_general_same_type(ctx, &path.push_back(format!("Record pair {}", i)), &left.1, &right.1),
                ),
            );
        }
        return ExprType(out);
    }
}

pub fn check_general_same_type(
    ctx: &mut SqliteQueryCtx,
    path: &rpds::Vector<String>,
    left: &Type,
    right: &Type,
) -> Type {
    let Some(unified) = unify_types(&left.type_.type_, &right.type_.type_) else {
        ctx
            .errs
            .err(
                path,
                format!(
                    "Operator arms types don't match: left has type {:?} and right has {:?}",
                    left.type_.type_,
                    right.type_.type_
                ),
            );
        return left.clone();
    };
    if let (Some(l), Some(r)) = (&left.type_.custom, &right.type_.custom) {
        if l != r {
            ctx
                .errs
                .err(
                    path,
                    format!("Operator arms custom types don't match: left has type {} and right has {}", l, r),
                );
        }
    }
    if left.arr != right.arr {
        ctx
            .errs
            .err(
                path,
                format!("Operator arms types don't match: left is {}an array and right is {}an array", if left.arr {
                    ""
                } else {
                    "not "
                }, if right.arr {
                    ""
                } else {
                    "not "
                }),
            );
    }
    let mut out = if unified == left.type_.type_ {
        left.clone()
    } else {
        right.clone()
    };
    if out.type_.custom.is_none() {
        out.type_.custom = left.type_.custom.clone().or_else(|| right.type_.custom.clone());
    }
    out.opt = left.opt || right.opt;
    return out;
}

pub fn check_general_same_type_assignable(
    errs: &mut Errs,
    path: &rpds::Vector<String>,
    left: &Type,
    right: &Type,
    literal: bool,
) {
    if unify_types(&left.type_.type_, &right.type_.type_).is_none() {
        errs.err(
            path,
            format!("Expression has type {:?} which is not assignable to {:?}", right.type_.type_, left.type_.type_),
        );
    }
    if left.type_.custom != right.type_.custom && right.type_.type_ != SimpleSimpleType::AnyNull &&
        !(literal && right.type_.custom.is_none()) {
        errs.err(
            path,
            format!(
                "Expression has custom type {:?} which is not assignable to custom type {:?}",
                right.type_.custom,
                left.type_.custom
            ),
        );
    }
    if left.arr != right.arr && right.type_.type_ != SimpleSimpleType::AnyNull {
        errs.err(path, format!("Expression is {}an array but destination is {}an array", if right.arr {
            ""
        } else {
            "not "
        }, if left.arr {
            ""
        } else {
            "not "
        }));
    }
    if !left.opt && right.opt {
        errs.err(path, "Expression is optional but destination is not".to_string());
    }
}

pub fn check_same(errs: &mut Errs, path: &rpds::Vector<String>, left: &ExprType, right: &ExprType) -> Option<Type> {
    let left = left.assert_scalar(errs, &path.push_back("Left".into()))?;
    let right = right.assert_scalar(errs, &path.push_back("Right".into()))?;
    return Some(
        check_general_same_type(&mut SqliteQueryCtx::new(errs.clone(), HashMap::new()), path, &left, &right),
    );
}

#[allow(clippy::type_complexity)]
pub struct ComputeType(pub Rc<dyn Fn(&mut SqliteQueryCtx, &rpds::Vector<String>, &[ExprType]) -> ExprType>);

impl Clone for ComputeType {
    fn clone(&self) -> Self {
        return ComputeType(self.0.clone());
    }
}

impl std::fmt::Debug for ComputeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f.write_str("ComputeType");
    }
}

fn do_bin_op(
    ctx: &mut SqliteQueryCtx,
    path: &rpds::Vector<String>,
    scope: &HashMap<Binding, Type>,
    op: &BinOp,
    exprs: &[Expr],
) -> (ExprType, Tokens) {
    let mut out = Tokens::new();
    let token;
    match op {
        BinOp::In | BinOp::NotIn => {
            if exprs.len() != 2 {
                ctx.errs.err(path, format!("Operator {:?} requires exactly 2 operands", op));
                return (ExprType(vec![]), Tokens::new());
            }
            let token = match op {
                BinOp::In => "in",
                BinOp::NotIn => "not in",
                _ => unreachable!(),
            };
            ctx.expr_parent = ExprParent::Comparison;
            let (left_t, left_tokens) = exprs[0].build(ctx, &path.push_back("Operand 0".into()), scope);

            // `x in ($arr)` - an array parameter needs to be unpacked via rarray
            let arr_param = match &exprs[1] {
                Expr::Param { type_, .. } if type_.arr => Some(&exprs[1]),
                Expr::LitArray(elems) if elems.len() == 1 => match &elems[0] {
                    Expr::Param { type_, .. } if type_.arr => Some(&elems[0]),
                    _ => None,
                },
                _ => None,
            };
            if let Some(arr_param) = arr_param {
                let (mut right_t, right_tokens) = arr_param.build(ctx, &path.push_back("Operand 1".into()), scope);
                for (_, t) in right_t.0.iter_mut() {
                    t.arr = false;
                }
                if !left_t.0.is_empty() && !right_t.0.is_empty() {
                    check_general_same(ctx, path, &left_t, &right_t);
                }
                out
                    .s(&left_tokens.to_string())
                    .s(token)
                    .s("(select value from")
                    .s(&right_tokens.to_string())
                    .s(")");
                return (ExprType(vec![(Binding::empty(), Type {
                    type_: SimpleType {
                        type_: SimpleSimpleType::Bool,
                        custom: None,
                    },
                    opt: left_t.0.iter().any(|(_, t)| t.opt),
                    arr: false,
                })]), out);
            }
            ctx.expr_parent = ExprParent::InList;
            let (right_t, right_tokens) = exprs[1].build(ctx, &path.push_back("Operand 1".into()), scope);
            if !left_t.0.is_empty() && !right_t.0.is_empty() {
                if right_t.0.len() == left_t.0.len() {
                    check_general_same(ctx, path, &left_t, &right_t);
                } else if !left_t.0.is_empty() && right_t.0.len() % left_t.0.len() == 0 {
                    for i in 0 .. (right_t.0.len() / left_t.0.len()) {
                        let start = i * left_t.0.len();
                        let end = start + left_t.0.len();
                        let sub_right_t = ExprType(right_t.0[start .. end].to_vec());
                        check_general_same(
                            ctx,
                            &path.push_back(format!("Right set element {}", i)),
                            &left_t,
                            &sub_right_t,
                        );
                    }
                } else {
                    ctx
                        .errs
                        .err(
                            path,
                            format!(
                                "Operator {:?} arms record type lengths don't match: left has {} fields and right has {}",
                                op,
                                left_t.0.len(),
                                right_t.0.len()
                            ),
                        );
                }
            }
            out.s(&left_tokens.to_string()).s(token).s(&right_tokens.to_string());
            return (ExprType(vec![(Binding::empty(), Type {
                type_: SimpleType {
                    type_: SimpleSimpleType::Bool,
                    custom: None,
                },
                opt: left_t.0.iter().chain(right_t.0.iter()).any(|(_, t)| t.opt),
                arr: false,
            })]), out);
        },
        BinOp::Equals |
        BinOp::NotEquals |
        BinOp::LessThan |
        BinOp::LessThanEqualTo |
        BinOp::GreaterThan |
        BinOp::GreaterThanEqualTo |
        BinOp::Is |
        BinOp::IsNot |
        BinOp::IsDistinctFrom |
        BinOp::IsNotDistinctFrom => {
            if exprs.len() != 2 {
                ctx.errs.err(path, format!("Operator {:?} requires exactly 2 operands", op));
                return (ExprType(vec![]), Tokens::new());
            }
            let token = match op {
                BinOp::Equals => "=",
                BinOp::NotEquals => "<>",
                BinOp::LessThan => "<",
                BinOp::LessThanEqualTo => "<=",
                BinOp::GreaterThan => ">",
                BinOp::GreaterThanEqualTo => ">=",
                BinOp::Is => "is",
                BinOp::IsNot => "is not",
                BinOp::IsDistinctFrom => "is distinct from",
                BinOp::IsNotDistinctFrom => "is not distinct from",
                _ => unreachable!(),
            };
            ctx.expr_parent = ExprParent::Comparison;
            let (left_t, left_tokens) = exprs[0].build(ctx, &path.push_back("Operand 0".into()), scope);
            ctx.expr_parent = ExprParent::Comparison;
            let (right_t, right_tokens) = exprs[1].build(ctx, &path.push_back("Operand 1".into()), scope);
            if !left_t.0.is_empty() && !right_t.0.is_empty() {
                if left_t.0.len() == right_t.0.len() {
                    check_general_same(ctx, path, &left_t, &right_t);
                } else {
                    ctx
                        .errs
                        .err(
                            path,
                            format!(
                                "Operator {:?} arms record type lengths don't match: left has {} fields and right has {}",
                                op,
                                left_t.0.len(),
                                right_t.0.len()
                            ),
                        );
                }
            }
            let is_null_check =
                matches!(op, BinOp::Is | BinOp::IsNot | BinOp::IsDistinctFrom | BinOp::IsNotDistinctFrom);
            if is_null_check {
                for (null_side, other_t) in [(&exprs[1], &left_t), (&exprs[0], &right_t)] {
                    if matches!(null_side, Expr::LitNull(_)) && !other_t.0.is_empty() &&
                        other_t.0.iter().all(|(_, t)| !t.opt) {
                        ctx
                            .errs
                            .err(
                                path,
                                format!(
                                    "Comparing a non-optional value with null using {:?}, this is always the same result",
                                    op
                                ),
                            );
                    }
                }
            }
            out.s(&left_tokens.to_string()).s(token).s(&right_tokens.to_string());
            return (ExprType(vec![(Binding::empty(), Type {
                type_: SimpleType {
                    type_: SimpleSimpleType::Bool,
                    custom: None,
                },
                opt: !is_null_check && left_t.0.iter().chain(right_t.0.iter()).any(|(_, t)| t.opt),
                arr: false,
            })]), out);
        },
        BinOp::Plus => {
            token = "+";
        },
        BinOp::Minus => {
            token = "-";
        },
        BinOp::Multiply => {
            token = "*";
        },
        BinOp::Divide => {
            token = "/";
        },
        BinOp::And => {
            token = "and";
        },
        BinOp::Or => {
            token = "or";
        },
        BinOp::Like => {
            token = "like";
        },
        BinOp::StringConcat => {
            token = "||";
        },
        BinOp::Mod => {
            token = "%";
        },
        BinOp::BitwiseAnd => {
            token = "&";
        },
        BinOp::BitwiseOr => {
            token = "|";
        },
        BinOp::BitwiseXor => {
            ctx.errs.err(path, "SQLite has no bitwise xor operator".to_string());
            return (ExprType(vec![]), Tokens::new());
        },
        BinOp::BitwiseShiftLeft => {
            token = "<<";
        },
        BinOp::BitwiseShiftRight => {
            token = ">>";
        },
        BinOp::Glob => {
            token = "glob";
        },
        BinOp::Regexp => {
            token = "regexp";
        },
        BinOp::Match => {
            token = "match";
        },
    }
    let mut out_t = None;
    let mut any_opt = false;
    for (i, res) in exprs.iter().enumerate() {
        if i > 0 {
            out.s(token);
        }
        let (t, mut tokens): (ExprType, Tokens) = res.build(ctx, &path.push_back(format!("Operand {}", i)), scope);
        if matches!(res, Expr::BinOp { .. } | Expr::BinOpChain { .. }) {
            // Nested operators need parens to preserve the tree structure
            let mut wrapped = Tokens::new();
            wrapped.s("(").s(&tokens.to_string()).s(")");
            tokens = wrapped;
        }
        let got_t = match t.assert_scalar(&mut ctx.errs, &path.push_back(format!("Operand {}", i))) {
            Some(t) => t,
            None => {
                continue;
            },
        };
        any_opt = any_opt || got_t.opt;
        match op {
            BinOp::Plus |
            BinOp::Minus |
            BinOp::Multiply |
            BinOp::Divide |
            BinOp::Mod |
            BinOp::BitwiseAnd |
            BinOp::BitwiseOr |
            BinOp::BitwiseXor |
            BinOp::BitwiseShiftLeft |
            BinOp::BitwiseShiftRight => {
                if !matches!(
                    got_t.type_.type_,
                    SimpleSimpleType::AnyNull | SimpleSimpleType::AnyInt | SimpleSimpleType::I32 |
                        SimpleSimpleType::I64 |
                        SimpleSimpleType::Auto
                ) &&
                    !matches!(op, BinOp::Plus | BinOp::Minus | BinOp::Multiply | BinOp::Divide) {
                    // arithmetic allows floats, bitwise only ints
                } else if !matches!(
                    got_t.type_.type_,
                    SimpleSimpleType::AnyNull | SimpleSimpleType::AnyInt | SimpleSimpleType::I32 |
                        SimpleSimpleType::I64 |
                        SimpleSimpleType::AnyFloat |
                        SimpleSimpleType::F32 |
                        SimpleSimpleType::F64 |
                        SimpleSimpleType::Auto
                ) {
                    ctx
                        .errs
                        .err(
                            &path.push_back(format!("Operand {}", i)),
                            format!(
                                "Arithmetic/Bitwise operator {:?} not supported for type {:?}",
                                op,
                                got_t.type_.type_
                            ),
                        );
                }
            },
            BinOp::And | BinOp::Or => {
                if !matches!(got_t.type_.type_, SimpleSimpleType::AnyNull | SimpleSimpleType::Bool) {
                    ctx
                        .errs
                        .err(
                            &path.push_back(format!("Operand {}", i)),
                            format!("Logical operator {:?} not supported for type {:?}", op, got_t.type_.type_),
                        );
                }
            },
            BinOp::Equals |
            BinOp::NotEquals |
            BinOp::Is |
            BinOp::IsNot |
            BinOp::LessThan |
            BinOp::LessThanEqualTo |
            BinOp::GreaterThan |
            BinOp::GreaterThanEqualTo |
            BinOp::Like |
            BinOp::StringConcat |
            BinOp::IsDistinctFrom |
            BinOp::IsNotDistinctFrom |
            BinOp::Glob |
            BinOp::Regexp |
            BinOp::Match => {
            },
            BinOp::In | BinOp::NotIn => unreachable!(),
        }
        if let Some(prev_t) = &out_t {
            out_t = Some(check_general_same_type(ctx, path, prev_t, &got_t));
        } else {
            out_t = Some(got_t);
        }
        out.s(&tokens.to_string());
    }
    let res_t = match op {
        BinOp::Like | BinOp::Glob | BinOp::Regexp | BinOp::Match => Type {
            type_: SimpleType {
                type_: SimpleSimpleType::Bool,
                custom: None,
            },
            opt: any_opt,
            arr: false,
        },
        BinOp::StringConcat => Type {
            type_: SimpleType {
                type_: SimpleSimpleType::String,
                custom: None,
            },
            opt: any_opt,
            arr: false,
        },
        BinOp::In | BinOp::NotIn => unreachable!(),
        _ => out_t.unwrap_or(Type {
            type_: SimpleType {
                type_: SimpleSimpleType::I32,
                custom: None,
            },
            opt: false,
            arr: false,
        }),
    };
    return (ExprType(vec![(Binding::empty(), res_t)]), out);
}

#[derive(Clone, Debug)]
pub enum Expr {
    Between {
        e: Box<Expr>,
        negated: bool,
        low: Box<Expr>,
        high: Box<Expr>,
    },
    BinOp {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
    },
    BinOpChain {
        op: BinOp,
        exprs: Vec<Expr>,
    },
    Call {
        func: String,
        args: Vec<Expr>,
        compute_type: ComputeType,
        filter: Option<Box<Expr>>,
        /// `func(distinct args...)` - for aggregates
        distinct: bool,
        order_by: Vec<(Expr, Order)>,
    },
    Case {
        operand: Option<Box<Expr>>,
        conditions: Vec<(Expr, Expr)>,
        else_: Option<Box<Expr>>,
    },
    /// This is a synthetic expression, saying to treat the result of the expression as
    /// having the specified type. Use this for casting between primitive types and
    /// Rust new-types for instance.
    Cast(Box<Expr>, Type),
    Collate(Box<Expr>, String),
    Exists(Box<super::select::Select>),
    /// This evaluates to the value of a field in the query main or joined tables. If
    /// you've aliased tables or field names, you'll have to instantiate `FieldId`
    /// yourself with the appropriate values. For synthetic values like function
    /// results you may need a `FieldId` with an empty `TableId` (`""`).
    Field(FieldRef),
    Like {
        expr: Box<Expr>,
        pattern: Box<Expr>,
        escape: Option<Box<Expr>>,
        glob: bool,
    },
    LitAnyFloat(f64),
    LitAnyInt(i64),
    LitArray(Vec<Expr>),
    LitAuto(i64),
    LitBool(bool),
    LitBytes(Vec<u8>),
    LitF32(f32),
    LitF64(f64),
    #[cfg(feature = "chrono")]
    LitFixedOffsetTimeChrono(DateTime<FixedOffset>),
    LitI16(i16),
    LitI32(i32),
    LitI64(i64),
    // A null value needs a type for type checking purposes. It will always be trated
    // as an optional value.
    LitNull(SimpleType),
    LitString(String),
    LitU32(u32),
    #[cfg(feature = "chrono")]
    LitUtcTimeMsChrono(DateTime<Utc>),
    #[cfg(feature = "jiff")]
    LitUtcTimeMsJiff(Timestamp),
    #[cfg(feature = "chrono")]
    LitUtcTimeSChrono(DateTime<Utc>),
    #[cfg(feature = "jiff")]
    LitUtcTimeSJiff(Timestamp),
    /// A query parameter. This will become a parameter to the generated Rust function
    /// with the specified `name` and `type_`.
    Param {
        name: String,
        type_: Type,
    },
    Paren(Box<Expr>),
    PrefixOp {
        op: PrefixOp,
        right: Box<Expr>,
    },
    /// A sub SELECT query.
    Select(Box<Select>),
    Window {
        expr: Box<Expr>,
        partition_by: Vec<Expr>,
        order_by: Vec<(Expr, Order)>,
        frame: Option<WindowFrame>,
    },
}

impl Expr {
    pub fn build(
        &self,
        ctx: &mut SqliteQueryCtx,
        path: &rpds::Vector<String>,
        scope: &HashMap<Binding, Type>,
    ) -> (ExprType, Tokens) {
        let parent = std::mem::replace(&mut ctx.expr_parent, ExprParent::Other);
        return match self {
            Expr::LitArray(res) => {
                let mut out = Tokens::new();
                if !matches!(parent, ExprParent::Comparison | ExprParent::InList) {
                    ctx
                        .errs
                        .err(
                            path,
                            "SQLite doesn't have arrays; lists can only be used with `in` or for comparing rows".to_string(),
                        );
                }
                out.s("(");
                let mut types = vec![];
                for (i, res) in res.iter().enumerate() {
                    if i > 0 {
                        out.s(",");
                    }
                    if parent == ExprParent::InList {
                        ctx.expr_parent = ExprParent::Comparison;
                    }
                    let (t, tokens) = res.build(ctx, path, scope);
                    out.s(&tokens.to_string());
                    types.push(t);
                }
                out.s(")");
                return (ExprType(types.into_iter().flat_with_index(|i, t| t.0.into_iter().map(move |(mut k, v)| {
                    if k.id.is_empty() {
                        k.id = format!("_{}", i);
                    }
                    return (k, v);
                })).collect()), out);
            },
            Expr::LitNull(t) => {
                let mut out = Tokens::new();
                out.s("null");
                return (ExprType(vec![(Binding::empty(), Type {
                    type_: t.clone(),
                    opt: true,
                    arr: false,
                })]), out);
            },
            Expr::LitBool(x) => {
                let mut out = Tokens::new();
                out.s(if *x {
                    "1"
                } else {
                    "0"
                });
                return empty_type!(out, SimpleSimpleType::Bool);
            },
            Expr::LitAnyInt(x) => {
                let mut out = Tokens::new();
                out.s(&x.to_string());
                return empty_type!(out, SimpleSimpleType::AnyInt);
            },
            Expr::LitAnyFloat(x) => {
                let mut out = Tokens::new();
                out.s(&format!("{:?}", x));
                return empty_type!(out, SimpleSimpleType::AnyFloat);
            },
            Expr::LitAuto(x) => {
                let mut out = Tokens::new();
                out.s(&x.to_string());
                return empty_type!(out, SimpleSimpleType::Auto);
            },
            Expr::LitI16(x) => {
                let mut out = Tokens::new();
                out.s(&x.to_string());
                return empty_type!(out, SimpleSimpleType::I16);
            },
            Expr::LitI32(x) => {
                let mut out = Tokens::new();
                out.s(&x.to_string());
                return empty_type!(out, SimpleSimpleType::I32);
            },
            Expr::LitI64(x) => {
                let mut out = Tokens::new();
                out.s(&x.to_string());
                return empty_type!(out, SimpleSimpleType::I64);
            },
            Expr::LitU32(x) => {
                let mut out = Tokens::new();
                out.s(&x.to_string());
                return empty_type!(out, SimpleSimpleType::U32);
            },
            Expr::LitF32(x) => {
                let mut out = Tokens::new();
                out.s(&x.to_string());
                return empty_type!(out, SimpleSimpleType::F32);
            },
            Expr::LitF64(x) => {
                let mut out = Tokens::new();
                out.s(&x.to_string());
                return empty_type!(out, SimpleSimpleType::F64);
            },
            Expr::LitString(x) => {
                let mut out = Tokens::new();
                out.s(&format!("'{}'", x.replace("'", "''")));
                return empty_type!(out, SimpleSimpleType::String);
            },
            Expr::LitBytes(x) => {
                let mut out = Tokens::new();
                let h = hex::encode(x);
                out.s(&format!("x'{}'", h));
                return empty_type!(out, SimpleSimpleType::Bytes);
            },
            #[cfg(feature = "chrono")]
            Expr::LitUtcTimeSChrono(d) => {
                let mut out = Tokens::new();
                out.s(&format!("{}", d.timestamp()));
                return empty_type!(out, SimpleSimpleType::UtcTimeSChrono);
            },
            #[cfg(feature = "chrono")]
            Expr::LitUtcTimeMsChrono(d) => {
                let mut out = Tokens::new();
                let d = d.format("%Y-%m-%d %H:%M:%S%.3f");
                out.s(&format!("'{}'", d));
                return empty_type!(out, SimpleSimpleType::UtcTimeMsChrono);
            },
            #[cfg(feature = "chrono")]
            Expr::LitFixedOffsetTimeChrono(d) => {
                let mut out = Tokens::new();
                let d = d.to_rfc3339();
                out.s(&format!("'{}'", d));
                return empty_type!(out, SimpleSimpleType::FixedOffsetTimeChrono);
            },
            #[cfg(feature = "jiff")]
            Expr::LitUtcTimeSJiff(d) => {
                let mut out = Tokens::new();
                out.s(&format!("{}", d.as_second()));
                return empty_type!(out, SimpleSimpleType::UtcTimeSJiff);
            },
            #[cfg(feature = "jiff")]
            Expr::LitUtcTimeMsJiff(d) => {
                let mut out = Tokens::new();
                let d = d.strftime("%Y-%m-%d %H:%M:%S%.3f");
                out.s(&format!("'{}'", d));
                return empty_type!(out, SimpleSimpleType::UtcTimeMsJiff);
            },
            Expr::Param { name: x, type_: t } => {
                let path = path.push_back(format!("Param ({})", x));
                let mut out = Tokens::new();
                let i = match ctx.rust_arg_lookup.entry(x.clone()) {
                    std::collections::hash_map::Entry::Occupied(e) => {
                        let (i, prev_t) = e.get();
                        if t != prev_t {
                            ctx
                                .errs
                                .err(
                                    &path,
                                    format!("Parameter {} specified with multiple types: {:?}, {:?}", x, t, prev_t),
                                );
                        }
                        *i
                    },
                    std::collections::hash_map::Entry::Vacant(e) => {
                        let i = ctx.query_args.len();
                        e.insert((i, t.clone()));
                        let rust_types = to_rust_types(&t.type_.type_);
                        let custom_trait_ident = rust_types.custom_trait;
                        let rust_type = rust_types.arg_type;
                        let ident = format_ident!("{}", sanitize_ident(x).1);
                        let (mut rust_type, mut rust_forward) = if let Some(custom) = &t.type_.custom {
                            let custom_ident = match syn::parse_str::<Path>(custom.as_str()) {
                                Ok(p) => p,
                                Err(e) => {
                                    ctx.errs.err(&path, format!("Couldn't parse custom type {}: {:?}", custom, e));
                                    return (ExprType(vec![]), Tokens::new());
                                },
                            }.to_token_stream();
                            let forward =
                                quote!(< #custom_ident as #custom_trait_ident < #custom_ident >>:: to_sql(& #ident));
                            (quote!(& #custom_ident), forward)
                        } else {
                            (rust_type, quote!(#ident))
                        };
                        if t.opt {
                            rust_type = quote!(Option < #rust_type >);
                            rust_forward = quote!(#ident.map(| #ident | #rust_forward));
                        }
                        rust_forward = match &t.type_.type_ {
                            #[cfg(feature = "chrono")]
                            SimpleSimpleType::UtcTimeSChrono => {
                                if t.opt {
                                    quote!(
                                        #rust_forward.map(
                                            |x| good_ormning::runtime::sqlite::GoodOrmningSqliteTimestamp::I64(
                                                x.timestamp()
                                            )
                                        )
                                    )
                                } else {
                                    quote!(
                                        good_ormning:: runtime:: sqlite:: GoodOrmningSqliteTimestamp:: I64(
                                            #rust_forward.timestamp()
                                        )
                                    )
                                }
                            },
                            #[cfg(feature = "chrono")]
                            SimpleSimpleType::UtcTimeMsChrono => {
                                if t.opt {
                                    quote!(
                                        #rust_forward.map(
                                            |x| good_ormning::runtime::sqlite::GoodOrmningSqliteTimestamp::String(
                                                x.format("%Y-%m-%d %H:%M:%S%.3f").to_string()
                                            )
                                        )
                                    )
                                } else {
                                    quote!(
                                        good_ormning:: runtime:: sqlite:: GoodOrmningSqliteTimestamp:: String(
                                            #rust_forward.format("%Y-%m-%d %H:%M:%S%.3f").to_string()
                                        )
                                    )
                                }
                            },
                            #[cfg(feature = "jiff")]
                            SimpleSimpleType::UtcTimeSJiff => {
                                if t.opt {
                                    quote!(
                                        #rust_forward.map(
                                            |x| good_ormning::runtime::sqlite::GoodOrmningSqliteTimestamp::I64(
                                                x.as_second()
                                            )
                                        )
                                    )
                                } else {
                                    quote!(
                                        good_ormning:: runtime:: sqlite:: GoodOrmningSqliteTimestamp:: I64(
                                            #rust_forward.as_second()
                                        )
                                    )
                                }
                            },
                            #[cfg(feature = "jiff")]
                            SimpleSimpleType::UtcTimeMsJiff => {
                                if t.opt {
                                    quote!(
                                        #rust_forward.map(
                                            |x| good_ormning::runtime::sqlite::GoodOrmningSqliteTimestamp::String(
                                                x.strftime("%Y-%m-%d %H:%M:%S%.3f").to_string()
                                            )
                                        )
                                    )
                                } else {
                                    quote!(
                                        good_ormning:: runtime:: sqlite:: GoodOrmningSqliteTimestamp:: String(
                                            #rust_forward.strftime("%Y-%m-%d %H:%M:%S%.3f").to_string()
                                        )
                                    )
                                }
                            },
                            _ => rust_forward,
                        };
                        if t.arr {
                            rust_type = quote!(Vec < #rust_type >);
                            rust_forward =
                                quote!(
                                    std:: rc:: Rc:: new(
                                        #ident.into_iter(
                                        ).map(
                                            | #ident | rusqlite:: types:: Value:: from((#rust_forward).to_owned())
                                        ).collect::< Vec < _ >>()
                                    )
                                );
                        }
                        ctx.rust_args.push((x.clone(), quote!(#ident: #rust_type)));
                        ctx.query_args.push(quote!(#rust_forward));
                        i
                    },
                };
                if t.arr {
                    out.s(&format!("rarray(?{})", i + 1));
                } else {
                    out.s(&format!("?{}", i + 1));
                }
                return (ExprType(vec![(Binding::local(x.clone()), t.clone())]), out);
            },
            Expr::Field(x) => {
                let name = Binding::field(x);
                let mut found = scope.get(&name).cloned();
                if found.is_none() {
                    for outer in ctx.outer_scopes.iter().rev() {
                        if let Some(t) = outer.get(&name) {
                            found = Some(t.clone());
                            break;
                        }
                    }
                }
                let t = match found {
                    Some(t) => t.clone(),
                    None => {
                        if x.table_id.is_empty() {
                            let mut found_list = vec![];
                            for (k, v) in scope {
                                if k.id == x.field_id {
                                    found_list.push(v.clone());
                                }
                            }
                            if found_list.is_empty() {
                                for outer in ctx.outer_scopes.iter().rev() {
                                    for (k, v) in outer {
                                        if k.id == x.field_id {
                                            found_list.push(v.clone());
                                        }
                                    }
                                    if !found_list.is_empty() {
                                        break;
                                    }
                                }
                            }
                            if found_list.len() == 1 {
                                found_list[0].clone()
                            } else if found_list.len() > 1 {
                                ctx
                                    .errs
                                    .err(
                                        path,
                                        format!("Field {:?} is ambiguous (found in multiple tables)", x.field_id),
                                    );
                                return (ExprType(vec![]), Tokens::new());
                            } else {
                                ctx.errs.err(path, format!("Field {:?} not found in any table", x.field_id));
                                return (ExprType(vec![]), Tokens::new());
                            }
                        } else {
                            ctx
                                .errs
                                .err(
                                    path,
                                    format!(
                                        "Expression references {:?} but this field isn't available here (available fields: {:?})",
                                        x,
                                        {
                                            let mut fields =
                                                scope.iter().map(|e| e.0.to_string()).collect::<Vec<String>>();
                                            fields.sort();
                                            fields
                                        }
                                    ),
                                );
                            return (ExprType(vec![]), Tokens::new());
                        }
                    },
                };
                let mut out = Tokens::new();
                if x.table_id.is_empty() {
                    out.id(&x.field_id);
                } else {
                    // Resolve the table through aliases to find the field's sql name. Derived tables
                    // (subselects, functions) aren't registered; their field ids are already sql
                    // names.
                    let table_id = ctx.table_aliases.get(&x.table_id).map(|tr| tr.0.clone()).unwrap_or_else(|| x.table_id.clone());
                    let sql_field = ctx.tables.get(&TableRef(table_id.clone())).and_then(|table_info| {
                        return table_info.fields.get(&FieldRef {
                            table_id: table_id.clone(),
                            field_id: x.field_id.clone(),
                        }).map(|f| f.sql_name.clone());
                    }).unwrap_or_else(|| x.field_id.clone());
                    out.id(&x.table_id).s(".").id(&sql_field);
                }
                return (ExprType(vec![(name, t.clone())]), out);
            },
            Expr::BinOp { left, op, right } => {
                return do_bin_op(
                    ctx,
                    &path.push_back(format!("Bin op {:?}", op)),
                    scope,
                    op,
                    &[left.as_ref().clone(), right.as_ref().clone()],
                );
            },
            Expr::BinOpChain { op, exprs } => {
                return do_bin_op(ctx, &path.push_back(format!("Bin op chain {:?}", op)), scope, op, exprs);
            },
            Expr::PrefixOp { op, right } => {
                let mut out = Tokens::new();
                match op {
                    PrefixOp::Not => {
                        out.s("not");
                    },
                    PrefixOp::BitwiseNot => {
                        out.s("~");
                    },
                    PrefixOp::Minus => {
                        out.s("-");
                    },
                }
                let (t, tokens) = right.build(ctx, &path.push_back(format!("Prefix op {:?}", op)), scope);
                if matches!(op, PrefixOp::Not) {
                    check_bool(ctx, path, &t);
                }
                out.s(&tokens.to_string());
                return (t, out);
            },
            Expr::Call { func, args, compute_type, filter, distinct, order_by } => {
                let mut out = Tokens::new();
                out.s(func).s("(");
                if *distinct {
                    out.s("distinct");
                }
                let mut arg_types = vec![];
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        out.s(",");
                    }
                    let (t, tokens) = arg.build(ctx, &path.push_back(format!("Call arg {}", i)), scope);
                    out.s(&tokens.to_string());
                    arg_types.push(t);
                }
                if !order_by.is_empty() {
                    out.s("order by");
                    for (i, (e, o)) in order_by.iter().enumerate() {
                        if i > 0 {
                            out.s(",");
                        }
                        let (_, tokens) = e.build(ctx, &path.push_back(format!("Call order by {}", i)), scope);
                        out.s(&tokens.to_string());
                        out.s(o.sql());
                    }
                }
                out.s(")");
                if let Some(filter) = filter {
                    out.s("filter (where");
                    let (t, tokens) = filter.build(ctx, &path.push_back("Filter".into()), scope);
                    check_bool(ctx, &path.push_back("Filter".into()), &t);
                    out.s(&tokens.to_string()).s(")");
                }
                return (compute_type.0(ctx, path, &arg_types), out);
            },
            Expr::Window { expr, partition_by, order_by, frame } => {
                let mut out = Tokens::new();
                let (t, tokens) = expr.build(ctx, &path.push_back("Window expr".into()), scope);
                out.s(&tokens.to_string()).s("over (");
                let mut first = true;
                if !partition_by.is_empty() {
                    out.s("partition by");
                    for (i, p) in partition_by.iter().enumerate() {
                        if i > 0 {
                            out.s(",");
                        }
                        let (_, tokens) = p.build(ctx, &path.push_back(format!("Partition by {}", i)), scope);
                        out.s(&tokens.to_string());
                    }
                    first = false;
                }
                if !order_by.is_empty() {
                    if !first {
                        out.s(" ");
                    }
                    out.s("order by");
                    for (i, (e, o)) in order_by.iter().enumerate() {
                        if i > 0 {
                            out.s(",");
                        }
                        let (_, tokens): (ExprType, Tokens) =
                            e.build(ctx, &path.push_back(format!("Order by {}", i)), scope);
                        out.s(&tokens.to_string());
                        out.s(o.sql());
                    }
                    first = false;
                }
                if let Some(frame) = frame {
                    if !first {
                        out.s(" ");
                    }
                    out.s(&frame.build(ctx, &path.push_back("Frame".into()), scope).to_string());
                }
                out.s(")");
                return (t, out);
            },
            Expr::Select(s) => {
                let mut out = Tokens::new();
                out.s("(");
                let in_set_op = parent == ExprParent::InList;
                ctx.outer_scopes.push(scope.clone());
                let (mut t, tokens) = s.build(ctx, &path.push_back("Subselect".into()), crate::QueryResCount::Many);
                ctx.outer_scopes.pop();
                out.s(&tokens.to_string()).s(")");
                if !in_set_op {
                    // A scalar subquery returning no rows evaluates to null
                    for (_, t) in t.0.iter_mut() {
                        t.opt = true;
                    }
                }
                return (t, out);
            },
            Expr::Cast(e, t) => {
                let mut out = Tokens::new();
                let (got_t, tokens): (ExprType, Tokens) = e.build(ctx, &path.push_back("Cast".into()), scope);
                let got_t = got_t.assert_scalar(&mut ctx.errs, &path.push_back("Cast".into()));
                out
                    .s("cast (")
                    .s(&tokens.to_string())
                    .s("as")
                    .s(crate::sqlite::types::to_sql_type(&t.type_.type_))
                    .s(")");
                let mut out_t = t.clone();
                out_t.opt = out_t.opt || got_t.map(|t| t.opt).unwrap_or(false);
                return (ExprType(vec![(Binding::empty(), out_t)]), out);
            },
            Expr::Exists(s) => {
                let mut out = Tokens::new();
                out.s("exists (");
                ctx.outer_scopes.push(scope.clone());
                let (_, tokens) = s.build(ctx, &path.push_back("Exists".into()), crate::QueryResCount::Many);
                ctx.outer_scopes.pop();
                out.s(&tokens.to_string()).s(")");
                return (ExprType(vec![(Binding::empty(), Type {
                    type_: SimpleType {
                        type_: SimpleSimpleType::Bool,
                        custom: None,
                    },
                    opt: false,
                    arr: false,
                })]), out);
            },
            Expr::Collate(e, s) => {
                let mut out = Tokens::new();
                let (t, tokens) = e.build(ctx, &path.push_back("Collate".into()), scope);
                out.s(&tokens.to_string()).s("collate").s(&format!("\"{}\"", s.replace("\"", "\"\"")));
                return (t, out);
            },
            Expr::Like { expr, pattern, escape, glob } => {
                let mut out = Tokens::new();
                let (t_expr, tokens_expr) = expr.build(ctx, &path.push_back("Like expr".into()), scope);
                let (t_pattern, tokens_pattern) = pattern.build(ctx, &path.push_back("Like pattern".into()), scope);
                let want_t = Type {
                    type_: SimpleType {
                        type_: SimpleSimpleType::String,
                        custom: None,
                    },
                    opt: false,
                    arr: false,
                };
                if let Some(got_t) = t_expr.assert_scalar(&mut ctx.errs, &path.push_back("Like expr".into())) {
                    check_general_same_type(ctx, &path.push_back("Like expr".into()), &got_t, &want_t);
                }
                if let Some(got_t) = t_pattern.assert_scalar(&mut ctx.errs, &path.push_back("Like pattern".into())) {
                    check_general_same_type(ctx, &path.push_back("Like pattern".into()), &got_t, &want_t);
                }
                let mut any_opt = t_expr.0.iter().chain(t_pattern.0.iter()).any(|(_, t)| t.opt);
                out.s(&tokens_expr.to_string());
                if *glob {
                    out.s("glob");
                } else {
                    out.s("like");
                }
                out.s(&tokens_pattern.to_string());
                if let Some(escape) = escape {
                    let (t_escape, tokens_escape) =
                        escape.build(ctx, &path.push_back("Like escape".into()), scope);
                    if let Some(got_t) =
                        t_escape.assert_scalar(&mut ctx.errs, &path.push_back("Like escape".into())) {
                        check_general_same_type(ctx, &path.push_back("Like escape".into()), &got_t, &want_t);
                    }
                    any_opt = any_opt || t_escape.0.iter().any(|(_, t)| t.opt);
                    out.s("escape").s(&tokens_escape.to_string());
                }
                return (ExprType(vec![(Binding::empty(), Type {
                    type_: SimpleType {
                        type_: SimpleSimpleType::Bool,
                        custom: None,
                    },
                    opt: any_opt,
                    arr: false,
                })]), out);
            },
            Expr::Between { e, negated, low, high } => {
                let mut out = Tokens::new();
                let (t, e_tokens) = e.build(ctx, &path.push_back("Between expr".into()), scope);
                let (t_low, low_tokens) = low.build(ctx, &path.push_back("Between low".into()), scope);
                let (t_high, high_tokens) = high.build(ctx, &path.push_back("Between high".into()), scope);
                check_general_same(ctx, path, &t, &t_low);
                check_general_same(ctx, path, &t, &t_high);
                out.s(&e_tokens.to_string());
                if *negated {
                    out.s("not");
                }
                out.s("between").s(&low_tokens.to_string()).s("and").s(&high_tokens.to_string());
                return (ExprType(vec![(Binding::empty(), Type {
                    type_: SimpleType {
                        type_: SimpleSimpleType::Bool,
                        custom: None,
                    },
                    opt: t.0.iter().chain(t_low.0.iter()).chain(t_high.0.iter()).any(|(_, t)| t.opt),
                    arr: false,
                })]), out);
            },
            Expr::Case { operand, conditions, else_ } => {
                let mut out = Tokens::new();
                out.s("case");
                let op_type = if let Some(operand) = operand {
                    let (t, op_tokens) = operand.build(ctx, &path.push_back("Case operand".into()), scope);
                    out.s(&op_tokens.to_string());
                    Some(t)
                } else {
                    None
                };
                let mut res_type = None;
                for (i, (cond, res)) in conditions.iter().enumerate() {
                    out.s("when");
                    let (cond_t, cond_tokens) =
                        cond.build(ctx, &path.push_back(format!("Case condition {}", i)), scope);
                    if let Some(op_t) = &op_type {
                        check_general_same(ctx, &path.push_back(format!("Case condition {}", i)), op_t, &cond_t);
                    } else {
                        check_bool(ctx, &path.push_back(format!("Case condition {}", i)), &cond_t);
                    }
                    out.s(&cond_tokens.to_string()).s("then");
                    let (r_t, res_tokens) = res.build(ctx, &path.push_back(format!("Case result {}", i)), scope);
                    if let Some(res_t) = &res_type {
                        res_type =
                            Some(
                                check_general_same(ctx, &path.push_back(format!("Case result {}", i)), res_t, &r_t),
                            );
                    } else {
                        res_type = Some(r_t);
                    }
                    out.s(&res_tokens.to_string());
                }
                if let Some(else_) = else_ {
                    out.s("else");
                    let (else_t, else_tokens) = else_.build(ctx, &path.push_back("Case else".into()), scope);
                    if let Some(res_t) = &res_type {
                        res_type =
                            Some(check_general_same(ctx, &path.push_back("Case else".into()), res_t, &else_t));
                    } else {
                        res_type = Some(else_t);
                    }
                    out.s(&else_tokens.to_string());
                }
                out.s("end");
                match res_type {
                    Some(t) => (t, out),
                    None => {
                        ctx.errs.err(path, "Case must have at least one branch".to_string());
                        (ExprType(vec![]), out)
                    },
                }
            },
            Expr::Paren(e) => {
                let mut out = Tokens::new();
                let (t, tokens) = e.build(ctx, &path.push_back("Paren".into()), scope);
                out.s("(").s(&tokens.to_string()).s(")");
                return (t, out);
            },
        };
    }
}

impl From<SerialExpr> for Expr {
    fn from(s: SerialExpr) -> Self {
        return match s {
            SerialExpr::LitArray(v) => Expr::LitArray(v.into_iter().map(Expr::from).collect()),
            SerialExpr::LitNull(t) => Expr::LitNull(t),
            SerialExpr::LitBool(b) => Expr::LitBool(b),
            SerialExpr::LitAuto(v) => Expr::LitAuto(v),
            SerialExpr::LitI16(v) => Expr::LitI16(v),
            SerialExpr::LitI32(v) => Expr::LitI32(v),
            SerialExpr::LitI64(v) => Expr::LitI64(v),
            SerialExpr::LitU32(v) => Expr::LitU32(v),
            SerialExpr::LitF32(v) => Expr::LitF32(v),
            SerialExpr::LitF64(v) => Expr::LitF64(v),
            SerialExpr::LitString(v) => Expr::LitString(v),
            SerialExpr::LitBytes(v) => Expr::LitBytes(v),
            #[cfg(feature = "chrono")]
            SerialExpr::LitUtcTimeSChrono(v) => Expr::LitUtcTimeSChrono(v),
            #[cfg(feature = "chrono")]
            SerialExpr::LitUtcTimeMsChrono(v) => Expr::LitUtcTimeMsChrono(v),
            #[cfg(feature = "chrono")]
            SerialExpr::LitFixedOffsetTimeChrono(v) => Expr::LitFixedOffsetTimeChrono(v),
            #[cfg(feature = "jiff")]
            SerialExpr::LitUtcTimeSJiff(v) => Expr::LitUtcTimeSJiff(v),
            #[cfg(feature = "jiff")]
            SerialExpr::LitUtcTimeMsJiff(v) => Expr::LitUtcTimeMsJiff(v),
            SerialExpr::BinOp { left, op, right } => Expr::BinOp {
                left: Box::new(Expr::from(*left)),
                op: op,
                right: Box::new(Expr::from(*right)),
            },
            SerialExpr::BinOpChain { op, exprs } => Expr::BinOpChain {
                op: op,
                exprs: exprs.into_iter().map(Expr::from).collect(),
            },
            SerialExpr::PrefixOp { op, right } => Expr::PrefixOp {
                op: op,
                right: Box::new(Expr::from(*right)),
            },
            SerialExpr::Cast(e, t) => Expr::Cast(Box::new(Expr::from(*e)), t),
            SerialExpr::Collate(e, s) => Expr::Collate(Box::new(Expr::from(*e)), s),
            SerialExpr::Like { expr, pattern, escape, glob } => Expr::Like {
                expr: Box::new(Expr::from(*expr)),
                pattern: Box::new(Expr::from(*pattern)),
                escape: escape.map(|e| Box::new(Expr::from(*e))),
                glob: glob,
            },
            SerialExpr::Between { e, negated, low, high } => Expr::Between {
                e: Box::new(Expr::from(*e)),
                negated: negated,
                low: Box::new(Expr::from(*low)),
                high: Box::new(Expr::from(*high)),
            },
        };
    }
}

#[derive(Clone)]
pub struct ExprType(pub Vec<(Binding, Type)>);

impl ExprType {
    pub fn assert_scalar(&self, errs: &mut Errs, path: &rpds::Vector<String>) -> Option<Type> {
        if self.0.len() != 1 {
            errs.err(path, format!("Expected scalar expression but got {} fields", self.0.len()));
            return None;
        }
        return Some(self.0[0].1.clone());
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum PrefixOp {
    BitwiseNot,
    Minus,
    Not,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SerialExpr {
    Between {
        e: Box<SerialExpr>,
        negated: bool,
        low: Box<SerialExpr>,
        high: Box<SerialExpr>,
    },
    BinOp {
        left: Box<SerialExpr>,
        op: BinOp,
        right: Box<SerialExpr>,
    },
    BinOpChain {
        op: BinOp,
        exprs: Vec<SerialExpr>,
    },
    Cast(Box<SerialExpr>, Type),
    Collate(Box<SerialExpr>, String),
    Like {
        expr: Box<SerialExpr>,
        pattern: Box<SerialExpr>,
        escape: Option<Box<SerialExpr>>,
        glob: bool,
    },
    LitArray(Vec<SerialExpr>),
    LitAuto(i64),
    LitBool(bool),
    LitBytes(Vec<u8>),
    LitF32(f32),
    LitF64(f64),
    #[cfg(feature = "chrono")]
    LitFixedOffsetTimeChrono(DateTime<FixedOffset>),
    LitI16(i16),
    LitI32(i32),
    LitI64(i64),
    LitNull(SimpleType),
    LitString(String),
    LitU32(u32),
    #[cfg(feature = "chrono")]
    LitUtcTimeMsChrono(DateTime<Utc>),
    #[cfg(feature = "jiff")]
    LitUtcTimeMsJiff(Timestamp),
    #[cfg(feature = "chrono")]
    LitUtcTimeSChrono(DateTime<Utc>),
    #[cfg(feature = "jiff")]
    LitUtcTimeSJiff(Timestamp),
    PrefixOp {
        op: PrefixOp,
        right: Box<SerialExpr>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SerialWindowFrame {
    pub end: Option<SerialWindowFrameBound>,
    pub exclude: Option<SerialWindowFrameExclude>,
    pub start: SerialWindowFrameBound,
    pub type_: SerialWindowFrameType,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SerialWindowFrameBound {
    CurrentRow,
    Following(Box<SerialExpr>),
    Preceding(Box<SerialExpr>),
    UnboundedFollowing,
    UnboundedPreceding,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SerialWindowFrameExclude {
    CurrentRow,
    Group,
    NoOthers,
    Ties,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SerialWindowFrameType {
    Groups,
    Range,
    Rows,
}

#[derive(Clone, Debug)]
pub struct WindowFrame {
    pub end: Option<WindowFrameBound>,
    pub exclude: Option<WindowFrameExclude>,
    pub start: WindowFrameBound,
    pub type_: WindowFrameType,
}

impl WindowFrame {
    pub fn build(
        &self,
        ctx: &mut SqliteQueryCtx,
        path: &rpds::Vector<String>,
        scope: &HashMap<Binding, Type>,
    ) -> Tokens {
        let mut out = Tokens::new();
        match self.type_ {
            WindowFrameType::Rows => {
                out.s("rows");
            },
            WindowFrameType::Range => {
                out.s("range");
            },
            WindowFrameType::Groups => {
                out.s("groups");
            },
        }
        if let Some(end) = &self.end {
            out.s("between");
            out.s(&self.start.build(ctx, &path.push_back("Start".into()), scope).to_string());
            out.s("and");
            out.s(&end.build(ctx, &path.push_back("End".into()), scope).to_string());
        } else {
            out.s(&self.start.build(ctx, &path.push_back("Start".into()), scope).to_string());
        }
        if let Some(exclude) = &self.exclude {
            out.s("exclude");
            match exclude {
                WindowFrameExclude::CurrentRow => {
                    out.s("current row");
                },
                WindowFrameExclude::Group => {
                    out.s("group");
                },
                WindowFrameExclude::Ties => {
                    out.s("ties");
                },
                WindowFrameExclude::NoOthers => {
                    out.s("no others");
                },
            }
        }
        return out;
    }
}

impl From<SerialWindowFrame> for WindowFrame {
    fn from(s: SerialWindowFrame) -> Self {
        return WindowFrame {
            type_: WindowFrameType::from(s.type_),
            start: WindowFrameBound::from(s.start),
            end: s.end.map(WindowFrameBound::from),
            exclude: s.exclude.map(WindowFrameExclude::from),
        };
    }
}

#[derive(Clone, Debug)]
pub enum WindowFrameBound {
    CurrentRow,
    Following(Box<Expr>),
    Preceding(Box<Expr>),
    UnboundedFollowing,
    UnboundedPreceding,
}

impl WindowFrameBound {
    pub fn build(
        &self,
        ctx: &mut SqliteQueryCtx,
        path: &rpds::Vector<String>,
        scope: &HashMap<Binding, Type>,
    ) -> Tokens {
        let mut out = Tokens::new();
        match self {
            WindowFrameBound::UnboundedPreceding => {
                out.s("unbounded preceding");
            },
            WindowFrameBound::Preceding(e) => {
                let (_, tokens) = e.build(ctx, path, scope);
                out.s(&tokens.to_string()).s("preceding");
            },
            WindowFrameBound::CurrentRow => {
                out.s("current row");
            },
            WindowFrameBound::Following(e) => {
                let (_, tokens) = e.build(ctx, path, scope);
                out.s(&tokens.to_string()).s("following");
            },
            WindowFrameBound::UnboundedFollowing => {
                out.s("unbounded following");
            },
        }
        return out;
    }
}

impl From<SerialWindowFrameBound> for WindowFrameBound {
    fn from(s: SerialWindowFrameBound) -> Self {
        return match s {
            SerialWindowFrameBound::UnboundedPreceding => WindowFrameBound::UnboundedPreceding,
            SerialWindowFrameBound::Preceding(e) => WindowFrameBound::Preceding(Box::new(Expr::from(*e))),
            SerialWindowFrameBound::CurrentRow => WindowFrameBound::CurrentRow,
            SerialWindowFrameBound::Following(e) => WindowFrameBound::Following(Box::new(Expr::from(*e))),
            SerialWindowFrameBound::UnboundedFollowing => WindowFrameBound::UnboundedFollowing,
        };
    }
}

#[derive(Clone, Debug)]
pub enum WindowFrameExclude {
    CurrentRow,
    Group,
    NoOthers,
    Ties,
}

impl From<SerialWindowFrameExclude> for WindowFrameExclude {
    fn from(s: SerialWindowFrameExclude) -> Self {
        return match s {
            SerialWindowFrameExclude::CurrentRow => WindowFrameExclude::CurrentRow,
            SerialWindowFrameExclude::Group => WindowFrameExclude::Group,
            SerialWindowFrameExclude::Ties => WindowFrameExclude::Ties,
            SerialWindowFrameExclude::NoOthers => WindowFrameExclude::NoOthers,
        };
    }
}

#[derive(Clone, Debug)]
pub enum WindowFrameType {
    Groups,
    Range,
    Rows,
}

impl From<SerialWindowFrameType> for WindowFrameType {
    fn from(s: SerialWindowFrameType) -> Self {
        return match s {
            SerialWindowFrameType::Rows => WindowFrameType::Rows,
            SerialWindowFrameType::Range => WindowFrameType::Range,
            SerialWindowFrameType::Groups => WindowFrameType::Groups,
        };
    }
}

struct WithIndex<I, F, T, R> {
    _phantom: std::marker::PhantomData<(T, R)>,
    f: F,
    i: usize,
    iter: I,
}

impl<I: Iterator<Item = T>, F: FnMut(usize, T) -> R, T, R: Iterator> Iterator for WithIndex<I, F, T, R> {
    type Item = R;

    fn next(&mut self) -> Option<Self::Item> {
        let val = self.iter.next()?;
        let res = (self.f)(self.i, val);
        self.i += 1;
        return Some(res);
    }
}
