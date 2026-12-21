
// ── LZ rustc link recipe (BUG-10: lz_builtins re-exports num-bigint/num-complex) ──
// To compile & run this generated file in isolation:
//   rustc --edition 2021 --extern lz_builtins=<rlib> -L dependency=<deps_dir> -O <this_file>.rs
//   <rlib>     = liblz_builtins.rlib (build it: `cargo build -p lz_builtins`)
//   <deps_dir> = the directory containing that rlib (e.g. <workspace>/target/debug/deps)
// Omitting -L gives error[E0463] even if this program never uses BigInt/Complex.
// ─────────────────────────────────────────────────────────────────────────────────────

#[allow(unused_imports)]
#[allow(unused_variables)]
#[allow(dead_code)]
#[allow(non_snake_case)]

use std::collections::{HashMap, HashSet};
use std::any::Any;
use std::rc::Rc;
use std::sync::Arc;
use std::fmt::Debug;
use std::fmt::Display;

use lz_builtins::*;

#[derive(Debug, Clone, PartialEq)]
pub enum IrType {
    Int,
    F64,
    Str,
    Bool,
    Unit,
    Never,
    Any,
    Self_,
    Named {
        path: String,
        args: Box<Vec<IrType>>,
    },
    Opt {
        inner: Box<IrType>,
    },
    Res {
        ok: Box<IrType>,
        err: Box<IrType>,
    },
    Tuple {
        elems: Box<Vec<IrType>>,
    },
    FnType {
        params: Box<Vec<IrType>>,
        ret: Box<IrType>,
    },
    Ref {
        inner: Box<IrType>,
    },
    MutRef {
        inner: Box<IrType>,
    },
    Generic {
        name: String,
    },
    Duck {
        fields: Box<Vec<(String, IrType)>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    LitInt {
        v: i64,
        ty: IrType,
    },
    LitF64 {
        v: f64,
        ty: IrType,
    },
    LitStr {
        s: String,
        ty: IrType,
    },
    LitFStr {
        s: String,
        ty: IrType,
    },
    LitBool {
        b: bool,
        ty: IrType,
    },
    LitUnit {
        ty: IrType,
    },
    LitNone {
        ty: IrType,
    },
    Var {
        name: String,
        ty: IrType,
    },
    Call {
        callee: Box<Expr>,
        args: Box<Vec<Expr>>,
        ty: IrType,
    },
    MethodCall {
        receiver: Box<Expr>,
        method: String,
        args: Box<Vec<Expr>>,
        ty: IrType,
    },
    FieldAccess {
        base: Box<Expr>,
        field: String,
        ty: IrType,
    },
    IndexGet {
        base: Box<Expr>,
        key: Box<Expr>,
        ty: IrType,
    },
    IndexSet {
        base: Box<Expr>,
        key: Box<Expr>,
        value: Box<Expr>,
        ty: IrType,
    },
    BinOp {
        op: String,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        ty: IrType,
    },
    UnOp {
        op: String,
        operand: Box<Expr>,
        ty: IrType,
    },
    StructCtor {
        name: String,
        fields: Box<Vec<(String, Expr)>>,
        ty: IrType,
    },
    EnumCtor {
        enum_name: String,
        variant: String,
        args: Box<Vec<Expr>>,
        ty: IrType,
    },
    EnumFieldGet {
        base: Box<Expr>,
        enum_name: String,
        variants: Vec<String>,
        field: String,
        ty: IrType,
    },
    Cast {
        inner: Box<Expr>,
        target: IrType,
        ty: IrType,
    },
    MagicCall {
        magic: String,
        args: Box<Vec<Expr>>,
        ty: IrType,
    },
    IfExpr {
        cond: Box<Expr>,
        then: Box<Expr>,
        els: Box<Expr>,
        ty: IrType,
    },
    Lambda {
        params: Vec<String>,
        body: Box<Expr>,
        ty: IrType,
    },
    Pipe {
        receiver: Box<Expr>,
        callee: Box<Expr>,
        args: Box<Vec<Expr>>,
        ty: IrType,
    },
    TupleLit {
        elems: Box<Vec<Expr>>,
        ty: IrType,
    },
    ListLit {
        items: Box<Vec<Expr>>,
        ty: IrType,
    },
    BlockExpr {
        stmts: Vec<Stmt>,
        ty: IrType,
    },
    GenExpr {
        yield_of: Box<Expr>,
        ty: IrType,
    },
    Paren {
        inner: Box<Expr>,
        ty: IrType,
    },
    Range {
        end: Box<Expr>,
        inclusive: bool,
        ty: IrType,
    },
    Dict {
        pairs: Box<Vec<(Expr, Expr)>>,
        ty: IrType,
    },
    AssignExpr {
        target: Box<Expr>,
        value: Box<Expr>,
        ty: IrType,
    },
    ImplicitConvert {
        source: Box<Expr>,
        target_ty: IrType,
        ty: IrType,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum BlockIR {
    Block {
        stmts: Vec<Stmt>,
        ty: IrType,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum MaybeExpr {
    NoExpr,
    YesExpr {
        value: Expr,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum MaybeBlock {
    NoBlock,
    YesBlock {
        value: BlockIR,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum MaybeStr {
    NoStr,
    YesStr {
        value: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum MaybeIrType {
    NoTy,
    YesTy {
        value: IrType,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum MaybePattern {
    NoPat,
    YesPat {
        value: Pattern,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let {
        name: String,
        ty: IrType,
        value: Expr,
        is_mut: bool,
        is_ref: bool,
    },
    Assign {
        target: Expr,
        value: Expr,
    },
    Return {
        value: MaybeExpr,
    },
    ExprStmt {
        expr: Expr,
    },
    If {
        cond: Expr,
        then: BlockIR,
        els: MaybeBlock,
    },
    For {
        var: String,
        iter: Expr,
        guard_e: MaybeExpr,
        body: BlockIR,
        else_body: MaybeBlock,
    },
    While {
        cond: Expr,
        guard_e: MaybeExpr,
        body: BlockIR,
        else_body: MaybeBlock,
    },
    Block {
        stmts: Box<Vec<Stmt>>,
    },
    Match {
        scrutinee: Expr,
        arms: Vec<(Pattern, MaybeExpr, BlockIR)>,
    },
    Yield {
        value: Expr,
    },
    YieldFrom {
        iter: Expr,
    },
    Break,
    BreakLabel {
        label: String,
        value: MaybeExpr,
    },
    Continue,
    BlockLabel {
        label: String,
        body: BlockIR,
    },
    Defer {
        body: BlockIR,
    },
    TryCatch {
        body: BlockIR,
        catches: Vec<(MaybePattern, BlockIR)>,
        else_body: MaybeBlock,
        finally_body: MaybeBlock,
    },
    WhileLet {
        pattern: Pattern,
        expr: Expr,
        guard_e: MaybeExpr,
        body: BlockIR,
    },
    Raise {
        value: Expr,
    },
    Assert {
        cond: Expr,
    },
    TypeAlias {
        name: String,
        ty: IrType,
    },
    CheckerBlock {
        label: String,
        ps_name: MaybeStr,
    },
    Pass,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Wildcard,
    Ident {
        name: String,
    },
    RefMutIdent {
        name: String,
    },
    LitInt {
        v: i64,
    },
    LitStr {
        s: String,
    },
    LitBool {
        b: bool,
    },
    LitF64 {
        v: f64,
    },
    Tuple {
        elems: Box<Vec<Pattern>>,
    },
    List {
        elems: Box<Vec<Pattern>>,
    },
    Struct {
        name: String,
        fields: Box<Vec<(String, Pattern)>>,
    },
    Enum {
        enum_name: String,
        variant: String,
        args: Box<Vec<Pattern>>,
    },
    EnumNamed {
        enum_name: String,
        variant: String,
        fields: Box<Vec<(String, Pattern)>>,
    },
    Rest {
        name: MaybeStr,
    },
    Range {
        start: i64,
        end: i64,
        inclusive: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImplMethod {
    pub name: String,
    pub params: Vec<(String, IrType, bool, bool, bool, bool, Expr)>,
    pub ret: IrType,
    pub exc: MaybeIrType,
    pub body: Vec<Stmt>,
}

impl ImplMethod {
    fn __unapply__(&self) -> (String, Vec<(String, IrType, bool, bool, bool, bool, Expr)>, IrType, MaybeIrType, Vec<Stmt>) {
        return (self.name.clone(), self.params.clone(), self.ret.clone(), self.exc.clone(), self.body.clone());
    }

}


#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    FnDef {
        name: String,
        generics: Vec<(String, Vec<IrType>)>,
        params: Vec<(String, IrType, bool, bool, bool, bool, Expr)>,
        ret: IrType,
        exc: MaybeIrType,
        where_clause: Vec<(String, Vec<IrType>)>,
        body: Vec<Stmt>,
    },
    Const {
        name: String,
        ty: IrType,
        value: Expr,
    },
    StructDef {
        name: String,
        generics: Vec<(String, Vec<IrType>)>,
        fields: Vec<(String, IrType)>,
    },
    EnumDef {
        name: String,
        generics: Vec<(String, Vec<IrType>)>,
        variants: Vec<(String, Vec<(String, IrType)>)>,
    },
    TraitDef {
        name: String,
        generics: Vec<(String, Vec<IrType>)>,
        supertraits: Vec<IrType>,
        assoc_types: Vec<String>,
        methods: Vec<(String, Vec<IrType>, IrType, MaybeBlock)>,
    },
    DuckDef {
        name: String,
        method_count: i64,
    },
    UseStmt {
        path: Vec<String>,
        alias: MaybeStr,
        items: Vec<String>,
        is_from: bool,
    },
    TypeAlias {
        name: String,
        ty: IrType,
    },
    Impl {
        trait_: MaybeIrType,
        for_type: IrType,
        generics: Vec<(String, Vec<IrType>)>,
        where_clause: Vec<(String, Vec<IrType>)>,
        assoc_type_bindings: Vec<(String, IrType)>,
        methods: Vec<ImplMethod>,
    },
    CheckerBlock {
        name: String,
        ps_name: MaybeStr,
    },
    Test {
        name: String,
        body: Vec<Stmt>,
    },
    ScriptMain {
        body: Vec<Stmt>,
    },
    EmbedBlock {
        lang: String,
        src: String,
        tier: String,
        artifact: String,
        dir_rel: String,
        wrappers: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrModule {
    pub name: String,
    pub items: Vec<Item>,
    pub prelude: Vec<String>,
    pub version: i64,
}

impl IrModule {
    fn __unapply__(&self) -> (String, Vec<Item>, Vec<String>, i64) {
        return (self.name.clone(), self.items.clone(), self.prelude.clone(), self.version.clone());
    }

}


pub fn display_type(t: IrType) -> String {
    match t.clone() {
        IrType::Int => {
            "int".to_string().to_string()
        }
        IrType::F64 => {
            "f64".to_string().to_string()
        }
        IrType::Str => {
            "str".to_string().to_string()
        }
        IrType::Bool => {
            "bool".to_string().to_string()
        }
        IrType::Unit => {
            "()".to_string().to_string()
        }
        IrType::Never => {
            "!".to_string().to_string()
        }
        IrType::Any => {
            "?".to_string().to_string()
        }
        IrType::Self_ => {
            "Self".to_string().to_string()
        }
        IrType::Generic { name: g } => {
            g.to_string()
        }
        IrType::Named { path: p, args: a } => {
            let a = *a;
            p.to_string() + &(if (a.len() as i64) > 0i64 { "<".to_string().to_string() + &type_list(a.clone())[..] + &">".to_string().to_string()[..] } else { "".to_string().to_string() })
        }
        IrType::Opt { inner: x } => {
            let x = *x;
            "Option<".to_string().to_string() + &display_type(x.clone())[..] + &">".to_string().to_string()[..]
        }
        IrType::Res { ok: o, err: e } => {
            let o = *o;
            let e = *e;
            "Result<".to_string().to_string() + &display_type(o.clone())[..] + &", ".to_string().to_string()[..] + &display_type(e.clone())[..] + &">".to_string().to_string()[..]
        }
        IrType::Tuple { elems: es } => {
            let es = *es;
            "(".to_string().to_string() + &type_list(es.clone())[..] + &")".to_string().to_string()[..]
        }
        IrType::FnType { params: ps, ret: r } => {
            let ps = *ps;
            let r = *r;
            "fn(".to_string().to_string() + &type_list(ps.clone())[..] + &") -> ".to_string().to_string()[..] + &display_type(r.clone())[..]
        }
        IrType::Ref { inner: x } => {
            let x = *x;
            "&".to_string().to_string() + &display_type(x.clone())[..]
        }
        IrType::MutRef { inner: x } => {
            let x = *x;
            "&mut ".to_string().to_string() + &display_type(x.clone())[..]
        }
        IrType::Duck { fields: fs } => {
            let fs = *fs;
            "duck {".to_string().to_string() + &duck_fields(fs.clone())[..] + &"}".to_string().to_string()[..]
        }
    }
}

pub fn type_list(mut ts: Vec<IrType>) -> String {
    return if (ts.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = display_type(ts[0i64 as usize].clone().clone());
        if (ts.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &type_list(tail_t(ts.clone()))[..] } else { head }
    };
}

pub fn tail_t(mut ts: Vec<IrType>) -> Vec<IrType> {
    let mut out: Vec<IrType> = Vec::new();
    for idx in 1i64..(ts.len() as i64) {
        out.push(ts[idx as usize].clone().clone());
    }
    return out;
}

pub fn duck_fields(mut fs: Vec<(String, IrType)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        out = LzAdd::__add__(LzAdd::__add__(out + &(if idx > 0i64 { ", ".to_string().to_string() } else { "".to_string().to_string() }), f.0.to_string()) + &": ".to_string().to_string()[..], display_type(f.1.clone()));
    }
    return out;
}

pub fn display_expr(e: Expr) -> String {
    match e.clone() {
        Expr::LitInt { v: n, ty: t } => {
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] ".to_string().to_string()[..] + &n.to_string()[..] + &"_i64".to_string().to_string()[..]
        }
        Expr::LitF64 { v: n, ty: t } => {
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] ".to_string().to_string()[..] + &n.to_string()[..] + &"_f64".to_string().to_string()[..]
        }
        Expr::LitStr { s: s, ty: t } => {
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] \"".to_string().to_string()[..] + &s[..] + &"\"".to_string().to_string()[..]
        }
        Expr::LitFStr { s: s, ty: t } => {
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] f\"".to_string().to_string()[..] + &s[..] + &"\"".to_string().to_string()[..]
        }
        Expr::LitBool { b: b, ty: t } => {
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] ".to_string().to_string()[..] + &b.to_string()[..]
        }
        Expr::LitUnit { ty: t } => {
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] ()".to_string().to_string()[..]
        }
        Expr::LitNone { ty: t } => {
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] None".to_string().to_string()[..]
        }
        Expr::Var { name: n, ty: t } => {
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] ".to_string().to_string()[..] + &n[..]
        }
        Expr::Call { callee: c, args: a, ty: t } => {
            let c = *c;
            let a = *a;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] call ".to_string().to_string()[..] + &display_expr(c.clone())[..] + &arg_list(a.clone())[..]
        }
        Expr::MethodCall { receiver: r, method: m, args: a, ty: t } => {
            let r = *r;
            let a = *a;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] method ".to_string().to_string()[..] + &display_expr(r.clone())[..] + &".".to_string().to_string()[..] + &m[..] + &arg_list(a.clone())[..]
        }
        Expr::FieldAccess { base: b, field: f, ty: t } => {
            let b = *b;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] field ".to_string().to_string()[..] + &display_expr(b.clone())[..] + &".".to_string().to_string()[..] + &f[..]
        }
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] index ".to_string().to_string()[..] + &display_expr(b.clone())[..] + &"[".to_string().to_string()[..] + &display_expr(k.clone())[..] + &"]".to_string().to_string()[..]
        }
        Expr::IndexSet { base: b, key: k, value: v, ty: t } => {
            let b = *b;
            let k = *k;
            let v = *v;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] index_set ".to_string().to_string()[..] + &display_expr(b.clone())[..] + &"[".to_string().to_string()[..] + &display_expr(k.clone())[..] + &"] = ".to_string().to_string()[..] + &display_expr(v.clone())[..]
        }
        Expr::BinOp { op: o, lhs: l, rhs: r, ty: t } => {
            let l = *l;
            let r = *r;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] binop ".to_string().to_string()[..] + &display_expr(l.clone())[..] + &" ".to_string().to_string()[..] + &o[..] + &" ".to_string().to_string()[..] + &display_expr(r.clone())[..]
        }
        Expr::UnOp { op: o, operand: p, ty: t } => {
            let p = *p;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] unop ".to_string().to_string()[..] + &o[..] + &" ".to_string().to_string()[..] + &display_expr(p.clone())[..]
        }
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] new ".to_string().to_string()[..] + &n[..] + &field_pairs(fs.clone())[..]
        }
        Expr::EnumCtor { enum_name: en, variant: v, args: a, ty: t } => {
            let a = *a;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] ".to_string().to_string()[..] + &en[..] + &"::".to_string().to_string()[..] + &v[..] + &arg_list(a.clone())[..]
        }
        Expr::EnumFieldGet { base: b, enum_name: en, variants: vs, field: f, ty: t } => {
            let b = *b;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] field ".to_string().to_string()[..] + &display_expr(b.clone())[..] + &".".to_string().to_string()[..] + &f[..]
        }
        Expr::Cast { inner: i, target: tg, ty: t } => {
            let i = *i;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] cast ".to_string().to_string()[..] + &display_expr(i.clone())[..] + &" as ".to_string().to_string()[..] + &display_type(tg.clone())[..]
        }
        Expr::MagicCall { magic: m, args: a, ty: t } => {
            let a = *a;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] magic ".to_string().to_string()[..] + &m[..] + &arg_list(a.clone())[..]
        }
        Expr::IfExpr { cond: c, then: th, els: el, ty: t } => {
            let c = *c;
            let th = *th;
            let el = *el;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] if ".to_string().to_string()[..] + &display_expr(c.clone())[..] + &" then ".to_string().to_string()[..] + &display_expr(th.clone())[..] + &" else ".to_string().to_string()[..] + &display_expr(el.clone())[..]
        }
        Expr::Lambda { params: ps, body: b, ty: t } => {
            let b = *b;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] |".to_string().to_string()[..] + &str_join(ps.clone())[..] + &"| ".to_string().to_string()[..] + &display_expr(b.clone())[..]
        }
        Expr::Pipe { receiver: r, callee: c, args: a, ty: t } => {
            let r = *r;
            let c = *c;
            let a = *a;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] pipe ".to_string().to_string()[..] + &display_expr(r.clone())[..] + &" |> ".to_string().to_string()[..] + &display_expr(c.clone())[..] + &arg_list(a.clone())[..]
        }
        Expr::TupleLit { elems: es, ty: t } => {
            let es = *es;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] (".to_string().to_string()[..] + &expr_list(es.clone())[..] + &")".to_string().to_string()[..]
        }
        Expr::ListLit { items: xs, ty: t } => {
            let xs = *xs;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] [".to_string().to_string()[..] + &expr_list(xs.clone())[..] + &"]".to_string().to_string()[..]
        }
        Expr::BlockExpr { stmts: ss, ty: t } => {
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] block ".to_string().to_string()[..] + &block_with_ty(ss.clone(), t.clone())[..]
        }
        Expr::GenExpr { yield_of: y, ty: t } => {
            let y = *y;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] gen ".to_string().to_string()[..] + &display_expr(y.clone())[..]
        }
        Expr::Paren { inner: i, ty: t } => {
            let i = *i;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] (".to_string().to_string()[..] + &display_expr(i.clone())[..] + &")".to_string().to_string()[..]
        }
        Expr::Range { end: en, inclusive: inc, ty: t } => {
            let en = *en;
            "[".to_string().to_string() + &display_type(t)[..] + &"] <expr>".to_string().to_string()[..]
        }
        Expr::Dict { pairs: ps, ty: t } => {
            let ps = *ps;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] <expr>".to_string().to_string()[..]
        }
        Expr::AssignExpr { target: tg, value: v, ty: t } => {
            let tg = *tg;
            let v = *v;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] <expr>".to_string().to_string()[..]
        }
        Expr::ImplicitConvert { source: s, target_ty: tt, ty: t } => {
            let s = *s;
            "[".to_string().to_string() + &display_type(t.clone())[..] + &"] <expr>".to_string().to_string()[..]
        }
    }
}

pub fn arg_list(mut as_: Vec<Expr>) -> String {
    return if (as_.len() as i64) == 0i64 { "".to_string().to_string() } else { "(".to_string().to_string() + &expr_list(as_.clone())[..] + &")".to_string().to_string()[..] };
}

pub fn expr_list(mut es: Vec<Expr>) -> String {
    return if (es.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = display_expr(es[0i64 as usize].clone().clone());
        if (es.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &expr_list(tail_e(es.clone()))[..] } else { head }
    };
}

pub fn tail_e(mut es: Vec<Expr>) -> Vec<Expr> {
    let mut out: Vec<Expr> = Vec::new();
    for idx in 1i64..(es.len() as i64) {
        out.push(es[idx as usize].clone().clone());
    }
    return out;
}

pub fn field_pairs(mut fs: Vec<(String, Expr)>) -> String {
    return if (fs.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let mut out = "{ ".to_string().to_string();
        for idx in 0i64..(fs.len() as i64) {
            out = LzAdd::__add__(out + &(if idx > 0i64 { ", ".to_string().to_string() } else { "".to_string().to_string() }), pair_str(fs[idx as usize].clone().clone()));
        }
        LzAdd::__add__(out, " }".to_string().to_string())
    };
}

pub fn pair_str(p: (String, Expr)) -> String {
    return p.0 + &": ".to_string().to_string()[..] + &display_expr(p.1.clone())[..];
}

pub fn display_stmt(s: Stmt) -> String {
    match s.clone() {
        Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
            let_kw(m, r) + &n[..] + &": ".to_string()[..] + &display_type(t.clone())[..] + &" = ".to_string()[..] + &display_expr(v.clone())[..]
        }
        Stmt::Assign { target: t, value: v } => {
            display_expr(t.clone()) + &" = ".to_string()[..] + &display_expr(v.clone())[..]
        }
        Stmt::Return { value: v } => {
            match v.clone() {
                MaybeExpr::YesExpr { value: inner } => {
                    "return ".to_string().to_string() + &display_expr(inner.clone())[..]
                }
                MaybeExpr::NoExpr => {
                    "return".to_string()
                }
            }
        }
        Stmt::ExprStmt { expr: e } => {
            display_expr(e.clone())
        }
        Stmt::If { cond: c, then: t, els: e } => {
            let base: String = "if ".to_string().to_string() + &display_expr(c.clone())[..] + &" ".to_string()[..] + &block_disp(t.clone())[..];
            match e.clone() {
                MaybeBlock::YesBlock { value: es } => {
                    base.to_string() + &" else ".to_string()[..] + &block_disp(es.clone())[..]
                }
                MaybeBlock::NoBlock => {
                    base
                }
            }
        }
        Stmt::For { var: v, iter: it, guard_e: g, body: b, else_body: eb } => {
            "for ".to_string().to_string() + &v[..] + &" in ".to_string()[..] + &display_expr(it.clone())[..] + &guard_s(g.clone())[..] + &" ".to_string()[..] + &block_disp(b.clone())[..] + &else_s(eb.clone())[..]
        }
        Stmt::While { cond: c, guard_e: g, body: b, else_body: eb } => {
            "while ".to_string().to_string() + &display_expr(c.clone())[..] + &guard_s(g.clone())[..] + &" ".to_string()[..] + &block_disp(b.clone())[..] + &else_s(eb.clone())[..]
        }
        Stmt::Block { stmts: b } => {
            let b = *b;
            stmt_block(b.clone())
        }
        Stmt::Match { scrutinee: s, arms: as_ } => {
            match_block(s.clone(), as_.clone())
        }
        Stmt::Yield { value: v } => {
            "yield ".to_string().to_string() + &display_expr(v.clone())[..]
        }
        Stmt::YieldFrom { iter: it } => {
            "yield from ".to_string().to_string() + &display_expr(it.clone())[..]
        }
        Stmt::Break => {
            "break".to_string()
        }
        Stmt::BreakLabel { label: l, value: v } => {
            let base: String = "break \'".to_string().to_string() + &l[..];
            match v.clone() {
                MaybeExpr::YesExpr { value: inner } => {
                    base.to_string() + &" ".to_string()[..] + &display_expr(inner.clone())[..]
                }
                MaybeExpr::NoExpr => {
                    base
                }
            }
        }
        Stmt::Continue => {
            "continue".to_string()
        }
        Stmt::BlockLabel { label: l, body: b } => {
            "block \'".to_string().to_string() + &l[..] + &" ".to_string()[..] + &block_disp(b.clone())[..]
        }
        Stmt::Defer { body: b } => {
            "defer ".to_string().to_string() + &block_disp(b.clone())[..]
        }
        Stmt::TryCatch { body: b, catches: cs, else_body: eb, finally_body: fb } => {
            let mut out: String = "try ".to_string().to_string() + &block_disp(b.clone())[..];
            out = out.to_string() + &try_catches_str(cs.clone())[..];
            out = out.to_string() + &else_s(eb.clone())[..];
            out = out.to_string() + &finally_s(fb.clone())[..];
            out
        }
        Stmt::WhileLet { pattern: p, expr: e, guard_e: g, body: b } => {
            "while let ".to_string().to_string() + &display_pattern(p.clone())[..] + &" = ".to_string()[..] + &display_expr(e.clone())[..] + &guard_s(g.clone())[..] + &" ".to_string()[..] + &block_disp(b.clone())[..]
        }
        Stmt::CheckerBlock { label: l, ps_name: p } => {
            "block \'".to_string().to_string() + &l[..] + &"[ps:".to_string()[..] + &opt_debug(p.clone())[..] + &"]".to_string()[..]
        }
        Stmt::Raise { value: v } => {
            "<stmt>".to_string()
        }
        Stmt::Assert { cond: c } => {
            "<stmt>".to_string()
        }
        Stmt::TypeAlias { name: n, ty: t } => {
            "<stmt>".to_string()
        }
        Stmt::Pass => {
            "<stmt>".to_string()
        }
    }
}

pub fn let_kw(m: bool, r: bool) -> String {
    return (if (m && r) { "let mut ref ".to_string().to_string() } else { (if r { "let ref ".to_string().to_string() } else { (if m { "let mut ".to_string().to_string() } else { "let ".to_string().to_string() }) }) });
}

pub fn guard_s(g: MaybeExpr) -> String {
    match g.clone() {
        MaybeExpr::YesExpr { value: e } => {
            " if ".to_string().to_string() + &display_expr(e.clone())[..]
        }
        MaybeExpr::NoExpr => {
            "".to_string().to_string()
        }
    }
}

pub fn else_s(eb: MaybeBlock) -> String {
    match eb.clone() {
        MaybeBlock::YesBlock { value: b } => {
            " else ".to_string().to_string() + &block_disp(b.clone())[..]
        }
        MaybeBlock::NoBlock => {
            "".to_string().to_string()
        }
    }
}

pub fn finally_s(fb: MaybeBlock) -> String {
    match fb.clone() {
        MaybeBlock::YesBlock { value: b } => {
            " finally ".to_string().to_string() + &block_disp(b.clone())[..]
        }
        MaybeBlock::NoBlock => {
            "".to_string().to_string()
        }
    }
}

pub fn try_catches_str(mut cs: Vec<(MaybePattern, BlockIR)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(cs.len() as i64) {
        let c = cs[idx as usize].clone().clone();
        out = LzAdd::__add__(out, catch_str(c.clone()));
    }
    return out;
}

pub fn catch_str(c: (MaybePattern, BlockIR)) -> String {
    match c.0 {
        MaybePattern::YesPat { value: p } => {
            " catch(".to_string().to_string() + &display_pattern(p.clone())[..] + &") ".to_string().to_string()[..] + &block_disp(c.1.clone())[..]
        }
        MaybePattern::NoPat => {
            " catch ".to_string().to_string() + &block_disp(c.1.clone())[..]
        }
    }
}

pub fn display_pattern(p: Pattern) -> String {
    match p.clone() {
        Pattern::Wildcard => {
            "_".to_string().to_string()
        }
        Pattern::Ident { name: n } => {
            n
        }
        Pattern::RefMutIdent { name: n } => {
            "ref mut ".to_string().to_string() + &n[..]
        }
        Pattern::LitInt { v: n } => {
            n.to_string() + &"_i64".to_string().to_string()[..]
        }
        Pattern::LitStr { s: s } => {
            "\"".to_string().to_string() + &s[..] + &"\"".to_string().to_string()[..]
        }
        Pattern::LitBool { b: b } => {
            b.to_string()
        }
        Pattern::LitF64 { v: n } => {
            n.to_string() + &"_f64".to_string().to_string()[..]
        }
        Pattern::Tuple { elems: es } => {
            let es = *es;
            "(".to_string().to_string() + &pat_list(es.clone())[..] + &")".to_string().to_string()[..]
        }
        Pattern::List { elems: es } => {
            let es = *es;
            "[".to_string().to_string() + &pat_list(es.clone())[..] + &"]".to_string().to_string()[..]
        }
        Pattern::Struct { name: n, fields: fs } => {
            let fs = *fs;
            let mut fields_s = "".to_string().to_string();
            for idx in 0i64..(fs.len() as i64) {
                if idx > 0i64 {
                    fields_s = fields_s + &", ".to_string().to_string()[..];
                }
                let f = fs[idx as usize].clone().clone();
                fields_s = LzAdd::__add__(LzAdd::__add__(fields_s, f.0) + &": ".to_string().to_string()[..], display_pattern(f.1.clone()));
            }
            n.to_string() + &" { ".to_string().to_string()[..] + &fields_s[..] + &" }".to_string().to_string()[..]
        }
        Pattern::Enum { enum_name: en, variant: v, args: a } => {
            let a = *a;
            en.to_string() + &"::".to_string().to_string()[..] + &v[..] + &arg_pat_list(a.clone())[..]
        }
        Pattern::EnumNamed { enum_name: en, variant: v, fields: fs } => {
            let fs = *fs;
            let mut fields_s = " { ".to_string().to_string();
            for idx in 0i64..(fs.len() as i64) {
                if idx > 0i64 {
                    fields_s = fields_s + &", ".to_string().to_string()[..];
                }
                let f = fs[idx as usize].clone().clone();
                fields_s = LzAdd::__add__(LzAdd::__add__(fields_s, f.0) + &": ".to_string().to_string()[..], display_pattern(f.1.clone()));
            }
            en.to_string() + &"::".to_string().to_string()[..] + &v[..] + &fields_s[..] + &" }".to_string().to_string()[..]
        }
        Pattern::Rest { name: rn } => {
            match rn.clone() {
                MaybeStr::YesStr { value: n2 } => {
                    n2.to_string() + &" @ ..".to_string().to_string()[..]
                }
                MaybeStr::NoStr => {
                    "..".to_string().to_string()
                }
            }
        }
        Pattern::Range { start: st, end: en, inclusive: inc } => {
            st.to_string() + &(if inc { "..=".to_string().to_string() } else { "..".to_string().to_string() }) + &en.to_string()[..]
        }
    }
}

pub fn pat_list(mut ps: Vec<Pattern>) -> String {
    return if (ps.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = display_pattern(ps[0i64 as usize].clone().clone());
        if (ps.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &pat_list(tail_pat(ps.clone()))[..] } else { head }
    };
}

pub fn tail_pat(mut ps: Vec<Pattern>) -> Vec<Pattern> {
    let mut out: Vec<Pattern> = Vec::new();
    for idx in 1i64..(ps.len() as i64) {
        out.push(ps[idx as usize].clone().clone());
    }
    return out;
}

pub fn arg_pat_list(mut ps: Vec<Pattern>) -> String {
    return if (ps.len() as i64) == 0i64 { "".to_string().to_string() } else { "(".to_string().to_string() + &pat_list(ps.clone())[..] + &")".to_string().to_string()[..] };
}

pub fn pattern_is_list(p: Pattern) -> bool {
    match p.clone() {
        Pattern::List { elems: _ } => {
            true
        }
        Pattern::Tuple { elems: es } => {
            let es = *es;
            any_pat_is_list(es.clone())
        }
        Pattern::Struct { name: _, fields: fs } => {
            let fs = *fs;
            any_field_pat_is_list(fs.clone())
        }
        Pattern::Enum { enum_name: _, variant: _, args: as_ } => {
            let as_ = *as_;
            any_pat_is_list(as_.clone())
        }
        Pattern::EnumNamed { enum_name: _, variant: _, fields: fs } => {
            let fs = *fs;
            any_field_pat_is_list(fs.clone())
        }
        _ => {
            false
        }
    }
}

pub fn any_pat_is_list(ps: Vec<Pattern>) -> bool {
    let mut found: bool = false;
    for p in (ps).into_iter() {
        if pattern_is_list(p.clone()) { found = true } else { () }
    }
    return found;
}

pub fn any_field_pat_is_list(fs: Vec<(String, Pattern)>) -> bool {
    let mut found: bool = false;
    for f in (fs).into_iter() {
        if pattern_is_list(f.1.clone()) { found = true } else { () }
    }
    return found;
}

pub fn scrut_is_list(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: _ } => {
            (p).to_string() == ("List".to_string()).to_string() || (p).to_string() == ("Vec".to_string()).to_string() || (p).to_string() == ("Tuple".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn any_arm_pat_is_list(arms: Vec<(Pattern, MaybeExpr, BlockIR)>) -> bool {
    let mut found: bool = false;
    for arm in (arms).into_iter() {
        if pattern_is_list(arm.0.clone()) { found = true } else { () }
    }
    return found;
}

pub fn gen_match_arms(mut arms: Vec<(Pattern, MaybeExpr, BlockIR)>, fn_raises: MaybeIrType, user_fns: Vec<String>, scrut_slice: bool, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, elem_ty: MaybeIrType, mut decl: String) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(arms.len() as i64) {
        let arm = arms[idx as usize].clone().clone();
        out = LzAdd::__add__(out, gen_match_arm(arm.clone(), fn_raises.clone(), user_fns.clone(), scrut_slice, tbm.clone(), vem.clone(), elem_ty.clone(), decl.clone()));
    }
    return out;
}

pub fn list_elem_bindings(p: Pattern, elem_copy: bool) -> Vec<(String, bool)> {
    match p.clone() {
        Pattern::List { elems: es } => {
            let es = *es;
            let mut out: Vec<(String, bool)> = Vec::new();
            for idx in 0i64..(es.len() as i64) {
                match es[idx as usize].clone() {
                    Pattern::Ident { name: n } => {
                        out.push((n, !elem_copy));
                    }
                    _ => {
                        ();
                    }
                }
            }
            out
        }
        _ => {
            Vec::<(String, bool)>::new()
        }
    }
}

pub fn list_elem_ty(t: IrType) -> MaybeIrType {
    match t.clone() {
        IrType::Named { path: p, args: a } => {
            let a = *a;
            if ((p).to_string() == ("List".to_string()).to_string() || (p).to_string() == ("Vec".to_string()).to_string()) && (a.len() as i64) > 0i64 { MaybeIrType::YesTy { value: a[0i64 as usize].clone().clone() } } else { MaybeIrType::NoTy }
        }
        _ => {
            MaybeIrType::NoTy
        }
    }
}

pub fn gen_match_arm(arm: (Pattern, MaybeExpr, BlockIR), fn_raises: MaybeIrType, user_fns: Vec<String>, scrut_slice: bool, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, elem_ty: MaybeIrType, mut decl: String) -> String {
    let pat = arm.0;
    let gd = arm.1;
    let blk = arm.2;
    let pat_s = gen_pattern(pat.clone());
    let gd_s = {
match gd.clone() {
    MaybeExpr::YesExpr { value: vv } => {
        LzAdd::__add__(" if ".to_string().to_string(), gen_expr_d(vv.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()))
    }
    MaybeExpr::NoExpr => {
        "".to_string().to_string()
    }
}
    };
    let blk_s = gen_value_block(blk.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
    let elem_copy: bool = {
match elem_ty.clone() {
    MaybeIrType::YesTy { value: et } => {
        is_copy_irtype(et.clone())
    }
    MaybeIrType::NoTy => {
        true
    }
}
    };
    let mut bindings: Vec<(String, bool)> = (if scrut_slice { list_elem_bindings(pat.clone(), elem_copy) } else { Vec::<(String, bool)>::new() });
    let mut boxed: Vec<(String, bool)> = Vec::new();
    for bn in (boxed_bindings_of_pat(pat.clone(), tbm.clone(), vem.clone())).into_iter() {
        boxed.push((bn, false));
    }
    bindings.extend(boxed);
    let mut derefs = "".to_string().to_string();
    for idx in 0i64..(bindings.len() as i64) {
        let bn1 = bindings[idx as usize].clone().clone().0;
        let bn2 = bindings[idx as usize].clone().clone().0;
        if bindings[idx as usize].clone().clone().1 {
            derefs = LzAdd::__add__(LzAdd::__add__(derefs + &"    let ".to_string()[..], bn1) + &" = (*".to_string()[..], bn2) + &").clone();\n".to_string()[..];
        } else {
            derefs = LzAdd::__add__(LzAdd::__add__(derefs + &"    let ".to_string()[..], bn1) + &" = *".to_string()[..], bn2) + &";\n".to_string()[..];
        }
    }
    let arm_body_s: String = if (bindings.len() as i64) > 0i64 { ("{\n".to_string().to_string() + &derefs[..] + &blk_s[..] + &"}\n".to_string()[..]) } else { blk_s };
    return "    ".to_string().to_string() + &pat_s[..] + &gd_s[..] + &" => ".to_string().to_string()[..] + &arm_body_s[..] + &",\n".to_string().to_string()[..];
}

pub fn gen_pattern(p: Pattern) -> String {
    match p.clone() {
        Pattern::Wildcard => {
            "_".to_string().to_string()
        }
        Pattern::Ident { name: n } => {
            n
        }
        Pattern::RefMutIdent { name: n } => {
            "ref mut ".to_string().to_string() + &n[..]
        }
        Pattern::LitInt { v: n } => {
            n.to_string() + &"_i64".to_string().to_string()[..]
        }
        Pattern::LitStr { s: s } => {
            "\"".to_string().to_string() + &esc_rust(s.clone())[..] + &"\"".to_string().to_string()[..]
        }
        Pattern::LitBool { b: b } => {
            b.to_string()
        }
        Pattern::LitF64 { v: n } => {
            fmt_f64(n).to_string()
        }
        Pattern::Tuple { elems: es } => {
            let es = *es;
            "(".to_string().to_string() + &pat_list(es.clone())[..] + &")".to_string().to_string()[..]
        }
        Pattern::List { elems: es } => {
            let es = *es;
            "[".to_string().to_string() + &pat_list(es.clone())[..] + &"]".to_string().to_string()[..]
        }
        Pattern::Struct { name: n, fields: fs } => {
            let fs = *fs;
            let mut fields_s = " { ".to_string().to_string();
            for idx in 0i64..(fs.len() as i64) {
                if idx > 0i64 {
                    fields_s = fields_s + &", ".to_string().to_string()[..];
                }
                let f = fs[idx as usize].clone().clone();
                fields_s = LzAdd::__add__(LzAdd::__add__(fields_s, f.0) + &": ".to_string().to_string()[..], gen_pattern(f.1.clone()));
            }
            fields_s + &" }".to_string().to_string()[..]
        }
        Pattern::Enum { enum_name: en, variant: v, args: a } => {
            let a = *a;
            en.to_string() + &"::".to_string().to_string()[..] + &v[..] + &arg_pat_list(a.clone())[..]
        }
        Pattern::EnumNamed { enum_name: en, variant: v, fields: fs } => {
            let fs = *fs;
            let mut fields_s = " { ".to_string().to_string();
            for idx in 0i64..(fs.len() as i64) {
                if idx > 0i64 {
                    fields_s = fields_s + &", ".to_string().to_string()[..];
                }
                let f = fs[idx as usize].clone().clone();
                fields_s = LzAdd::__add__(LzAdd::__add__(fields_s, f.0) + &": ".to_string().to_string()[..], gen_pattern(f.1.clone()));
            }
            en.to_string() + &"::".to_string().to_string()[..] + &v[..] + &fields_s[..] + &" }".to_string().to_string()[..]
        }
        Pattern::Rest { name: rn } => {
            match rn.clone() {
                MaybeStr::YesStr { value: n2 } => {
                    n2.to_string() + &" @ ..".to_string().to_string()[..]
                }
                MaybeStr::NoStr => {
                    "..".to_string().to_string()
                }
            }
        }
        Pattern::Range { start: st, end: en, inclusive: inc } => {
            st.to_string() + &"_i64..".to_string().to_string()[..] + &en.to_string()[..] + &"_i64".to_string().to_string()[..]
        }
    }
}

pub fn gen_block(b: BlockIR, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, decl: String) -> String {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            if (ss.len() as i64) == 0i64 { "{\n}".to_string().to_string() } else { "{\n".to_string().to_string() + &gen_body(ss.clone(), true, "".to_string().to_string(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &"}".to_string()[..] }
        }
    }
}

pub fn gen_value_body(mut ss: Vec<Stmt>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, mut decl: String) -> String {
    let n: i64 = (ss.len() as i64);
    let auto_mut = auto_mut_names(ss.clone());
    let mut out = "".to_string().to_string();
    let mut scope = decl.clone();
    for idx in 0i64..n {
        let is_tail: bool = (idx == n - 1i64);
        if is_tail {
            match ss[idx as usize].clone().clone() {
                Stmt::ExprStmt { expr: e } => {
                    out = LzAdd::__add__(out + &"    ".to_string().to_string()[..], gen_expr_ctx(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), scope.clone())) + &"\n".to_string().to_string()[..];
                }
                _ => {
                    out = LzAdd::__add__(out + &"    ".to_string().to_string()[..], gen_stmt(ss[idx as usize].clone(), true, true, auto_mut.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), scope.clone())) + &"\n".to_string().to_string()[..];
                }
            }
        } else {
            out = LzAdd::__add__(out + &"    ".to_string().to_string()[..], gen_stmt(ss[idx as usize].clone().clone(), false, true, auto_mut.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), scope.clone())) + &"\n".to_string().to_string()[..];
        }
        scope = decl_after_stmt(ss[idx as usize].clone().clone(), scope.clone());
    }
    return out;
}

pub fn gen_value_block(b: BlockIR, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, decl: String) -> String {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            if (ss.len() as i64) == 0i64 { "{}".to_string().to_string() } else { "{\n".to_string().to_string() + &gen_value_body(ss.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &"}".to_string().to_string()[..] }
        }
    }
}

pub fn type_box_map(m: IrModule) -> Vec<(String, Vec<(String, bool)>)> {
    let mut out: Vec<(String, Vec<(String, bool)>)> = Vec::new();
    for idx in 0i64..(m.items.len() as i64) {
        match m.items[idx as usize].clone() {
            Item::EnumDef { name: en, generics: _, variants: vs } => {
                let mut flds: Vec<(String, bool)> = Vec::new();
                for j in 0i64..(vs.len() as i64) {
                    let var = vs[j as usize].clone();
                    for k in 0i64..(var.1.len() as i64) {
                        let mut fname = var.1[k as usize].clone().0;
                        let mut fkey = fname.clone();
                        if fname == "".to_string() { fkey = positional_field_key(var.0.clone(), k) } else { () }
                        flds.push((fkey, field_needs_box(var.1[k as usize].clone().1.clone(), en.clone())));
                    }
                }
                out.push((en, flds));
            }
            Item::StructDef { name: sn, generics: _, fields: fs } => {
                let mut flds: Vec<(String, bool)> = Vec::new();
                for k in 0i64..(fs.len() as i64) {
                    flds.push((fs[k as usize].clone().0, field_needs_box(fs[k as usize].clone().1.clone(), sn.clone())));
                }
                out.push((sn, flds));
            }
            _ => {
                ();
            }
        }
    }
    return out;
}

pub fn enum_variant_map(m: IrModule) -> Vec<(String, Vec<(String, Vec<String>)>)> {
    let mut out: Vec<(String, Vec<(String, Vec<String>)>)> = Vec::new();
    for idx in 0i64..(m.items.len() as i64) {
        match m.items[idx as usize].clone() {
            Item::EnumDef { name: en, generics: _, variants: vs } => {
                let mut vs_map: Vec<(String, Vec<String>)> = Vec::new();
                for j in 0i64..(vs.len() as i64) {
                    let v = vs[j as usize].clone();
                    let mut names: Vec<String> = Vec::new();
                    for k in 0i64..(v.1.len() as i64) {
                        names.push(v.1[k as usize].clone().0);
                    }
                    vs_map.push((v.0, names));
                }
                out.push((en, vs_map));
            }
            _ => {
                ();
            }
        }
    }
    return out;
}

pub fn positional_field_key(variant: String, mut idx: i64) -> String {
    return "#pos#".to_string().to_string() + &variant[..] + &"#".to_string().to_string()[..] + &idx.to_string()[..];
}

pub fn field_is_boxed(mut tbm: Vec<(String, Vec<(String, bool)>)>, type_name: String, field: String) -> bool {
    let mut found: bool = false;
    for idx in 0i64..(tbm.len() as i64) {
        if tbm[idx as usize].clone().clone().0 == type_name {
            let flds = tbm[idx as usize].clone().clone().1;
            for j in 0i64..(flds.len() as i64) {
                if flds[j as usize].clone().0 == field && flds[j as usize].clone().1 { found = true } else { () }
            }
        }
    }
    return found;
}

pub fn variant_field_order(mut vem: Vec<(String, Vec<(String, Vec<String>)>)>, enum_name: String, variant: String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for idx in 0i64..(vem.len() as i64) {
        if vem[idx as usize].clone().clone().0 == enum_name {
            let vs_map = vem[idx as usize].clone().clone().1;
            for j in 0i64..(vs_map.len() as i64) {
                if vs_map[j as usize].clone().0 == variant { out = vs_map[j as usize].clone().1 } else { () }
            }
        }
    }
    return out;
}

pub fn pat_field_bindings(p: Pattern, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> Vec<(String, String)> {
    match p.clone() {
        Pattern::EnumNamed { enum_name: en, variant: _, fields: fs } => {
            let fs = *fs;
            let mut out: Vec<(String, String)> = Vec::new();
            for idx in 0i64..(fs.len() as i64) {
                let f = fs[idx as usize].clone().clone();
                match f.1 {
                    Pattern::Ident { name: bn } => {
                        out.push((bn, f.0));
                    }
                    _ => {
                        ();
                    }
                }
            }
            out
        }
        Pattern::Struct { name: _, fields: fs } => {
            let fs = *fs;
            let mut out: Vec<(String, String)> = Vec::new();
            for idx in 0i64..(fs.len() as i64) {
                let f = fs[idx as usize].clone().clone();
                match f.1 {
                    Pattern::Ident { name: bn } => {
                        out.push((bn, f.0));
                    }
                    _ => {
                        ();
                    }
                }
            }
            out
        }
        Pattern::Enum { enum_name: en, variant: v, args: as_ } => {
            let as_ = *as_;
            let mut out: Vec<(String, String)> = Vec::new();
            let mut names: Vec<String> = variant_field_order(vem.clone(), en.clone(), v.clone());
            for idx in 0i64..(as_.len() as i64) {
                match as_[idx as usize].clone().clone() {
                    Pattern::Ident { name: bn } => {
                        if idx < (names.len() as i64) {
                            let fname = names[idx as usize].clone().to_string();
                            let mut fkey = fname.clone();
                            if fname == "".to_string() { fkey = positional_field_key(v.to_string(), idx) } else { () }
                            out.push((bn, fkey));
                        }
                    }
                    _ => {
                        ();
                    }
                }
            }
            out
        }
        _ => {
            Vec::<(String, String)>::new()
        }
    }
}

pub fn boxed_bindings_of_pat(p: Pattern, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> Vec<String> {
    let mut type_name: String = "".to_string();
    let mut pairs: Vec<(String, String)> = pat_field_bindings(p.clone(), vem.clone());
    let _ = match p.clone() {
        Pattern::EnumNamed { enum_name: en, variant: _, fields: _ } => {
            type_name = en;
        }
        Pattern::Struct { name: sn, fields: _ } => {
            type_name = sn;
        }
        Pattern::Enum { enum_name: en, variant: _, args: _ } => {
            type_name = en;
        }
        _ => {
            ()
        }
    };
    let mut out: Vec<String> = Vec::new();
    if (type_name).to_string() != ("".to_string()).to_string() {
        for idx in 0i64..(pairs.len() as i64) {
            if field_is_boxed(tbm.clone(), type_name.clone(), pairs[idx as usize].clone().clone().1.clone()) {
                out.push(pairs[idx as usize].clone().clone().0);
            }
        }
    }
    return out;
}

pub fn rust_type(t: IrType) -> String {
    match t.clone() {
        IrType::Int => {
            "i64".to_string().to_string()
        }
        IrType::F64 => {
            "f64".to_string().to_string()
        }
        IrType::Str => {
            "String".to_string().to_string()
        }
        IrType::Bool => {
            "bool".to_string().to_string()
        }
        IrType::Unit => {
            "()".to_string().to_string()
        }
        IrType::Never => {
            "!".to_string().to_string()
        }
        IrType::Any => {
            "i64".to_string().to_string()
        }
        IrType::Self_ => {
            "Self".to_string().to_string()
        }
        IrType::Generic { name: g } => {
            g.to_string()
        }
        IrType::Named { path: p, args: a } => {
            let a = *a;
            p.to_string() + &(if (a.len() as i64) > 0i64 { "<".to_string().to_string() + &type_rust_list(a.clone())[..] + &">".to_string()[..] } else { "".to_string() })
        }
        IrType::Opt { inner: x } => {
            let x = *x;
            "Option<".to_string().to_string() + &rust_type(x.clone())[..] + &">".to_string().to_string()[..]
        }
        IrType::Res { ok: o, err: e } => {
            let o = *o;
            let e = *e;
            "Result<".to_string().to_string() + &rust_type(o.clone())[..] + &", ".to_string()[..] + &rust_type(e.clone())[..] + &">".to_string().to_string()[..]
        }
        IrType::Tuple { elems: es } => {
            let es = *es;
            if (es.len() as i64) == 1i64 { "(".to_string().to_string() + &rust_type(es[0i64 as usize].clone().clone())[..] + &",)".to_string().to_string()[..] } else { "(".to_string().to_string() + &type_rust_list(es.clone())[..] + &")".to_string().to_string()[..] }
        }
        IrType::FnType { params: ps, ret: r } => {
            let ps = *ps;
            let r = *r;
            "fn(".to_string().to_string() + &type_rust_list(ps.clone())[..] + &") -> ".to_string()[..] + &rust_type(r.clone())[..]
        }
        IrType::Ref { inner: x } => {
            let x = *x;
            "&".to_string().to_string() + &rust_type(x.clone())[..]
        }
        IrType::MutRef { inner: x } => {
            let x = *x;
            "&mut ".to_string().to_string() + &rust_type(x.clone())[..]
        }
        IrType::Duck { fields: fs } => {
            let fs = *fs;
            "Box<dyn Any>".to_string().to_string()
        }
    }
}

pub fn fn_value_rust_type(t: IrType) -> String {
    match t.clone() {
        IrType::FnType { params: ps, ret: r } => {
            let ps = *ps;
            let r = *r;
            "Arc<dyn Fn(".to_string().to_string() + &fn_value_type_list(ps.clone())[..] + &") -> ".to_string().to_string()[..] + &fn_value_rust_type(r.clone())[..] + &" + Send + Sync>".to_string().to_string()[..]
        }
        _ => {
            rust_type(t.clone())
        }
    }
}

pub fn fn_value_type_list(mut ts: Vec<IrType>) -> String {
    return if (ts.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = fn_value_rust_type(ts[0i64 as usize].clone().clone());
        if (ts.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &fn_value_type_list(tail_t(ts.clone()))[..] } else { head }
    };
}

pub fn type_rust_list(mut ts: Vec<IrType>) -> String {
    return if (ts.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = rust_type(ts[0i64 as usize].clone().clone());
        if (ts.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &type_rust_list(tail_t(ts.clone()))[..] } else { head }
    };
}

pub fn generic_sig(mut gs: Vec<(String, Vec<IrType>)>) -> String {
    return if (gs.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let mut out = "<".to_string().to_string();
        for idx in 0i64..(gs.len() as i64) {
            if idx > 0i64 {
                out = LzAdd::__add__(out, ", ".to_string().to_string());
            }
            out = LzAdd::__add__(out, gs[idx as usize].clone().clone().0);
        }
        LzAdd::__add__(out, ">".to_string().to_string())
    };
}

pub fn str_join(mut xs: Vec<String>) -> String {
    return if (xs.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = xs[0i64 as usize].clone().to_string();
        if (xs.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &str_join(aj_tail(xs.clone()))[..] } else { head }
    };
}

pub fn is_result_ctor(e: Expr) -> bool {
    match e.clone() {
        Expr::Call { callee: c, args: a, ty: t } => {
            let c = *c;
            let a = *a;
            match c.clone() {
                Expr::Var { name: n, ty: t2 } => {
                    (n).to_string() == ("Ok".to_string()).to_string() || (n).to_string() == ("Err".to_string()).to_string()
                }
                _ => {
                    false
                }
            }
        }
        Expr::EnumCtor { enum_name: en, variant: v, args: a, ty: t } => {
            let a = *a;
            (en).to_string() == ("Result".to_string()).to_string() && ((v).to_string() == ("Ok".to_string()).to_string() || (v).to_string() == ("Err".to_string()).to_string())
        }
        _ => {
            false
        }
    }
}

pub fn block_tail_expr(b: BlockIR) -> MaybeExpr {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            let mut result = MaybeExpr::NoExpr;
            for si in 0i64..(ss.len() as i64) {
                match ss[si as usize].clone().clone() {
                    Stmt::ExprStmt { expr: e } => {
                        result = MaybeExpr::YesExpr { value: e };
                    }
                    _ => {
                        ();
                    }
                }
            }
            result
        }
    }
}

pub fn is_res_type(t: IrType) -> bool {
    match t.clone() {
        IrType::Res { ok: o, err: e } => {
            let o = *o;
            let e = *e;
            true
        }
        _ => {
            false
        }
    }
}

pub fn scan_result_let(mut ss: Vec<Stmt>) -> bool {
    let mut found: bool = false;
    for si in 0i64..(ss.len() as i64) {
        match ss[si as usize].clone().clone() {
            Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
                if is_res_type(t.clone()) && !is_result_ctor(v.clone()) {
                    found = true;
                }
            }
            Stmt::ExprStmt { expr: e } => {
                if is_res_type(expr_ty(e.clone())) && !is_result_ctor(e.clone()) {
                    found = true;
                }
            }
            _ => {
                ();
            }
        }
    }
    return found;
}

pub fn is_result_body(b: BlockIR) -> bool {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            let tail = block_tail_expr(b.clone());
            let tail_is_ctor: bool = {
match tail.clone() {
    MaybeExpr::YesExpr { value: e } => {
        is_result_ctor(e.clone())
    }
    _ => {
        false
    }
}
    };
            let rule1: bool = is_res_type(t.clone()) && !tail_is_ctor;
            if rule1 { true } else { scan_result_let(ss.clone()) }
        }
    }
}

pub fn scan_result_ty(mut ss: Vec<Stmt>) -> MaybeIrType {
    let mut result = MaybeIrType::NoTy;
    for si in 0i64..(ss.len() as i64) {
        match ss[si as usize].clone().clone() {
            Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
                match result.clone() {
                    MaybeIrType::NoTy => {
                        match t.clone() {
                            IrType::Res { ok: o, err: e } => {
                                let o = *o;
                                let e = *e;
                                result = MaybeIrType::YesTy { value: IrType::Res { ok: Box::new(o), err: Box::new(e) } };
                            }
                            _ => {
                                ();
                            }
                        }
                    }
                    _ => {
                        ();
                    }
                }
            }
            Stmt::ExprStmt { expr: e } => {
                match result.clone() {
                    MaybeIrType::NoTy => {
                        match expr_ty(e.clone()) {
                            IrType::Res { ok: o, err: e } => {
                                let o = *o;
                                let e = *e;
                                result = MaybeIrType::YesTy { value: IrType::Res { ok: Box::new(o), err: Box::new(e) } };
                            }
                            _ => {
                                ();
                            }
                        }
                    }
                    _ => {
                        ();
                    }
                }
            }
            _ => {
                ();
            }
        }
    }
    return result;
}

pub fn result_ty_from_body(b: BlockIR) -> MaybeIrType {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            match t.clone() {
                IrType::Res { ok: o, err: e } => {
                    let o = *o;
                    let e = *e;
                    MaybeIrType::YesTy { value: IrType::Res { ok: Box::new(o), err: Box::new(e) } }
                }
                _ => {
                    scan_result_ty(ss.clone())
                }
            }
        }
    }
}

pub fn expr_ty(e: Expr) -> IrType {
    match e.clone() {
        Expr::LitInt { v: _, ty: t } => {
            t
        }
        Expr::LitF64 { v: _, ty: t } => {
            t
        }
        Expr::LitStr { s: _, ty: t } => {
            t
        }
        Expr::LitFStr { s: _, ty: t } => {
            t
        }
        Expr::LitBool { b: _, ty: t } => {
            t
        }
        Expr::LitUnit { ty: t } => {
            t
        }
        Expr::LitNone { ty: t } => {
            t
        }
        Expr::Var { name: _, ty: t } => {
            t
        }
        Expr::Call { callee: _, args: _, ty: t } => {
            t
        }
        Expr::MethodCall { receiver: _, method: _, args: _, ty: t } => {
            t
        }
        Expr::FieldAccess { base: _, field: _, ty: t } => {
            t
        }
        Expr::IndexGet { base: _, key: _, ty: t } => {
            t
        }
        Expr::IndexSet { base: _, key: _, value: _, ty: t } => {
            t
        }
        Expr::BinOp { op: _, lhs: _, rhs: _, ty: t } => {
            t
        }
        Expr::UnOp { op: _, operand: _, ty: t } => {
            t
        }
        Expr::StructCtor { name: _, fields: _, ty: t } => {
            t
        }
        Expr::EnumCtor { enum_name: _, variant: _, args: _, ty: t } => {
            t
        }
        Expr::EnumFieldGet { base: _, enum_name: _, variants: _, field: _, ty: t } => {
            t
        }
        Expr::Cast { inner: _, target: _, ty: t } => {
            t
        }
        Expr::MagicCall { magic: _, args: _, ty: t } => {
            t
        }
        Expr::IfExpr { cond: _, then: _, els: _, ty: t } => {
            t
        }
        Expr::Lambda { params: _, body: _, ty: t } => {
            t
        }
        Expr::Pipe { receiver: _, callee: _, args: _, ty: t } => {
            t
        }
        Expr::TupleLit { elems: _, ty: t } => {
            t
        }
        Expr::ListLit { items: _, ty: t } => {
            t
        }
        Expr::BlockExpr { stmts: _, ty: t } => {
            t
        }
        Expr::GenExpr { yield_of: _, ty: t } => {
            t
        }
        Expr::Paren { inner: _, ty: t } => {
            t
        }
        Expr::Range { end: _, inclusive: _, ty: t } => {
            t
        }
        Expr::Dict { pairs: _, ty: t } => {
            t
        }
        Expr::AssignExpr { target: _, value: _, ty: t } => {
            t
        }
        Expr::ImplicitConvert { source: _, target_ty: _, ty: t } => {
            t
        }
    }
}

pub fn gen_tuple_lit(mut es: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut parts = "".to_string().to_string();
    for i in 0i64..(es.len() as i64) {
        if i > 0i64 {
            parts = parts + &", ".to_string().to_string()[..];
        }
        parts = LzAdd::__add__(parts, gen_tuple_elem(es[i as usize].clone().clone(), es.clone(), i, fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
    }
    return "(".to_string().to_string() + &parts[..] + &")".to_string().to_string()[..];
}

pub fn gen_tuple_elem(e: Expr, es: Vec<Expr>, i: i64, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::Var { name: n, ty: t } => {
            if (n).to_string() != ("self".to_string()).to_string() && is_noncopy_irtype(t.clone()) && name_used_later(n.clone(), es.clone(), i + 1i64) { gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) + &".clone()".to_string().to_string()[..] } else { gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) }
        }
        _ => {
            gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn name_used_later(n: String, mut es: Vec<Expr>, start: i64) -> bool {
    let mut found: bool = false;
    for i in start..(es.len() as i64) {
        if expr_has_var(es[i as usize].clone().clone(), n.clone()) {
            found = true;
        }
    }
    return found;
}

pub fn is_noncopy_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Int => {
            false
        }
        IrType::F64 => {
            false
        }
        IrType::Bool => {
            false
        }
        _ => {
            true
        }
    }
}

pub fn expr_has_var(e: Expr, n: String) -> bool {
    match e.clone() {
        Expr::Var { name: vn, ty: t } => {
            (vn).to_string() == (n).to_string()
        }
        Expr::MethodCall { receiver: r, method: m, args: a, ty: t } => {
            let r = *r;
            let a = *a;
            expr_has_var(r.clone(), n.clone()) || any_expr_has_var(a.clone(), n.clone())
        }
        Expr::Call { callee: c, args: a, ty: t } => {
            let c = *c;
            let a = *a;
            expr_has_var(c.clone(), n.clone()) || any_expr_has_var(a.clone(), n.clone())
        }
        Expr::FieldAccess { base: b, field: f, ty: t } => {
            let b = *b;
            expr_has_var(b.clone(), n.clone())
        }
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            expr_has_var(b.clone(), n.clone()) || expr_has_var(k.clone(), n.clone())
        }
        Expr::IndexSet { base: b, key: k, value: v, ty: t } => {
            let b = *b;
            let k = *k;
            let v = *v;
            expr_has_var(b.clone(), n.clone()) || expr_has_var(k.clone(), n.clone()) || expr_has_var(v.clone(), n.clone())
        }
        Expr::BinOp { op: o, lhs: l, rhs: r, ty: t } => {
            let l = *l;
            let r = *r;
            expr_has_var(l.clone(), n.clone()) || expr_has_var(r.clone(), n.clone())
        }
        Expr::UnOp { op: o, operand: p, ty: t } => {
            let p = *p;
            expr_has_var(p.clone(), n.clone())
        }
        Expr::TupleLit { elems: es, ty: t } => {
            let es = *es;
            any_expr_has_var(es.clone(), n.clone())
        }
        Expr::ListLit { items: xs, ty: t } => {
            let xs = *xs;
            any_expr_has_var(xs.clone(), n.clone())
        }
        Expr::Cast { inner: i, target: tg, ty: t } => {
            let i = *i;
            expr_has_var(i.clone(), n.clone())
        }
        Expr::Paren { inner: i, ty: t } => {
            let i = *i;
            expr_has_var(i.clone(), n.clone())
        }
        Expr::IfExpr { cond: c, then: th, els: el, ty: t } => {
            let c = *c;
            let th = *th;
            let el = *el;
            expr_has_var(c.clone(), n.clone()) || expr_has_var(th.clone(), n.clone()) || expr_has_var(el.clone(), n.clone())
        }
        Expr::StructCtor { name: sn, fields: fs, ty: t } => {
            let fs = *fs;
            struct_fields_have_var(fs.clone(), n.clone())
        }
        _ => {
            false
        }
    }
}

pub fn any_expr_has_var(mut es: Vec<Expr>, n: String) -> bool {
    let mut found: bool = false;
    for i in 0i64..(es.len() as i64) {
        if expr_has_var(es[i as usize].clone().clone(), n.clone()) {
            found = true;
        }
    }
    return found;
}

pub fn struct_fields_have_var(mut fs: Vec<(String, Expr)>, n: String) -> bool {
    let mut found: bool = false;
    for i in 0i64..(fs.len() as i64) {
        let f = fs[i as usize].clone().clone();
        if expr_has_var(f.1.clone(), n.clone()) {
            found = true;
        }
    }
    return found;
}

pub fn flatten_or_and(e: Expr, target_op: String) -> Vec<Expr> {
    let mut acc: Vec<Expr> = Vec::new();
    let mut cur = e;
    let mut done: bool = false;
    while !done {
        match cur.clone() {
            Expr::BinOp { op: o, lhs: l, rhs: r, ty: _ } => {
                let l = *l;
                let r = *r;
                if (o).to_string() == (target_op).to_string() {
                    acc.push(r);
                    cur = l;
                } else {
                    acc.push(cur.clone());
                    done = true;
                }
            }
            _ => {
                acc.push(cur.clone());
                done = true;
            }
        }
    }
    return acc;
}

pub fn is_range_key_expr(k: Expr) -> bool {
    match k.clone() {
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            (n).to_string() == ("Range".to_string()).to_string()
        }
        Expr::Range { end: en, inclusive: inc, ty: t } => {
            let en = *en;
            true
        }
        _ => {
            false
        }
    }
}

pub fn is_tuple_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Tuple { elems: es } => {
            let es = *es;
            true
        }
        _ => {
            false
        }
    }
}

pub fn tuple_index_of(k: Expr) -> i64 {
    match k.clone() {
        Expr::LitInt { v: n, ty: t } => {
            n
        }
        _ => {
            -1i64
        }
    }
}

pub fn tuple_elem_at(t: IrType, i: i64) -> MaybeIrType {
    match t.clone() {
        IrType::Tuple { elems: es } => {
            let es = *es;
            if i >= 0i64 && i < (es.len() as i64) { MaybeIrType::YesTy { value: es[i as usize].clone().clone() } } else { MaybeIrType::NoTy }
        }
        _ => {
            MaybeIrType::NoTy
        }
    }
}

pub fn gen_range_index_key(mut fs: Vec<(String, Expr)>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut start_s = "".to_string().to_string();
    let mut end_s = "".to_string().to_string();
    let mut has_start: bool = false;
    let mut has_end: bool = false;
    let mut incl: bool = false;
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        if f.0 == "start".to_string() {
            start_s = LzAdd::__add__("((".to_string().to_string(), gen_expr(f.1.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())) + &") as usize)".to_string().to_string()[..];
            has_start = true;
        } else { if f.0 == "end".to_string() {
            end_s = LzAdd::__add__("((".to_string().to_string(), gen_expr(f.1.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())) + &") as usize)".to_string().to_string()[..];
            has_end = true;
        } else { if f.0 == "inclusive".to_string() {
            match f.1 {
                Expr::LitBool { b: bv, ty: tv } => {
                    incl = bv;
                }
                _ => {
                    ()
                }
            }
        }}}
    }
    let dots = (if incl { "..=".to_string() } else { "..".to_string() }).to_string();
    return if has_start || has_end { start_s + &dots[..] + &end_s[..] } else { dots };
}

pub fn gen_scalar_index_key(k: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let ks = gen_expr(k.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
    return if str_contains(ks.clone(), " ".to_string().to_string()) || str_contains(ks.clone(), "(".to_string().to_string()) || str_contains(ks.clone(), ")".to_string().to_string()) { "((".to_string().to_string() + &ks[..] + &") as usize)".to_string().to_string()[..] } else { ks.to_string() + &" as usize".to_string().to_string()[..] };
}

pub fn gen_index_key_expr(k: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match k.clone() {
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            if (n).to_string() == ("Range".to_string()).to_string() { gen_range_index_key(fs.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { gen_scalar_index_key(k.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) }
        }
        _ => {
            gen_scalar_index_key(k.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn is_str_concat_ty(mut t: IrType) -> bool {
    let mut __tco_res: bool = false;
    loop {
        match t.clone() {
            IrType::Str => {
                __tco_res = true;
                break;
            }
            IrType::Ref { inner: i } => {
                let i = *i;
                let __tco_a0 = i;
                t = __tco_a0;
                continue;
            }
            IrType::MutRef { inner: i } => {
                let i = *i;
                let __tco_a01 = i;
                t = __tco_a01;
                continue;
            }
            IrType::Named { path: p, args: a } => {
                let a = *a;
                __tco_res = (p).to_string() == ("String".to_string()).to_string() || (p).to_string() == ("str".to_string()).to_string();
                break;
            }
            _ => {
                __tco_res = false;
                break;
            }
        }
    }
    return __tco_res;
}

pub fn is_ref_str_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Ref { inner: i } => {
            let i = *i;
            is_string_irtype(i.clone())
        }
        IrType::MutRef { inner: i } => {
            let i = *i;
            is_string_irtype(i.clone())
        }
        _ => {
            false
        }
    }
}

pub fn is_bool_target(t: IrType) -> bool {
    match t.clone() {
        IrType::Bool => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn is_numeric_target(t: IrType) -> bool {
    match t.clone() {
        IrType::Int => {
            true
        }
        IrType::F64 => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn is_str_target(t: IrType) -> bool {
    match t.clone() {
        IrType::Str => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn is_f64_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::F64 => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn is_numeric_or_any_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Int => {
            true
        }
        IrType::F64 => {
            true
        }
        IrType::Any => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn is_arith_or_cmp_op(o: String) -> bool {
    return if o == "+".to_string() || o == "-".to_string() || o == "*".to_string() || o == "/".to_string() || o == "%".to_string() { true } else { if o == "<".to_string() || o == "<=".to_string() || o == ">".to_string() || o == ">=".to_string() || o == "==".to_string() || o == "!=".to_string() { true } else { false } };
}

pub fn expr_is_f64_side(e: Expr) -> bool {
    return if is_f64_irtype(expr_ty(e.clone())) { true} else {
        match e.clone() {
            Expr::Cast { inner: i, target: tg, ty: t } => {
                let i = *i;
                is_f64_irtype(tg.clone())
            }
            _ => {
                false
            }
        }
    };
}

pub fn is_named_string_target(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == ("String".to_string()).to_string() || (p).to_string() == ("str".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn is_str_or_any_src(t: IrType) -> bool {
    match t.clone() {
        IrType::Any => {
            true
        }
        _ => {
            is_string_irtype(t.clone())
        }
    }
}

pub fn is_str_index_expr(e: Expr) -> bool {
    match e.clone() {
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            is_string_irtype(expr_ty(b.clone()))
        }
        _ => {
            false
        }
    }
}

pub fn gen_str_char_code(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            if is_range_key_expr(k.clone()) { "(".to_string().to_string() + &gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").parse::<i64>().unwrap()".to_string().to_string()[..] } else { "{let __cs: Vec<char> = (".to_string().to_string() + &gen_expr(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").chars().collect(); let __i = ((".to_string().to_string()[..] + &gen_expr(k.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &") as usize); __cs[__i] as i64}".to_string().to_string()[..] }
        }
        _ => {
            "(".to_string().to_string() + &gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").parse::<i64>().unwrap()".to_string().to_string()[..]
        }
    }
}

pub fn empty_list_iter_adj(e: Expr, rendered: String) -> String {
    match e.clone() {
        Expr::ListLit { items: xs, ty: t } => {
            let xs = *xs;
            if (xs.len() as i64) == 0i64 { "(Vec::<i64>::new()).into_iter()".to_string().to_string() } else { rendered }
        }
        _ => {
            rendered
        }
    }
}

pub fn is_index_get_expr(e: Expr) -> bool {
    match e.clone() {
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            true
        }
        _ => {
            false
        }
    }
}

pub fn is_cmp_op(o: String) -> bool {
    return o == "==".to_string() || o == "!=".to_string() || o == "<".to_string() || o == "<=".to_string() || o == ">".to_string() || o == ">=".to_string();
}

pub fn gen_numeric_ctx_operand(e: Expr, other: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, decl: String) -> String {
    return if is_str_index_expr(e.clone()) && is_numeric_or_any_irtype(expr_ty(other.clone())) { gen_str_char_code(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { gen_expr_d(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) };
}

pub fn is_lit_int_min(e: Expr) -> bool {
    match e.clone() {
        Expr::LitInt { v: n, ty: _ } => {
            n == i64::MIN
        }
        _ => {
            false
        }
    }
}

pub fn is_empty_list_lit(e: Expr) -> bool {
    match e.clone() {
        Expr::ListLit { items: xs, ty: _ } => {
            let xs = *xs;
            (xs.len() as i64) == 0i64
        }
        _ => {
            false
        }
    }
}

pub fn is_yes_maybe_expr(e: MaybeExpr) -> bool {
    match e.clone() {
        MaybeExpr::YesExpr { value: _ } => {
            true
        }
        MaybeExpr::NoExpr => {
            false
        }
    }
}

pub fn gen_for_guard_prefix(g: MaybeExpr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, decl: String) -> String {
    match g.clone() {
        MaybeExpr::YesExpr { value: gv } => {
            "if ".to_string().to_string() + &gen_expr_ctx(gv.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" ".to_string().to_string()[..]
        }
        MaybeExpr::NoExpr => {
            "".to_string().to_string()
        }
    }
}

pub fn gen_expr_d(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, mut decl: String) -> String {
    match e.clone() {
        Expr::LitInt { v: n, ty: t } => {
            n.to_string() + &"i64".to_string().to_string()[..]
        }
        Expr::LitF64 { v: n, ty: t } => {
            fmt_f64(n).to_string()
        }
        Expr::LitStr { s: s, ty: t } => {
            "\"".to_string().to_string() + &esc_rust(s.clone())[..] + &"\".to_string()".to_string().to_string()[..]
        }
        Expr::LitFStr { s: s, ty: t } => {
            gen_fstring(s.clone(), user_fns.clone()).to_string()
        }
        Expr::LitBool { b: b, ty: t } => {
            b.to_string()
        }
        Expr::LitUnit { ty: t } => {
            "()".to_string().to_string()
        }
        Expr::LitNone { ty: t } => {
            "None".to_string().to_string()
        }
        Expr::Var { name: n, ty: t } => {
            n.to_string()
        }
        Expr::Call { callee: c, args: a, ty: t } => {
            let c = *c;
            let a = *a;
            gen_call(c.clone(), a.clone(), t.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()).to_string()
        }
        Expr::MethodCall { receiver: r, method: m, args: a, ty: t } => {
            let r = *r;
            let a = *a;
            gen_method_call(r.clone(), m.clone(), a.clone(), t.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
        Expr::FieldAccess { base: b, field: f, ty: t } => {
            let b = *b;
            gen_expr_d(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) + &field_access_sep(b.clone())[..] + &f.to_string()[..] + &(if is_self_var(b.clone()) { ".clone()".to_string() } else { "".to_string() })
        }
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            if is_dict_irtype(expr_ty(b.clone())) { "(".to_string().to_string() + &gen_expr_d(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &").get(&".to_string().to_string()[..] + &dict_insert_key_arg(k.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").cloned().unwrap()".to_string().to_string()[..]} else {
                let idx_base = gen_expr_d(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                let bty = expr_ty(b.clone());
                let ti: i64 = tuple_index_of(k.clone());
                if is_tuple_irtype(bty.clone()) && ti >= 0i64 && !is_range_key_expr(k.clone()) {
                    let elem_t = tuple_elem_at(bty.clone(), ti);
                    let mut elem_cl = "".to_string().to_string();
                    let _ = match elem_t.clone() {
                        MaybeIrType::YesTy { value: et } => {
                            if is_index_get_expr(b.clone()) && !is_copy_irtype(et.clone()) {
                                elem_cl = ".clone()".to_string().to_string();
                            }
                        }
                        MaybeIrType::NoTy => {
                            ()
                        }
                    };
                    LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(idx_base, ".".to_string().to_string()), ti.to_string()), elem_cl)
                } else { if is_string_irtype(bty.clone()) && !is_range_key_expr(k.clone()) { LzAdd::__add__("{let __cs: Vec<char> = (".to_string().to_string(), idx_base) + &").chars().collect(); let __i = ((".to_string().to_string()[..] + &gen_expr_d(k.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &") as usize); __cs[__i].to_string()}".to_string().to_string()[..]} else {
                    let idx_key = gen_index_key_expr(k.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
                    if is_range_key_expr(k.clone()) && is_string_irtype(bty.clone()) { LzAdd::__add__(LzAdd::__add__(idx_base, "[".to_string().to_string()), idx_key) + &"].to_string()".to_string().to_string()[..]} else { if is_range_key_expr(k.clone()) && is_list_irtype(bty.clone()) { LzAdd::__add__(LzAdd::__add__(idx_base, "[".to_string().to_string()), idx_key) + &"].to_vec()".to_string().to_string()[..]} else {
                        let elem_clone = (if !(is_copy_irtype(elem_irtype(b.clone()))) { ".clone()".to_string() } else { "".to_string() }).to_string();
                        LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(idx_base, "[".to_string().to_string()), idx_key) + &"]".to_string().to_string()[..], elem_clone)
                    }}
                }}
            }
        }
        Expr::IndexSet { base: b, key: k, value: v, ty: t } => {
            let b = *b;
            let k = *k;
            let v = *v;
            gen_expr_d(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) + &"[".to_string().to_string()[..] + &gen_expr_d(k.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &"] = ".to_string().to_string()[..] + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..]
        }
        Expr::BinOp { op: o, lhs: l, rhs: r, ty: t } => {
            let l = *l;
            let r = *r;
            if (o).to_string() == ("in".to_string()).to_string() || (o).to_string() == ("not in".to_string()).to_string() || (o).to_string() == ("not_in".to_string()).to_string() {
                let not_prefix = (if ((o).to_string() == ("not in".to_string()).to_string() || (o).to_string() == ("not_in".to_string()).to_string()) { "!".to_string() } else { "".to_string() }).to_string();
                let cont_s = gen_expr_d(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                let elem_s = gen_expr_d(l.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                if is_string_irtype(expr_ty(r.clone())) { if is_string_irtype(expr_ty(l.clone())) { LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(not_prefix, cont_s), ".contains(&*(".to_string().to_string()), elem_s) + &"))".to_string().to_string()[..] } else { LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(not_prefix, cont_s), ".contains(".to_string().to_string()), elem_s) + &")".to_string().to_string()[..] } } else { if is_dict_irtype(expr_ty(r.clone())) { LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(not_prefix, cont_s), ".contains_key(&".to_string().to_string()), elem_s) + &")".to_string().to_string()[..] } else { LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(not_prefix, cont_s), ".contains(&".to_string().to_string()), elem_s) + &")".to_string().to_string()[..] } }
            } else { if (o).to_string() == ("+".to_string()).to_string() && (expr_is_listy(l.clone()) || expr_is_listy(r.clone())) { "{ let mut __cat = ".to_string().to_string() + &gen_expr_d(l.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &".clone(); __cat.extend(".to_string().to_string()[..] + &gen_expr_d(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &"); __cat }".to_string().to_string()[..]} else { if (o).to_string() == ("+".to_string()).to_string() && (is_str_concat_ty(expr_ty(l.clone())) || is_str_concat_ty(expr_ty(r.clone()))) {
                let lh_s = gen_expr_d(l.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                let rh_s = gen_expr_d(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                let mut lhs_base = lh_s.clone();
                if is_ref_str_irtype(expr_ty(l.clone())) {
                    lhs_base = LzAdd::__add__(lh_s, ".to_string()".to_string());
                } else { if is_index_get_expr(l.clone()) {
                    lhs_base = LzAdd::__add__(lh_s, ".clone()".to_string());
                }}
                if !(is_str_concat_ty(expr_ty(l.clone()))) { LzAdd::__add__(LzAdd::__add__("format!(\"{}{}\", ".to_string().to_string(), lhs_base) + &", ".to_string().to_string()[..], rh_s) + &")".to_string().to_string()[..] } else { if !(is_str_concat_ty(expr_ty(r.clone()))) { LzAdd::__add__(LzAdd::__add__(lhs_base, " + format!(\"{}\", ".to_string().to_string()), rh_s) + &").as_str()".to_string().to_string()[..] } else { LzAdd::__add__(LzAdd::__add__(lhs_base, " + &".to_string().to_string()), rh_s) + &"[..]".to_string().to_string()[..] } }
            } else { if ((o).to_string() == ("||".to_string()).to_string() || (o).to_string() == ("&&".to_string()).to_string()) {
                let chain: Vec<Expr> = flatten_or_and(e.clone(), o.clone());
                let cn = (chain.len() as i64);
                let mut parts: Vec<String> = Vec::new();
                let mut pi = cn;
                while pi > 0i64 {
                    pi -= 1i64;
                    parts.push(gen_expr_d(chain[pi as usize].clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()))
                }
                let mut out_s = "".to_string().to_string();
                let mut qi: i64 = 0i64;
                while qi < (parts.len() as i64) {
                    if qi > 0i64 {
                        out_s = LzAdd::__add__(out_s, " ".to_string().to_string()) + &o.to_string()[..] + &" ".to_string().to_string()[..];
                    }
                    out_s = LzAdd::__add__(out_s, parts[qi as usize].clone());
                    qi += 1i64;
                }
                out_s
            } else { if (o).to_string() == ("**".to_string()).to_string() {
                let pow_l = gen_expr_d(l.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                let pow_r = gen_expr_d(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                if expr_ty(l.clone()) == IrType::F64 { LzAdd::__add__(LzAdd::__add__(pow_l, ".powf(".to_string().to_string()), pow_r) + &")".to_string().to_string()[..] } else { LzAdd::__add__(LzAdd::__add__(pow_l, ".pow(".to_string().to_string()), pow_r) + &" as u32)".to_string().to_string()[..] }
            } else { if is_arith_or_cmp_op(o.clone()) && (expr_is_f64_side(l.clone()) || expr_is_f64_side(r.clone())) {
                let mix_l = gen_expr_d(l.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                let mix_r = gen_expr_d(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                if expr_is_f64_side(l.clone()) && is_numeric_or_any_irtype(expr_ty(r.clone())) && !expr_is_f64_side(r.clone()) { LzAdd::__add__(LzAdd::__add__(mix_l, " ".to_string().to_string()) + &o.to_string()[..] + &" (".to_string().to_string()[..], mix_r) + &" as f64)".to_string().to_string()[..] } else { if expr_is_f64_side(r.clone()) && is_numeric_or_any_irtype(expr_ty(l.clone())) && !expr_is_f64_side(l.clone()) { LzAdd::__add__(LzAdd::__add__("(".to_string().to_string(), mix_l) + &" as f64) ".to_string().to_string()[..] + &o.to_string()[..] + &" ".to_string().to_string()[..], mix_r) } else { LzAdd::__add__(LzAdd::__add__(mix_l, " ".to_string().to_string()) + &o.to_string()[..] + &" ".to_string().to_string()[..], mix_r) } }
            } else { if is_cmp_op(o.clone()) && (is_str_index_expr(l.clone()) || is_str_index_expr(r.clone())) { gen_numeric_ctx_operand(l.clone(), r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) + &" ".to_string().to_string()[..] + &o.to_string()[..] + &" ".to_string().to_string()[..] + &gen_numeric_ctx_operand(r.clone(), l.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] } else { gen_expr_d(l.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) + &" ".to_string().to_string()[..] + &o.to_string()[..] + &" ".to_string().to_string()[..] + &gen_expr_d(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] }}}}}}}
        }
        Expr::UnOp { op: o, operand: p, ty: t } => {
            let p = *p;
            if (o).to_string() == ("-".to_string()).to_string() && is_lit_int_min(p.clone()) { "i64::MIN".to_string().to_string()} else {
                match p.clone() {
                    Expr::LitInt { v: n, ty: nt } => {
                        if o == "-".to_string() && n < 0i64 { gen_expr_d(p.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) } else { LzAdd::__add__(LzAdd::__add__(o.to_string(), "(".to_string().to_string()), gen_expr_d(p.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())) + &")".to_string().to_string()[..] }
                    }
                    _ => {
                        LzAdd::__add__(LzAdd::__add__(o.to_string(), "(".to_string().to_string()), gen_expr_d(p.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())) + &")".to_string().to_string()[..]
                    }
                }
            }
        }
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            if (n).to_string() == ("Range".to_string()).to_string() { gen_range_ctor(fs.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { if (n).to_string() == ("Dict".to_string()).to_string() { gen_dict_ctor(fs.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { n.to_string() + &" { ".to_string().to_string()[..] + &ctor_fields_boxed(fs.clone(), n.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &" }".to_string().to_string()[..] } }
        }
        Expr::EnumCtor { enum_name: en, variant: v, args: a, ty: t } => {
            let a = *a;
            if (a.len() as i64) == 0i64 { en.to_string() + &"::".to_string().to_string()[..] + &v.to_string()[..] } else { if all_kwarg_args(a.clone()) { en.to_string() + &"::".to_string().to_string()[..] + &v.to_string()[..] + &" { ".to_string().to_string()[..] + &kwarg_pairs_str_boxed(a.clone(), en.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &" }".to_string().to_string()[..] } else { en.to_string() + &"::".to_string().to_string()[..] + &v.to_string()[..] + &"(".to_string().to_string()[..] + &expr_cs_list_boxed(a.clone(), en.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..] } }
        }
        Expr::EnumFieldGet { base: b, enum_name: en, variants: vs, field: f, ty: t } => {
            let b = *b;
            "match &".to_string().to_string() + &gen_expr_d(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" { ".to_string().to_string()[..] + &enum_field_arms(en.clone(), vs.clone(), f.clone())[..] + &"_ => unreachable!() }".to_string().to_string()[..]
        }
        Expr::Cast { inner: i, target: tg, ty: t } => {
            let i = *i;
            if is_bool_target(tg.clone()) { gen_expr_d(i.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) + &" != 0".to_string().to_string()[..] } else { if is_str_target(tg.clone()) { "format!(\"{}\", ".to_string().to_string() + &gen_expr_d(i.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &")".to_string().to_string()[..] } else { if is_numeric_target(tg.clone()) && is_str_index_expr(i.clone()) { gen_str_char_code(i.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { if is_numeric_target(tg.clone()) && is_str_or_any_src(expr_ty(i.clone())) { "(".to_string().to_string() + &gen_expr_d(i.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &").parse::<".to_string().to_string()[..] + &rust_type(tg.clone())[..] + &">().unwrap()".to_string().to_string()[..] } else { if is_named_string_target(tg.clone()) { "(".to_string().to_string() + &gen_expr_d(i.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &").to_string()".to_string().to_string()[..] } else { "(".to_string().to_string() + &gen_expr_d(i.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" as ".to_string().to_string()[..] + &rust_type(tg.clone())[..] + &")".to_string().to_string()[..] } } } } }
        }
        Expr::MagicCall { magic: m, args: a, ty: t } => {
            let a = *a;
            m.to_string() + &"(".to_string().to_string()[..] + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]
        }
        Expr::IfExpr { cond: c, then: th, els: el, ty: t } => {
            let c = *c;
            let th = *th;
            let el = *el;
            "if ".to_string().to_string() + &gen_expr_d(c.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" { ".to_string().to_string()[..] + &gen_expr_d(th.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" } else { ".to_string().to_string()[..] + &gen_expr_d(el.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" }".to_string().to_string()[..]
        }
        Expr::Lambda { params: ps, body: b, ty: t } => {
            let b = *b;
            "move |".to_string().to_string() + &str_join(ps.clone()).to_string()[..] + &"| ".to_string().to_string()[..] + &gen_expr(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..]
        }
        Expr::Pipe { receiver: r, callee: c, args: a, ty: t } => {
            let r = *r;
            let c = *c;
            let a = *a;
            gen_expr_d(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) + &".".to_string().to_string()[..] + &gen_expr_d(c.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &"(".to_string().to_string()[..] + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]
        }
        Expr::TupleLit { elems: es, ty: t } => {
            let es = *es;
            gen_tuple_lit(es.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
        Expr::ListLit { items: xs, ty: t } => {
            let xs = *xs;
            if (xs.len() as i64) == 0i64 { "vec![]".to_string().to_string() } else { "vec![".to_string().to_string() + &expr_cs_list(xs.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &"]".to_string().to_string()[..] }
        }
        Expr::BlockExpr { stmts: ss, ty: t } => {
            "{\n".to_string().to_string() + &gen_value_body(ss.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &"}".to_string()[..]
        }
        Expr::GenExpr { yield_of: y, ty: t } => {
            let y = *y;
            "gen ".to_string().to_string() + &gen_expr(y.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..]
        }
        Expr::Paren { inner: i, ty: t } => {
            let i = *i;
            "(".to_string().to_string() + &gen_expr_d(i.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &")".to_string().to_string()[..]
        }
        Expr::Range { end: en, inclusive: inc, ty: t } => {
            let en = *en;
            "0_i64..".to_string().to_string() + &gen_expr_d(en, fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..]
        }
        Expr::Dict { pairs: ps, ty: t } => {
            let ps = *ps;
            "std::collections::BTreeMap::new()".to_string().to_string()
        }
        Expr::AssignExpr { target: tg, value: v, ty: t } => {
            let tg = *tg;
            let v = *v;
            gen_recv_place(tg.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) + &" = ".to_string().to_string()[..] + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..]
        }
        Expr::ImplicitConvert { source: s, target_ty: tt, ty: t } => {
            let s = *s;
            gen_expr_d(s.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())
        }
        _ => {
            "unimplemented!".to_string().to_string()
        }
    }
}

pub fn gen_expr(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return gen_expr_d(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string());
}

pub fn display_item(i: Item) -> String {
    match i.clone() {
        Item::FnDef { name: n, generics: gs, params: ps, ret: r, exc: _rs, where_clause: wc, body: b } => {
            "fn ".to_string().to_string() + &n[..]
        }
        Item::Const { name: n, ty: t, value: v } => {
            "const ".to_string().to_string() + &n[..]
        }
        Item::StructDef { name: n, generics: gs, fields: fs } => {
            "struct ".to_string().to_string() + &n[..]
        }
        Item::EnumDef { name: n, generics: gs, variants: vs } => {
            "enum ".to_string().to_string() + &n[..]
        }
        Item::TraitDef { name: n, generics: gs, supertraits: sts, assoc_types: ats, methods: ms } => {
            "trait ".to_string().to_string() + &n[..]
        }
        Item::DuckDef { name: n, method_count: mc } => {
            "duck ".to_string().to_string() + &n[..]
        }
        Item::UseStmt { path: pth, alias: al, items: its, is_from: fr } => {
            "use ".to_string().to_string() + &str_join(pth.clone())[..]
        }
        Item::TypeAlias { name: n, ty: t } => {
            "type ".to_string().to_string() + &n[..]
        }
        Item::Impl { trait_: tr, for_type: ft, generics: gs, where_clause: wc, assoc_type_bindings: atb, methods: mns } => {
            "impl ".to_string().to_string() + &rust_type(ft.clone())[..]
        }
        Item::CheckerBlock { name: n, ps_name: p } => {
            "checker ".to_string().to_string() + &n[..]
        }
        Item::Test { name: n, body: b } => {
            "test ".to_string().to_string() + &n[..]
        }
        Item::EmbedBlock { lang: lg, src: s, tier: tr, artifact: ar, dir_rel: dr, wrappers: ws } => {
            "embed(".to_string().to_string() + &lg[..] + &", ".to_string().to_string()[..] + &tr[..] + &")".to_string().to_string()[..]
        }
        _ => {
            "item".to_string().to_string()
        }
    }
}

pub fn opt_debug(p: MaybeStr) -> String {
    match p.clone() {
        MaybeStr::YesStr { value: v } => {
            v
        }
        MaybeStr::NoStr => {
            "".to_string().to_string()
        }
    }
}

pub fn block_disp(b: BlockIR) -> String {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            "{\n".to_string().to_string() + &block_with_ty(ss.clone(), t.clone())[..] + &"}".to_string().to_string()[..]
        }
    }
}

pub fn stmt_block(mut ss: Vec<Stmt>) -> String {
    return if (ss.len() as i64) == 0i64 { "{}".to_string().to_string()} else {
        let mut out = "{\n".to_string().to_string();
        for idx in 0i64..(ss.len() as i64) {
            out = LzAdd::__add__(out, display_stmt(ss[idx as usize].clone().clone())) + &"\n".to_string().to_string()[..];
        }
        LzAdd::__add__(out, "}".to_string().to_string())
    };
}

pub fn match_block(s: Expr, mut arms: Vec<(Pattern, MaybeExpr, BlockIR)>) -> String {
    let mut out = "match ".to_string().to_string() + &display_expr(s.clone())[..] + &" {\n".to_string().to_string()[..];
    for idx in 0i64..(arms.len() as i64) {
        let arm = arms[idx as usize].clone().clone();
        let pat_s = display_pattern(arm.0.clone());
        let gd_s = {
match arm.1 {
    MaybeExpr::YesExpr { value: vv } => {
        LzAdd::__add__(" if ".to_string().to_string(), display_expr(vv.clone()))
    }
    MaybeExpr::NoExpr => {
        "".to_string().to_string()
    }
}
    };
        let blk_s = block_disp(arm.2.clone());
        out = LzAdd::__add__(LzAdd::__add__(out + &"    ".to_string().to_string()[..], pat_s) + &gd_s[..] + &" => ".to_string().to_string()[..], blk_s) + &",\n".to_string().to_string()[..];
    }
    return out + &"}".to_string().to_string()[..];
}

pub fn block_with_ty(mut ss: Vec<Stmt>, ty: IrType) -> String {
    return if (ss.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let mut out = "".to_string().to_string();
        for idx in 0i64..(ss.len() as i64) {
            out = LzAdd::__add__(out, display_stmt(ss[idx as usize].clone().clone())) + &"\n".to_string().to_string()[..];
        }
        out
    };
}

pub fn base_is_dict(b: Expr) -> bool {
    match b.clone() {
        Expr::Var { name: n, ty: t } => {
            match t.clone() {
                IrType::Named { path: p, args: a } => {
                    let a = *a;
                    (p).to_string() == ("Dict".to_string()).to_string() || (p).to_string() == ("HashMap".to_string()).to_string()
                }
                _ => {
                    false
                }
            }
        }
        _ => {
            false
        }
    }
}

pub fn gen_range_ctor(mut fs: Vec<(String, Expr)>, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut start_s = "".to_string().to_string();
    let mut end_s = "".to_string().to_string();
    let mut incl: bool = false;
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        if f.0 == "start".to_string() {
            start_s = gen_expr(f.1.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone());
        } else { if f.0 == "end".to_string() {
            end_s = gen_expr(f.1.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone());
        } else { if f.0 == "inclusive".to_string() {
            match f.1 {
                Expr::LitBool { b: bv, ty: tv } => {
                    incl = bv;
                }
                _ => {
                    incl = incl;
                }
            }
        }}}
    }
    return start_s + &(if incl { "..=".to_string().to_string() } else { "..".to_string().to_string() }) + &end_s[..];
}

pub fn gen_dict_ctor(mut fs: Vec<(String, Expr)>, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if (fs.len() as i64) == 0i64 { "std::collections::BTreeMap::new()".to_string().to_string()} else {
        let mut pairs = "".to_string().to_string();
        let mut i: i64 = 0i64;
        while LzAdd::__add__(i, 1i64) < (fs.len() as i64) {
            let k = fs[i as usize].clone().clone();
            let v = fs[((LzAdd::__add__(i, 1i64)) as usize)].clone().clone();
            pairs = pairs + &"(".to_string().to_string()[..] + &gen_expr(k.1.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone())[..] + &", ".to_string().to_string()[..] + &gen_expr(v.1.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..];
            if LzAdd::__add__(i, 2i64) < (fs.len() as i64) {
                pairs = pairs + &", ".to_string().to_string()[..];
            }
            i += 2i64;
        }
        LzAdd::__add__("std::collections::BTreeMap::from([".to_string().to_string(), pairs) + &"])".to_string().to_string()[..]
    };
}

pub fn method_call_sep(r: Expr) -> String {
    match r.clone() {
        Expr::Var { name: n, ty: t2 } => {
            if starts_upper(n.clone()) { "::".to_string().to_string() } else { ".".to_string().to_string() }
        }
        _ => {
            ".".to_string().to_string()
        }
    }
}

pub fn is_self_var(b: Expr) -> bool {
    match b.clone() {
        Expr::Var { name: n, ty: t2 } => {
            (n).to_string() == ("self".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn gen_recv_place(r: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match r.clone() {
        Expr::FieldAccess { base: b, field: f, ty: t } => {
            let b = *b;
            gen_recv_place(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) + &field_access_sep(b.clone())[..] + &f.to_string()[..]
        }
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            if is_dict_irtype(expr_ty(b.clone())) { gen_expr(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { gen_recv_place(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) + &"[".to_string().to_string()[..] + &gen_index_key_expr(k.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &"]".to_string().to_string()[..] }
        }
        _ => {
            gen_expr(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn gen_dict_place(r: Expr, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match r.clone() {
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            if is_dict_irtype(expr_ty(b.clone())) { "(".to_string().to_string() + &gen_dict_place(b.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").get_mut(&".to_string().to_string()[..] + &gen_expr(k.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone())[..] + &").unwrap()".to_string().to_string()[..] } else { gen_recv_place(r.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone()) }
        }
        _ => {
            gen_recv_place(r.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn is_struct_magic_method(m: String) -> bool {
    return if (m).to_string() == ("__add__".to_string()).to_string() || (m).to_string() == ("__sub__".to_string()).to_string() || (m).to_string() == ("__mul__".to_string()).to_string() || (m).to_string() == ("__div__".to_string()).to_string() { true } else { if (m).to_string() == ("__eq__".to_string()).to_string() || (m).to_string() == ("__ne__".to_string()).to_string() || (m).to_string() == ("__lt__".to_string()).to_string() || (m).to_string() == ("__gt__".to_string()).to_string() { true } else { if (m).to_string() == ("__le__".to_string()).to_string() || (m).to_string() == ("__ge__".to_string()).to_string() { true } else { false } } };
}

pub fn is_builtin_named_path(p: String) -> bool {
    return if (p).to_string() == ("List".to_string()).to_string() || (p).to_string() == ("Vec".to_string()).to_string() || (p).to_string() == ("Dict".to_string()).to_string() || (p).to_string() == ("HashMap".to_string()).to_string() { true } else { if (p).to_string() == ("Set".to_string()).to_string() || (p).to_string() == ("HashSet".to_string()).to_string() || (p).to_string() == ("String".to_string()).to_string() || (p).to_string() == ("str".to_string()).to_string() { true } else { if (p).to_string() == ("Option".to_string()).to_string() || (p).to_string() == ("Result".to_string()).to_string() { true } else { false } } };
}

pub fn is_user_struct_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: _a } => {
            let _a = *_a;
            !is_builtin_named_path(p.clone())
        }
        _ => {
            false
        }
    }
}

pub fn is_scalar_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Int => {
            true
        }
        IrType::F64 => {
            true
        }
        IrType::Bool => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn gen_method_call(r: Expr, m: String, a: Vec<Expr>, t: IrType, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut alias_call = "".to_string().to_string();
    let _ = match r.clone() {
        Expr::Var { name: rn, ty: rt } => {
            if is_user_fn(user_fns.clone(), m.clone()) && !is_user_fn(user_fns.clone(), rn.clone()) && !bound_lookup(user_fns.clone(), rn.clone()) {
                alias_call = m.to_string() + &"(".to_string().to_string()[..] + &call_args_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..];
            }
        }
        _ => {
            ()
        }
    };
    return if (alias_call.len() as i64) > 0i64 { alias_call } else { gen_method_call_inner(r.clone(), m.clone(), a.clone(), t.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) };
}

pub fn gen_method_call_inner(r: Expr, mut m: String, mut a: Vec<Expr>, t: IrType, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let recv0 = gen_recv_place(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
    return if is_struct_magic_method(m.clone()) && is_user_struct_irtype(expr_ty(r.clone())) {
        let recv_c = "(".to_string().to_string() + &recv0[..] + &").clone()".to_string().to_string()[..];
        let mut args_c: Vec<String> = Vec::new();
        for idx in 0i64..(a.len() as i64) {
            let arg_s = gen_expr(a[idx as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
            if is_scalar_irtype(expr_ty(a[idx as usize].clone().clone())) {
                args_c = { let mut __cat = args_c.clone(); __cat.extend(vec![arg_s.clone()]); __cat };
            } else {
                args_c = { let mut __cat = args_c.clone(); __cat.extend(vec![LzAdd::__add__("(".to_string().to_string(), arg_s) + &").clone()".to_string().to_string()[..]]); __cat };
            }
        }
        LzAdd::__add__(recv_c, ".".to_string().to_string()) + &m.to_string()[..] + &"(".to_string().to_string()[..] + &str_join(args_c.clone())[..] + &")".to_string().to_string()[..]
    } else { if ((m).to_string() == ("len".to_string()).to_string()) || ((m).to_string() == ("length".to_string()).to_string()) { "(".to_string().to_string() + &recv0[..] + &".len() as i64)".to_string().to_string()[..]} else { if (m).to_string() == ("sum".to_string()).to_string() && (a.len() as i64) == 0i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").iter().copied().sum::<i64>()".to_string().to_string()[..]} else { if (m).to_string() == ("min".to_string()).to_string() && (a.len() as i64) == 0i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").iter().min().cloned()".to_string().to_string()[..]} else { if (m).to_string() == ("max".to_string()).to_string() && (a.len() as i64) == 0i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").iter().max().cloned()".to_string().to_string()[..]} else { if (m).to_string() == ("sorted".to_string()).to_string() && (a.len() as i64) == 0i64 && is_list_irtype(expr_ty(r.clone())) { "sorted(".to_string().to_string() + &recv0[..] + &".clone())".to_string().to_string()[..]} else { if (m).to_string() == ("reversed".to_string()).to_string() && (a.len() as i64) == 0i64 && is_list_irtype(expr_ty(r.clone())) { "reversed(".to_string().to_string() + &recv0[..] + &".clone())".to_string().to_string()[..]} else { if (m).to_string() == ("to_list".to_string()).to_string() && (a.len() as i64) == 0i64 && (is_list_irtype(expr_ty(r.clone())) || is_iterator_irtype(expr_ty(r.clone()))) { if is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").clone()".to_string().to_string()[..] } else { "(".to_string().to_string() + &recv0[..] + &").collect::<Vec<_>>()".to_string().to_string()[..] }} else { if (m).to_string() == ("iter".to_string()).to_string() && (a.len() as i64) == 0i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").iter().cloned()".to_string().to_string()[..]} else { if (m).to_string() == ("map".to_string()).to_string() && (a.len() as i64) == 1i64 && is_optres_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").clone().map(".to_string().to_string()[..] + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("unwrap_or_else".to_string()).to_string() && (a.len() as i64) == 1i64 && is_optres_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").clone().unwrap_or_else(".to_string().to_string()[..] + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("expect".to_string()).to_string() && (a.len() as i64) == 1i64 && is_optres_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").clone().expect(".to_string().to_string()[..] + &dict_key_arg(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("unwrap_or".to_string()).to_string() && (a.len() as i64) == 1i64 && is_optres_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").clone().unwrap_or(".to_string().to_string()[..] + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("unwrap".to_string()).to_string() && (a.len() as i64) == 0i64 && is_optres_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").clone().unwrap()".to_string().to_string()[..]} else { if (m).to_string() == ("ok".to_string()).to_string() && (a.len() as i64) == 0i64 && is_optres_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").clone().ok()".to_string().to_string()[..]} else { if (m).to_string() == ("err".to_string()).to_string() && (a.len() as i64) == 0i64 && is_optres_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").clone().err()".to_string().to_string()[..]} else { if (m).to_string() == ("get".to_string()).to_string() && (a.len() as i64) == 1i64 && is_dict_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &".get(".to_string().to_string()[..] + &dict_key_arg(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")).cloned()".to_string().to_string()[..]} else { if (m).to_string() == ("contains".to_string()).to_string() && (a.len() as i64) == 1i64 && is_dict_irtype(expr_ty(r.clone())) { recv0.to_string() + &".contains_key(".to_string().to_string()[..] + &dict_key_arg(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("insert".to_string()).to_string() && (a.len() as i64) == 2i64 && is_dict_irtype(expr_ty(r.clone())) { recv0.to_string() + &".insert(".to_string().to_string()[..] + &dict_insert_key_arg(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &", ".to_string().to_string()[..] + &gen_expr(a[1i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("remove".to_string()).to_string() && (a.len() as i64) == 1i64 && is_dict_irtype(expr_ty(r.clone())) { recv0.to_string() + &".remove(".to_string().to_string()[..] + &dict_key_arg(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("remove".to_string()).to_string() && (a.len() as i64) == 1i64 && is_set_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").remove(&".to_string().to_string()[..] + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("filter".to_string()).to_string() && (a.len() as i64) == 1i64 && is_range_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").filter(".to_string().to_string()[..] + &filter_lambda_src(a[0i64 as usize].clone().clone(), elem_irtype(r.clone()), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").collect::<Vec<_>>()".to_string().to_string()[..]} else { if (m).to_string() == ("map".to_string()).to_string() && (a.len() as i64) == 1i64 && is_range_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").map(".to_string().to_string()[..] + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").collect::<Vec<_>>()".to_string().to_string()[..]} else { if (m).to_string() == ("filter".to_string()).to_string() && (a.len() as i64) == 1i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").iter().cloned().filter(".to_string().to_string()[..] + &filter_lambda_src(a[0i64 as usize].clone().clone(), elem_irtype(r.clone()), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").collect::<Vec<_>>()".to_string().to_string()[..]} else { if (m).to_string() == ("map".to_string()).to_string() && (a.len() as i64) == 1i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").iter().cloned().map(".to_string().to_string()[..] + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").collect::<Vec<_>>()".to_string().to_string()[..]} else { if (m).to_string() == ("fold".to_string()).to_string() && (a.len() as i64) == 2i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &".clone()).into_iter().fold(".to_string().to_string()[..] + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("join".to_string()).to_string() && (a.len() as i64) == 1i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").iter().map(|x| x.to_string()).collect::<Vec<_>>().join(".to_string().to_string()[..] + &pattern_arg_of(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("keys".to_string()).to_string() && (a.len() as i64) == 0i64 && is_dict_irtype(expr_ty(r.clone())) { recv0.to_string() + &".keys().cloned().collect::<Vec<_>>()".to_string().to_string()[..]} else { if (m).to_string() == ("values".to_string()).to_string() && (a.len() as i64) == 0i64 && is_dict_irtype(expr_ty(r.clone())) { recv0.to_string() + &".values().cloned().collect::<Vec<_>>()".to_string().to_string()[..]} else { if (m).to_string() == ("get".to_string()).to_string() && (a.len() as i64) == 1i64 && is_dict_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &".get(".to_string().to_string()[..] + &pattern_arg_of(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")).cloned()".to_string().to_string()[..]} else { if (m).to_string() == ("contains".to_string()).to_string() && (a.len() as i64) == 1i64 && (is_list_irtype(expr_ty(r.clone())) || is_set_irtype(expr_ty(r.clone()))) { "(".to_string().to_string() + &recv0[..] + &").contains(&".to_string().to_string()[..] + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("insert".to_string()).to_string() && (a.len() as i64) == 2i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").insert(((".to_string().to_string()[..] + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &") as usize), ".to_string().to_string()[..] + &gen_expr(a[1i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]} else { if (m).to_string() == ("remove".to_string()).to_string() && (a.len() as i64) == 1i64 && is_list_irtype(expr_ty(r.clone())) { "(".to_string().to_string() + &recv0[..] + &").remove(((".to_string().to_string()[..] + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &") as usize))".to_string().to_string()[..]} else {
        let name = lz_method_rename(m.clone(), r.clone());
        let args_s = if is_pattern_method(m.clone(), r.clone()) { pattern_args_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) };
        let call = LzAdd::__add__(LzAdd::__add__(gen_recv_place(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) + &method_call_sep(r.clone())[..], name) + &"(".to_string().to_string()[..], args_s) + &")".to_string().to_string()[..];
        if ((m).to_string() == ("find".to_string()).to_string() || (m).to_string() == ("rfind".to_string()).to_string()) && is_string_irtype(expr_ty(r.clone())) { LzAdd::__add__(call, ".unwrap_or(-1i64)".to_string().to_string()) } else { if is_str_returning_method(m.clone()) { LzAdd::__add__(call, ".to_string()".to_string().to_string()) } else { if (m).to_string() == ("split".to_string()).to_string() && is_list_irtype(t.clone()) { LzAdd::__add__(call, ".map(|s| s.to_string()).collect::<Vec<_>>()".to_string().to_string()) } else { call } } }
    }}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}};
}

pub fn is_list_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == ("List".to_string()).to_string() || (p).to_string() == ("Vec".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn expr_is_listy(e: Expr) -> bool {
    match e.clone() {
        Expr::ListLit { items: _, ty: _ } => {
            true
        }
        _ => {
            is_list_irtype(expr_ty(e.clone()))
        }
    }
}

pub fn is_range_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == ("Range".to_string()).to_string() || (p).to_string() == ("RangeInclusive".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn elem_irtype(r: Expr) -> IrType {
    match expr_ty(r.clone()) {
        IrType::Named { path: p, args: ar } => {
            let ar = *ar;
            if (ar.len() as i64) > 0i64 { ar[0i64 as usize].clone().clone() } else { if (p).to_string() == ("Range".to_string()).to_string() || (p).to_string() == ("RangeInclusive".to_string()).to_string() { IrType::Int } else { IrType::Any } }
        }
        _ => {
            IrType::Any
        }
    }
}

pub fn is_copy_elem(t: IrType) -> bool {
    match t.clone() {
        IrType::Int => {
            true
        }
        IrType::F64 => {
            true
        }
        IrType::Bool => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn amp_join(mut ps: Vec<String>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(ps.len() as i64) {
        if idx > 0i64 {
            out = out + &", ".to_string().to_string()[..];
        }
        out = out + &"&".to_string().to_string()[..] + &ps[idx as usize].clone().to_string()[..];
    }
    return out;
}

pub fn filter_lambda_src(e: Expr, elem: IrType, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::Lambda { params: ps, body: b, ty: t } => {
            let b = *b;
            if is_copy_elem(elem.clone()) { "move |".to_string().to_string() + &amp_join(ps.clone())[..] + &"| ".to_string().to_string()[..] + &gen_expr(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] } else { gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) }
        }
        _ => {
            gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn lz_method_rename(mut m: String, r: Expr) -> String {
    return if (m).to_string() == ("length".to_string()).to_string() { "len".to_string().to_string() } else { if (m).to_string() == ("to_lower".to_string()).to_string() || (m).to_string() == ("lower".to_string()).to_string() { "to_lowercase".to_string().to_string() } else { if (m).to_string() == ("to_upper".to_string()).to_string() || (m).to_string() == ("upper".to_string()).to_string() { "to_uppercase".to_string().to_string() } else { if (m).to_string() == ("contains".to_string()).to_string() && is_dict_irtype(expr_ty(r.clone())) { "contains_key".to_string().to_string() } else { if (m).to_string() == ("flat_map".to_string()).to_string() && is_optres_irtype(expr_ty(r.clone())) { "and_then".to_string().to_string() } else { if ((m).to_string() == ("find".to_string()).to_string() || (m).to_string() == ("rfind".to_string()).to_string()) && is_string_irtype(expr_ty(r.clone())) { if (m).to_string() == ("find".to_string()).to_string() { "lz_find".to_string().to_string() } else { "lz_rfind".to_string().to_string() } } else { if (m).to_string() == ("add".to_string()).to_string() && is_set_irtype(expr_ty(r.clone())) { "insert".to_string().to_string() } else { if (m).to_string() == ("slice".to_string()).to_string() && (is_string_irtype(expr_ty(r.clone())) || is_list_irtype(expr_ty(r.clone()))) { "lz_slice".to_string().to_string() } else { m.to_string() } } } } } } } };
}

pub fn is_optres_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Opt { inner: i } => {
            let i = *i;
            true
        }
        IrType::Res { ok: o, err: e } => {
            let o = *o;
            let e = *e;
            true
        }
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == ("Option".to_string()).to_string() || (p).to_string() == ("Result".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn is_set_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == ("Set".to_string()).to_string() || (p).to_string() == ("HashSet".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn is_dict_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == ("Dict".to_string()).to_string() || (p).to_string() == ("HashMap".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn is_iterator_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == ("Iterator".to_string()).to_string() || (p).to_string() == ("Range".to_string()).to_string() || (p).to_string() == ("RangeInclusive".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn is_str_returning_method(m: String) -> bool {
    return ((m).to_string() == ("trim".to_string()).to_string()) || ((m).to_string() == ("trim_start".to_string()).to_string()) || ((m).to_string() == ("trim_end".to_string()).to_string()) || ((m).to_string() == ("replace".to_string()).to_string());
}

pub fn is_pattern_method(m: String, r: Expr) -> bool {
    return if ((m).to_string() == ("split".to_string()).to_string()) || ((m).to_string() == ("starts_with".to_string()).to_string()) || ((m).to_string() == ("ends_with".to_string()).to_string()) || ((m).to_string() == ("replace".to_string()).to_string()) || ((m).to_string() == ("find".to_string()).to_string()) || ((m).to_string() == ("rfind".to_string()).to_string()) { true } else { if (m).to_string() == ("contains".to_string()).to_string() { is_string_irtype(expr_ty(r.clone())) } else { false } };
}

pub fn pattern_args_list(mut es: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if (es.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = pattern_arg_of(es[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
        if (es.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &pattern_args_list(ec_tail(es.clone()), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] } else { head }
    };
}

pub fn pattern_arg_of(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::LitStr { s: sv, ty: t } => {
            "\"".to_string().to_string() + &esc_rust(sv.clone())[..] + &"\"".to_string().to_string()[..]
        }
        _ => {
            gen_kwarg_value(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn dict_key_arg(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::LitStr { s: sv, ty: t } => {
            "\"".to_string().to_string() + &esc_rust(sv.clone())[..] + &"\"".to_string().to_string()[..]
        }
        _ => {
            "&".to_string().to_string() + &gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..]
        }
    }
}

pub fn dict_insert_key_arg(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let base = {
match e.clone() {
    Expr::LitStr { s: sv, ty: t } => {
        LzAdd::__add__("\"".to_string().to_string(), esc_rust(sv.clone())) + &"\"".to_string().to_string()[..]
    }
    _ => {
        gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
    }
}
    };
    return if is_string_irtype(expr_ty(e.clone())) { base + &".to_string()".to_string().to_string()[..] } else { base };
}

pub fn is_heap_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Str => {
            true
        }
        IrType::Opt { inner: i } => {
            let i = *i;
            true
        }
        IrType::Res { ok: o, err: e } => {
            let o = *o;
            let e = *e;
            true
        }
        IrType::Named { path: p, args: a } => {
            let a = *a;
            true
        }
        IrType::Tuple { elems: es } => {
            let es = *es;
            !all_copy_irtype(es.clone())
        }
        _ => {
            false
        }
    }
}

pub fn is_copy_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Int => {
            true
        }
        IrType::F64 => {
            true
        }
        IrType::Bool => {
            true
        }
        IrType::Unit => {
            true
        }
        IrType::Never => {
            true
        }
        IrType::Ref { inner: i } => {
            let i = *i;
            true
        }
        IrType::MutRef { inner: i } => {
            let i = *i;
            true
        }
        IrType::Tuple { elems: es } => {
            let es = *es;
            all_copy_irtype(es.clone())
        }
        _ => {
            false
        }
    }
}

pub fn all_copy_irtype(mut ts: Vec<IrType>) -> bool {
    return if (ts.len() as i64) == 0i64 { true } else { is_copy_irtype(ts[0i64 as usize].clone().clone()) && all_copy_irtype(tail_t(ts.clone())) };
}

pub fn is_place_expr(e: Expr) -> bool {
    match e.clone() {
        Expr::Var { name: n, ty: t } => {
            true
        }
        Expr::FieldAccess { base: b, field: f, ty: t } => {
            let b = *b;
            true
        }
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            true
        }
        Expr::EnumFieldGet { base: b, enum_name: en, variants: vs, field: f, ty: t } => {
            let b = *b;
            true
        }
        _ => {
            false
        }
    }
}

pub fn call_arg_src(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if is_place_expr(e.clone()) && is_clone_place_ty(expr_ty(e.clone())) { gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) + &".clone()".to_string().to_string()[..] } else { gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) };
}

pub fn is_clone_place_ty(t: IrType) -> bool {
    match t.clone() {
        IrType::Any => {
            true
        }
        _ => {
            is_heap_irtype(t.clone())
        }
    }
}

pub fn call_args_list(mut a: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if (a.len() as i64) == 0i64 { String::new()} else {
        let head = call_arg_src(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
        if (a.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &call_args_list(ec_tail(a.clone()), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] } else { head }
    };
}

pub fn gen_default_call(mut n: String, mut a: Vec<Expr>, total: i64, defc: i64, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let required: i64 = total - defc;
    let mut parts: Vec<String> = Vec::new();
    for idx in 0i64..(a.len() as i64) {
        let s = call_arg_src(a[idx as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
        if idx < required { parts.push(s.clone()) } else { parts.push(LzAdd::__add__("Some(".to_string().to_string(), s) + &")".to_string().to_string()[..]) }
    }
    while (parts.len() as i64) < total {
        parts.push("None".to_string().to_string())
    }
    return n.to_string() + &"(".to_string().to_string()[..] + &str_join_commas(parts.clone())[..] + &")".to_string().to_string()[..];
}

pub fn str_join_commas(mut parts: Vec<String>) -> String {
    let mut out = String::new();
    for idx in 0i64..(parts.len() as i64) {
        if idx > 0i64 {
            out = out + &", ".to_string().to_string()[..];
        }
        out = out + &parts[idx as usize].clone().to_string()[..];
    }
    return out;
}

pub fn field_access_sep(b: Expr) -> String {
    return method_call_sep(b.clone());
}

pub fn starts_upper(s: String) -> bool {
    let mut cs: Vec<String> = str_chars(s.clone());
    return if (cs.len() as i64) == 0i64 { false} else {
        let c = cs[0i64 as usize].clone().to_string();
        (c == "A".to_string()) || (c == "B".to_string()) || (c == "C".to_string()) || (c == "D".to_string()) || (c == "E".to_string()) || (c == "F".to_string()) || (c == "G".to_string()) || (c == "H".to_string()) || (c == "I".to_string()) || (c == "J".to_string()) || (c == "K".to_string()) || (c == "L".to_string()) || (c == "M".to_string()) || (c == "N".to_string()) || (c == "O".to_string()) || (c == "P".to_string()) || (c == "Q".to_string()) || (c == "R".to_string()) || (c == "S".to_string()) || (c == "T".to_string()) || (c == "U".to_string()) || (c == "V".to_string()) || (c == "W".to_string()) || (c == "X".to_string()) || (c == "Y".to_string()) || (c == "Z".to_string())
    };
}

pub fn comp_macro_kind(n: String) -> String {
    return if ((n).to_string() == ("comp!".to_string()).to_string()) || ((n).to_string() == ("comp_outer!".to_string()).to_string()) || ((n).to_string() == ("comp_mid!".to_string()).to_string()) || ((n).to_string() == ("comp_leaf!".to_string()).to_string()) { "vec".to_string().to_string() } else { if ((n).to_string() == ("dict_comp!".to_string()).to_string()) || ((n).to_string() == ("dict_comp_outer!".to_string()).to_string()) || ((n).to_string() == ("dict_comp_mid!".to_string()).to_string()) || ((n).to_string() == ("dict_comp_leaf!".to_string()).to_string()) { "dict".to_string().to_string() } else { if ((n).to_string() == ("set_comp!".to_string()).to_string()) || ((n).to_string() == ("set_comp_outer!".to_string()).to_string()) || ((n).to_string() == ("set_comp_mid!".to_string()).to_string()) || ((n).to_string() == ("set_comp_leaf!".to_string()).to_string()) { "set".to_string().to_string() } else { "none".to_string().to_string() } } };
}

pub fn is_comp_macro(n: String) -> bool {
    return (comp_macro_kind(n.clone())).to_string() != ("none".to_string()).to_string();
}

pub fn is_comp_chain_node(n: String) -> bool {
    return ((n).to_string() == ("comp_outer!".to_string()).to_string()) || ((n).to_string() == ("comp_mid!".to_string()).to_string()) || ((n).to_string() == ("comp_leaf!".to_string()).to_string()) || ((n).to_string() == ("dict_comp_outer!".to_string()).to_string()) || ((n).to_string() == ("dict_comp_mid!".to_string()).to_string()) || ((n).to_string() == ("dict_comp_leaf!".to_string()).to_string()) || ((n).to_string() == ("set_comp_outer!".to_string()).to_string()) || ((n).to_string() == ("set_comp_mid!".to_string()).to_string()) || ((n).to_string() == ("set_comp_leaf!".to_string()).to_string());
}

pub fn comp_collect_ty_of(n: String) -> String {
    let k: String = comp_macro_kind(n.clone());
    return if (k).to_string() == ("dict".to_string()).to_string() { "std::collections::HashMap<_,_>".to_string().to_string() } else { if (k).to_string() == ("set".to_string()).to_string() { "std::collections::HashSet<_>".to_string().to_string() } else { "Vec<_>".to_string().to_string() } };
}

pub fn gen_comp_macro(n: String, mut a: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if (a.len() as i64) < 2i64 { "vec![]".to_string().to_string()} else {
        let lambda_s = gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
        let iter_e = a[1i64 as usize].clone().clone();
        let iter_s = gen_expr(iter_e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
        let iter_m = if is_string_irtype(expr_ty(iter_e.clone())) { ".chars()".to_string().to_string() } else { ".into_iter()".to_string().to_string() };
        let is_leaf: bool = ((n).to_string() == ("comp_leaf!".to_string()).to_string()) || ((n).to_string() == ("dict_comp_leaf!".to_string()).to_string()) || ((n).to_string() == ("set_comp_leaf!".to_string()).to_string());
        let is_single: bool = ((n).to_string() == ("comp!".to_string()).to_string()) || ((n).to_string() == ("dict_comp!".to_string()).to_string()) || ((n).to_string() == ("set_comp!".to_string()).to_string());
        let op = if is_leaf || is_single { "map".to_string().to_string() } else { "flat_map".to_string().to_string() };
        let mut base = LzAdd::__add__(LzAdd::__add__("(".to_string().to_string(), iter_s) + &")".to_string()[..], iter_m);
        if (a.len() as i64) >= 3i64 {
            base = LzAdd::__add__(base, ".filter(".to_string().to_string()) + &filter_lambda_src(a[2i64 as usize].clone().clone(), elem_irtype(iter_e.clone()), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..];
        }
        base = LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(base, ".".to_string().to_string()), op) + &"(".to_string().to_string()[..], lambda_s) + &")".to_string().to_string()[..];
        let is_mid_or_leaf: bool = ((n).to_string() == ("comp_mid!".to_string()).to_string()) || ((n).to_string() == ("comp_leaf!".to_string()).to_string()) || ((n).to_string() == ("dict_comp_mid!".to_string()).to_string()) || ((n).to_string() == ("dict_comp_leaf!".to_string()).to_string()) || ((n).to_string() == ("set_comp_mid!".to_string()).to_string()) || ((n).to_string() == ("set_comp_leaf!".to_string()).to_string());
        if is_mid_or_leaf { base } else { LzAdd::__add__(base, ".collect::<".to_string().to_string()) + &comp_collect_ty_of(n.clone())[..] + &">()".to_string().to_string()[..] }
    };
}

pub fn gen_call(c: Expr, mut a: Vec<Expr>, t: IrType, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match c.clone() {
        Expr::Var { name: n, ty: t2 } => {
            let pk = pack_lookup(user_fns.clone(), n.clone());
            if (pack_kind(pk.clone())).to_string() != ("".to_string()).to_string() { gen_pack_call(n.clone(), a.clone(), pk.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { if !(is_user_fn(user_fns.clone(), n.clone())) { if (n).to_string() == ("print".to_string()).to_string() { "println!(".to_string().to_string() + &print_fmt(a.clone())[..] + &print_args_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..] } else { if (n).to_string() == ("panic".to_string()).to_string() || (n).to_string() == ("panic!".to_string()).to_string() { "panic!(\"{:?}\", ".to_string().to_string() + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..] } else { if (n).to_string() == ("len".to_string()).to_string() { "(".to_string().to_string() + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &".len() as i64)".to_string().to_string()[..] } else { if (n).to_string() == ("set!".to_string()).to_string() { "std::collections::HashSet::from([".to_string().to_string() + &expr_cs_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &"])".to_string().to_string()[..] } else { if (n).to_string() == ("sorted".to_string()).to_string() && (a.len() as i64) == 1i64 { "{ let mut _tmp = ".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &".clone(); _tmp.sort(); _tmp }".to_string().to_string()[..] } else { if (n).to_string() == ("reversed".to_string()).to_string() && (a.len() as i64) == 1i64 { "{ let mut _tmp = ".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &".clone(); _tmp.reverse(); _tmp }".to_string().to_string()[..] } else { if (n).to_string() == ("min".to_string()).to_string() && (a.len() as i64) == 1i64 { "(&".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").iter().min().cloned()".to_string().to_string()[..] } else { if (n).to_string() == ("max".to_string()).to_string() && (a.len() as i64) == 1i64 { "(&".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").iter().max().cloned()".to_string().to_string()[..] } else { if (n).to_string() == ("sum".to_string()).to_string() && (a.len() as i64) == 1i64 { gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) + &".iter().copied().sum::<i64>()".to_string().to_string()[..] } else { if (n).to_string() == ("abs".to_string()).to_string() && (a.len() as i64) == 1i64 { "lz_abs(".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..] } else { if (n).to_string() == ("zip".to_string()).to_string() && (a.len() as i64) == 2i64 { "(".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").into_iter().zip((".to_string().to_string()[..] + &gen_expr(a[1i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").into_iter()).collect::<Vec<_>>()".to_string().to_string()[..] } else { if (n).to_string() == ("Dict".to_string()).to_string() && (a.len() as i64) == 0i64 { "std::collections::BTreeMap::new()".to_string().to_string() } else { if (n).to_string() == ("Set".to_string()).to_string() && (a.len() as i64) == 0i64 { "std::collections::HashSet::new()".to_string().to_string() } else { if is_struct_ctor(n.clone(), a.clone(), t.clone()) { n.to_string() + &" { ".to_string().to_string()[..] + &kwarg_pairs_str(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &" }".to_string().to_string()[..] } else { if is_dict_kwarg_ctor(n.clone(), a.clone()) { gen_dict_kwarg_ctor(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { if is_set_kwarg_ctor(n.clone(), a.clone()) { gen_set_kwarg_ctor(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { if is_comp_macro(n.clone()) { gen_comp_macro(n.clone(), a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { if is_cast_call(n.clone(), a.clone()) { gen_cast_call(n.clone(), a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { if ((n).to_string() == ("assert_eq!".to_string()).to_string() || (n).to_string() == ("assert_ne!".to_string()).to_string()) && (a.len() as i64) == 2i64 && (is_str_index_expr(a[0i64 as usize].clone().clone()) || is_str_index_expr(a[1i64 as usize].clone().clone())) { n.to_string() + &"(".to_string().to_string()[..] + &gen_numeric_ctx_operand(a[0i64 as usize].clone().clone(), a[1i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())[..] + &", ".to_string().to_string()[..] + &gen_numeric_ctx_operand(a[1i64 as usize].clone().clone(), a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())[..] + &")".to_string().to_string()[..] } else { n.to_string() + &"(".to_string().to_string()[..] + &call_args_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..] } } } } } } } } } } } } } } } } } } } } else { if dfc_lookup_total(user_fns.clone(), n.clone()) >= 0i64 { gen_default_call(n.clone(), a.clone(), dfc_lookup_total(user_fns.clone(), n.clone()), dfc_lookup_defc(user_fns.clone(), n.clone()), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { n.to_string() + &"(".to_string().to_string()[..] + &call_args_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..] } } }
        }
        _ => {
            gen_expr(c.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) + &"(".to_string().to_string()[..] + &call_args_list(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]
        }
    }
}

pub fn is_struct_ctor(n: String, a: Vec<Expr>, t: IrType) -> bool {
    return starts_upper(n.clone()) && all_kwarg_args(a.clone()) && irtype_named_path(t.clone(), n.clone());
}

pub fn gen_pack_call(n: String, mut a: Vec<Expr>, pk: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let vi: i64 = pack_idx(pk.clone());
    let ts: Vec<String> = pack_types(pk.clone());
    let kind: String = pack_kind(pk.clone());
    return if (kind).to_string() == ("H".to_string()).to_string() {
        let mut items = "".to_string().to_string();
        let mut hj: i64 = 0i64;
        while hj < (a.len() as i64) {
            if hj > 0i64 {
                items = LzAdd::__add__(items, ", ".to_string().to_string());
            }
            items.push_str(&gen_expr(a[hj as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
            hj += 1i64;
        }
        LzAdd::__add__(n.to_string() + &"(&[".to_string().to_string()[..], items) + &"])".to_string().to_string()[..]
    } else { gen_pack_call_tuple(n.clone(), a.clone(), vi, ts.clone(), kind.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())};
}

pub fn gen_pack_call_tuple(n: String, mut a: Vec<Expr>, vi: i64, mut ts: Vec<String>, kind: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut head = "".to_string().to_string();
    let mut hi: i64 = 0i64;
    while hi < vi && hi < (a.len() as i64) {
        if hi > 0i64 {
            head.push_str(&", ".to_string().to_string());
        }
        head.push_str(&gen_expr(a[hi as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
        hi += 1i64;
    }
    let mut fields: Vec<String> = Vec::new();
    if (kind).to_string() == ("T".to_string()).to_string() {
        while hi < (a.len() as i64) {
            fields.push(gen_expr(a[hi as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
            hi += 1i64;
        }
    } else {
        let mut fi: i64 = 0i64;
        while hi < (a.len() as i64) && fi < (ts.len() as i64) {
            fields.push(gen_expr(a[hi as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
            hi += 1i64;
            fi += 1i64;
        }
        let mut boxes = "".to_string().to_string();
        while hi < (a.len() as i64) {
            if (boxes.len() as i64) > 0i64 {
                boxes = LzAdd::__add__(boxes, ", ".to_string().to_string());
            }
            boxes = boxes + &"Box::new(".to_string().to_string()[..] + &gen_expr(a[hi as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..];
            hi += 1i64;
        }
        fields.push(LzAdd::__add__("vec![".to_string().to_string(), boxes) + &"]".to_string().to_string()[..])
    }
    let mut inner = "".to_string().to_string();
    for idx in 0i64..(fields.len() as i64) {
        if idx > 0i64 {
            inner = inner + &", ".to_string().to_string()[..];
        }
        inner = inner + &fields[idx as usize].clone().to_string()[..];
    }
    let tuple_s = if (fields.len() as i64) == 1i64 { ("(".to_string().to_string() + &inner[..] + &",)".to_string().to_string()[..]) } else { ("(".to_string().to_string() + &inner[..] + &")".to_string().to_string()[..]) };
    return if (head.len() as i64) > 0i64 { n.to_string() + &"(".to_string().to_string()[..] + &head[..] + &", ".to_string().to_string()[..] + &tuple_s[..] + &")".to_string().to_string()[..] } else { n.to_string() + &"(".to_string().to_string()[..] + &tuple_s[..] + &")".to_string().to_string()[..] };
}

pub fn is_user_fn(mut user_fns: Vec<String>, n: String) -> bool {
    let mut found: bool = false;
    for idx in 0i64..(user_fns.len() as i64) {
        if (user_fns[idx as usize].clone()).to_string() == (n).to_string() {
            found = true;
        }
    }
    return found;
}

pub fn is_dict_kwarg_ctor(n: String, a: Vec<Expr>) -> bool {
    return ((n).to_string() == ("Dict".to_string()).to_string() || (n).to_string() == ("HashMap".to_string()).to_string() || (n).to_string() == ("dict".to_string()).to_string()) && all_kwarg_args(a.clone());
}

pub fn is_set_kwarg_ctor(n: String, a: Vec<Expr>) -> bool {
    return ((n).to_string() == ("Set".to_string()).to_string() || (n).to_string() == ("HashSet".to_string()).to_string() || (n).to_string() == ("set".to_string()).to_string()) && all_kwarg_args(a.clone());
}

pub fn gen_dict_kwarg_ctor(a: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return "std::collections::BTreeMap::from([".to_string().to_string() + &dict_kwarg_pairs_str(a.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &"])".to_string().to_string()[..];
}

pub fn gen_set_kwarg_ctor(mut a: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(a.len() as i64) {
        if idx > 0i64 {
            out = out + &", ".to_string().to_string()[..];
        }
        out = LzAdd::__add__(out, dict_kwarg_value_of(a[idx as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
    }
    return "std::collections::HashSet::from([".to_string().to_string() + &out[..] + &"])".to_string().to_string()[..];
}

pub fn dict_kwarg_pairs_str(mut a: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(a.len() as i64) {
        if idx > 0i64 {
            out = out + &", ".to_string().to_string()[..];
        }
        out = LzAdd::__add__(out, dict_kwarg_pair_of(a[idx as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
    }
    return out;
}

pub fn dict_kwarg_pair_of(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            "(".to_string().to_string() + &"\"".to_string().to_string()[..] + &esc_rust(kwarg_name_of(fs.clone()))[..] + &"\".to_string(), ".to_string().to_string()[..] + &kwarg_value_of(fs.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..]
        }
        _ => {
            gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn dict_kwarg_value_of(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            kwarg_value_of(fs.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
        _ => {
            gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn is_cast_call(n: String, mut a: Vec<Expr>) -> bool {
    return ((n).to_string() == ("str".to_string()).to_string() || (n).to_string() == ("int".to_string()).to_string() || (n).to_string() == ("f64".to_string()).to_string() || (n).to_string() == ("float".to_string()).to_string()) && (a.len() as i64) >= 1i64;
}

pub fn gen_cast_call(n: String, a: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if (n).to_string() == ("str".to_string()).to_string() { if is_display_scalar_irtype(expr_ty(a[0i64 as usize].clone().clone())) { "format!(\"{}\", ".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..] } else { "format!(\"{:?}\", ".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string().to_string()[..] } } else { if (n).to_string() == ("int".to_string()).to_string() { if is_str_index_expr(a[0i64 as usize].clone().clone()) { gen_str_char_code(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { if is_string_irtype(expr_ty(a[0i64 as usize].clone().clone())) { "(".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").parse::<i64>().unwrap()".to_string().to_string()[..] } else { "(".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &" as i64)".to_string().to_string()[..] } } } else { if is_string_irtype(expr_ty(a[0i64 as usize].clone().clone())) { "(".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &").parse::<f64>().unwrap()".to_string().to_string()[..] } else { "(".to_string().to_string() + &gen_expr(a[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &" as f64)".to_string().to_string()[..] } } };
}

pub fn is_display_scalar_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Int => {
            true
        }
        IrType::F64 => {
            true
        }
        IrType::Bool => {
            true
        }
        IrType::Str => {
            true
        }
        IrType::Named { path: p, args: _ } => {
            (p).to_string() == ("String".to_string()).to_string() || (p).to_string() == ("str".to_string()).to_string() || (p).to_string() == ("Int".to_string()).to_string() || (p).to_string() == ("Float".to_string()).to_string() || (p).to_string() == ("Bool".to_string()).to_string() || (p).to_string() == ("i64".to_string()).to_string() || (p).to_string() == ("f64".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn is_collection_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: ar } => {
            let ar = *ar;
            (p).to_string() == ("Vec".to_string()).to_string() || (p).to_string() == ("List".to_string()).to_string() || (p).to_string() == ("HashMap".to_string()).to_string() || (p).to_string() == ("HashSet".to_string()).to_string() || (p).to_string() == ("Dict".to_string()).to_string() || (p).to_string() == ("Set".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn irtype_named_path(t: IrType, n: String) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: ar } => {
            let ar = *ar;
            (p).to_string() == (n).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn print_fmt(mut as_: Vec<Expr>) -> String {
    return if (as_.len() as i64) == 0i64 { "\"\"".to_string().to_string()} else {
        let mut out = "\"".to_string().to_string();
        for idx in 0i64..(as_.len() as i64) {
            if idx > 0i64 {
                out = LzAdd::__add__(out, " ".to_string().to_string());
            }
            out = LzAdd::__add__(out, print_placeholder(as_[idx as usize].clone().clone()));
        }
        LzAdd::__add__(out, "\", ".to_string().to_string())
    };
}

pub fn print_placeholder(e: Expr) -> String {
    return if print_arg_is_display(e.clone()) { "{}".to_string().to_string() } else { "{:?}".to_string().to_string() };
}

pub fn print_arg_is_display(e: Expr) -> bool {
    match e.clone() {
        Expr::LitStr { s: sv, ty: tv } => {
            true
        }
        Expr::LitFStr { s: sv, ty: tv } => {
            true
        }
        Expr::Cast { inner: i, target: tg, ty: tv } => {
            let i = *i;
            if is_string_irtype(tg.clone()) { true } else { is_string_irtype(expr_ty(e.clone())) }
        }
        _ => {
            is_string_irtype(expr_ty(e.clone()))
        }
    }
}

pub fn is_string_irtype(mut t: IrType) -> bool {
    let mut __tco_res: bool = false;
    loop {
        match t.clone() {
            IrType::Str => {
                __tco_res = true;
                break;
            }
            IrType::Ref { inner: i } => {
                let i = *i;
                let __tco_a0 = i;
                t = __tco_a0;
                continue;
            }
            IrType::MutRef { inner: i } => {
                let i = *i;
                let __tco_a01 = i;
                t = __tco_a01;
                continue;
            }
            IrType::Named { path: p, args: a } => {
                let a = *a;
                __tco_res = (p).to_string() == ("String".to_string()).to_string() || (p).to_string() == ("str".to_string()).to_string();
                break;
            }
            _ => {
                __tco_res = false;
                break;
            }
        }
    }
    return __tco_res;
}

pub fn print_args_list(mut es: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if (es.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = print_arg_of(es[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
        if (es.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &print_args_list(ec_tail(es.clone()), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] } else { head }
    };
}

pub fn print_arg_of(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::LitStr { s: sv, ty: t } => {
            "\"".to_string().to_string() + &esc_rust(sv.clone())[..] + &"\"".to_string().to_string()[..]
        }
        _ => {
            gen_kwarg_value(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn gen_kwarg_value(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            if (n).to_string() == ("_KwArg".to_string()).to_string() { kwarg_value_of(fs.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) } else { gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) }
        }
        _ => {
            gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn kwarg_value_of(mut fs: Vec<(String, Expr)>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        if f.0 == "value".to_string() {
            out = gen_expr(f.1.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
        }
    }
    return out;
}

pub fn all_kwarg_args(mut a: Vec<Expr>) -> bool {
    let mut all_kw: bool = (a.len() as i64) > 0i64;
    for idx in 0i64..(a.len() as i64) {
        if !(is_kwarg_expr(a[idx as usize].clone().clone())) {
            all_kw = false;
        }
    }
    return all_kw;
}

pub fn is_kwarg_expr(e: Expr) -> bool {
    match e.clone() {
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            (n).to_string() == ("_KwArg".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn kwarg_pairs_str(mut a: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(a.len() as i64) {
        if idx > 0i64 {
            out = out + &", ".to_string().to_string()[..];
        }
        out = LzAdd::__add__(out, kwarg_pair_of(a[idx as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
    }
    return out;
}

pub fn kwarg_pair_of(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            kwarg_name_of(fs.clone()) + &": ".to_string().to_string()[..] + &kwarg_value_of(fs.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..]
        }
        _ => {
            gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn kwarg_name_of(mut fs: Vec<(String, Expr)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        if f.0 == "name".to_string() {
            out = lit_str_of(f.1.clone());
        }
    }
    return out;
}

pub fn lit_str_of(e: Expr) -> String {
    match e.clone() {
        Expr::LitStr { s: sv, ty: tv } => {
            sv
        }
        _ => {
            "".to_string().to_string()
        }
    }
}

pub fn enum_field_arms(mut en: String, mut vs: Vec<String>, mut f: String) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(vs.len() as i64) {
        let mut v = vs[idx as usize].clone().to_string();
        out = out + &en.to_string()[..] + &"::".to_string().to_string()[..] + &v.to_string()[..] + &" { ".to_string().to_string()[..] + &f.to_string()[..] + &", .. } => ".to_string().to_string()[..] + &f.to_string()[..] + &".clone(), ".to_string().to_string()[..];
    }
    return out;
}

pub fn expr_cs_list(mut es: Vec<Expr>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if (es.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = gen_kwarg_value(es[0i64 as usize].clone().clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
        if (es.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &expr_cs_list(ec_tail(es.clone()), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] } else { head }
    };
}

pub fn ec_tail(mut es: Vec<Expr>) -> Vec<Expr> {
    let mut out: Vec<Expr> = Vec::new();
    for idx in 1i64..(es.len() as i64) {
        out.push(es[idx as usize].clone().clone());
    }
    return out;
}

pub fn ctor_fields(mut fs: Vec<(String, Expr)>, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        out = LzAdd::__add__(LzAdd::__add__(out + &(if idx > 0i64 { ", ".to_string().to_string() } else { "".to_string().to_string() }), f.0.to_string()) + &": ".to_string().to_string()[..], gen_expr(f.1.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone()));
    }
    return out;
}

pub fn ctor_fields_boxed(mut fs: Vec<(String, Expr)>, owner: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        out = LzAdd::__add__(LzAdd::__add__(out + &(if idx > 0i64 { ", ".to_string().to_string() } else { "".to_string().to_string() }), f.0.to_string()) + &": ".to_string().to_string()[..], maybe_box_expr(f.1.clone(), owner.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
    }
    return out;
}

pub fn kwarg_pairs_str_boxed(mut a: Vec<Expr>, owner: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(a.len() as i64) {
        if idx > 0i64 {
            out = out + &", ".to_string().to_string()[..];
        }
        out = LzAdd::__add__(out, kwarg_pair_of_boxed(a[idx as usize].clone().clone(), owner.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
    }
    return out;
}

pub fn kwarg_pair_of_boxed(e: Expr, owner: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match e.clone() {
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            kwarg_name_of(fs.clone()) + &": ".to_string().to_string()[..] + &maybe_box_expr(kwarg_value_expr(fs.clone()), owner.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..]
        }
        _ => {
            maybe_box_expr(e.clone(), owner.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
    }
}

pub fn expr_cs_list_boxed(mut es: Vec<Expr>, owner: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if (es.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = maybe_box_expr(es[0i64 as usize].clone().clone(), owner.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone());
        if (es.len() as i64) > 1i64 { LzAdd::__add__(head, ", ".to_string().to_string()) + &expr_cs_list_boxed(ec_tail(es.clone()), owner.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] } else { head }
    };
}

pub fn kwarg_value_expr(mut fs: Vec<(String, Expr)>) -> Expr {
    let mut out = Expr::LitUnit { ty: IrType::Unit };
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        if f.0 == "value".to_string() {
            out = f.1.clone();
        }
    }
    return out;
}

pub fn maybe_box_expr(v: Expr, owner: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if expr_is_recursive_of(v.clone(), owner.clone()) { "Box::new(".to_string().to_string() + &gen_expr(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &")".to_string()[..] } else { gen_expr(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone()) };
}

pub fn expr_is_recursive_of(v: Expr, owner: String) -> bool {
    match expr_ty(v.clone()) {
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == (owner).to_string()
        }
        IrType::Self_ => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn gen_expr_ctx(e: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, decl: String) -> String {
    return gen_expr_d(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
}

pub fn rewrite_for_breaks(s: Stmt) -> Stmt {
    match s.clone() {
        Stmt::Break => {
            Stmt::BreakLabel { label: "__lz_for_label".to_string(), value: MaybeExpr::NoExpr }
        }
        Stmt::If { cond: c, then: th, els: el } => {
            Stmt::If { cond: c, then: rewrite_block_breaks(th.clone()), els: rewrite_maybe_block_breaks(el.clone()) }
        }
        Stmt::For { var: v, iter: it, guard_e: g, body: b, else_body: eb } => {
            Stmt::For { var: v, iter: it, guard_e: g, body: b, else_body: eb }
        }
        Stmt::While { cond: c, guard_e: g, body: b, else_body: eb } => {
            Stmt::While { cond: c, guard_e: g, body: b, else_body: eb }
        }
        Stmt::WhileLet { pattern: p, expr: e, guard_e: g, body: b } => {
            Stmt::WhileLet { pattern: p, expr: e, guard_e: g, body: b }
        }
        Stmt::Block { stmts: ss } => {
            let ss = *ss;
            Stmt::Block { stmts: Box::new(rewrite_body_breaks(ss.clone())) }
        }
        Stmt::BlockLabel { label: l, body: b } => {
            Stmt::BlockLabel { label: l, body: rewrite_block_breaks(b.clone()) }
        }
        Stmt::Defer { body: b } => {
            Stmt::Defer { body: rewrite_block_breaks(b.clone()) }
        }
        Stmt::TryCatch { body: b, catches: cs, else_body: eb, finally_body: fb } => {
            Stmt::TryCatch { body: rewrite_block_breaks(b.clone()), catches: rewrite_catches_breaks(cs.clone()), else_body: rewrite_maybe_block_breaks(eb.clone()), finally_body: rewrite_maybe_block_breaks(fb.clone()) }
        }
        Stmt::Match { scrutinee: sc, arms: as_ } => {
            Stmt::Match { scrutinee: sc, arms: rewrite_arms_breaks(as_.clone()) }
        }
        Stmt::ExprStmt { expr: e } => {
            Stmt::ExprStmt { expr: rewrite_expr_breaks(e.clone()) }
        }
        Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
            Stmt::Let { name: n, ty: t, value: rewrite_expr_breaks(v.clone()), is_mut: m, is_ref: r }
        }
        Stmt::Assign { target: tg, value: v } => {
            Stmt::Assign { target: tg, value: rewrite_expr_breaks(v.clone()) }
        }
        _ => {
            s
        }
    }
}

pub fn rewrite_expr_breaks(e: Expr) -> Expr {
    match e.clone() {
        Expr::IfExpr { cond: c, then: th, els: el, ty: t } => {
            let c = *c;
            let th = *th;
            let el = *el;
            Expr::IfExpr { cond: Box::new(c), then: Box::new(rewrite_expr_breaks(th.clone())), els: Box::new(rewrite_expr_breaks(el.clone())), ty: t }
        }
        Expr::BlockExpr { stmts: ss, ty: t } => {
            Expr::BlockExpr { stmts: rewrite_body_breaks(ss.clone()), ty: t }
        }
        _ => {
            e
        }
    }
}

pub fn rewrite_body_breaks(ss: Vec<Stmt>) -> Vec<Stmt> {
    let mut out: Vec<Stmt> = Vec::new();
    for st in (ss).into_iter() {
        out.push(rewrite_for_breaks(st.clone()));
    }
    return out;
}

pub fn rewrite_block_breaks(b: BlockIR) -> BlockIR {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            BlockIR::Block { stmts: rewrite_body_breaks(ss.clone()), ty: t }
        }
    }
}

pub fn rewrite_maybe_block_breaks(mb: MaybeBlock) -> MaybeBlock {
    match mb.clone() {
        MaybeBlock::YesBlock { value: b } => {
            MaybeBlock::YesBlock { value: rewrite_block_breaks(b.clone()) }
        }
        MaybeBlock::NoBlock => {
            MaybeBlock::NoBlock
        }
    }
}

pub fn rewrite_catches_breaks(cs: Vec<(MaybePattern, BlockIR)>) -> Vec<(MaybePattern, BlockIR)> {
    let mut out: Vec<(MaybePattern, BlockIR)> = Vec::new();
    for c in (cs).into_iter() {
        out.push((c.0.clone(), rewrite_block_breaks(c.1.clone())));
    }
    return out;
}

pub fn rewrite_arms_breaks(arms: Vec<(Pattern, MaybeExpr, BlockIR)>) -> Vec<(Pattern, MaybeExpr, BlockIR)> {
    let mut out: Vec<(Pattern, MaybeExpr, BlockIR)> = Vec::new();
    for arm in (arms).into_iter() {
        out.push((arm.0.clone(), arm.1.clone(), rewrite_block_breaks(arm.2.clone())));
    }
    return out;
}

pub fn gen_stmt(s: Stmt, is_tail: bool, is_main: bool, auto_mut: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, mut decl: String) -> String {
    match s.clone() {
        Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
            if m && decl_has(decl.clone(), n.clone()) { gen_rebind_assign(n.clone(), t.clone(), v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) } else { gen_let(n.clone(), t.clone(), v.clone(), m, r, auto_mut.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone()) }
        }
        Stmt::Assign { target: tg, value: v } => {
            match tg.clone() {
                Expr::IndexGet { base: b, key: k, ty: t } => {
                    let b = *b;
                    let k = *k;
                    if is_dict_irtype(expr_ty(b.clone())) { gen_dict_place(b.clone(), user_fns.clone(), tbm.clone(), vem.clone()) + &".insert(".to_string().to_string()[..] + &gen_expr_d(k.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &", ".to_string().to_string()[..] + &gen_expr_d(v.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &");".to_string().to_string()[..] } else { gen_recv_place(tg.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone()) + &" = ".to_string().to_string()[..] + &gen_expr_d(v.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string().to_string()[..] }
                }
                _ => {
                    gen_recv_place(tg.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone()) + &" = ".to_string().to_string()[..] + &gen_expr_d(v.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string().to_string()[..]
                }
            }
        }
        Stmt::Return { value: v } => {
            match v.clone() {
                MaybeExpr::YesExpr { value: inner } => {
                    "return ".to_string().to_string() + &gen_expr_d(inner.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string().to_string()[..]
                }
                MaybeExpr::NoExpr => {
                    "return;".to_string().to_string()
                }
            }
        }
        Stmt::ExprStmt { expr: e } => {
            let ret_prefix = (if (is_tail && !is_main) { "return ".to_string() } else { "".to_string() }).to_string();
            ret_prefix + &gen_expr_ctx(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string().to_string()[..]
        }
        Stmt::While { cond: c, guard_e: g, body: b, else_body: eb } => {
            gen_while(c.clone(), b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())
        }
        Stmt::If { cond: c, then: tb, els: eb } => {
            gen_if(c.clone(), tb.clone(), eb.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())
        }
        Stmt::Break => {
            "break;".to_string().to_string()
        }
        Stmt::Continue => {
            "continue;".to_string().to_string()
        }
        Stmt::Pass => {
            "();  // pass".to_string().to_string()
        }
        Stmt::For { var: v, iter: it, guard_e: g, body: b, else_body: eb } => {
            let for_iter = gen_expr_d(it.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
            let iter_base = if is_empty_list_lit(it.clone()) { "Vec::<i64>::new()".to_string().to_string() } else { for_iter };
            let for_iter_s = if is_string_irtype(expr_ty(it.clone())) { iter_base + &".chars()".to_string().to_string()[..] } else { iter_base };
            let mut for_guard_s = {
match g.clone() {
    MaybeExpr::YesExpr { value: ge } => {
        LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(".filter(|".to_string().to_string(), v.clone()) + &"| { let ".to_string().to_string()[..], v.clone()) + &" = (*".to_string().to_string()[..], v.clone()) + &").clone(); ".to_string().to_string()[..], gen_expr_d(ge.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())) + &" })".to_string().to_string()[..]
    }
    MaybeExpr::NoExpr => {
        "".to_string().to_string()
    }
}
    };
            let for_src = if (for_guard_s.len() as i64) > 0i64 { "(".to_string().to_string() + &for_iter_s[..] + &")".to_string().to_string()[..] } else { for_iter_s };
            match eb.clone() {
                MaybeBlock::YesBlock { value: eb_b } => {
                    let rewritten_b = rewrite_block_breaks(b.clone());
                    let for_stmt_else = "for ".to_string().to_string() + &v.to_string()[..] + &" in ".to_string().to_string()[..] + &for_src[..] + &for_guard_s[..] + &" ".to_string().to_string()[..] + &gen_block(rewritten_b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..];
                    "\'__lz_for_label: {\n".to_string().to_string() + &for_stmt_else[..] + &gen_block(eb_b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &"}".to_string().to_string()[..]
                }
                MaybeBlock::NoBlock => {
                    let for_stmt = "for ".to_string().to_string() + &v.to_string()[..] + &" in ".to_string().to_string()[..] + &for_src[..] + &for_guard_s[..] + &" ".to_string().to_string()[..] + &gen_block(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..];
                    for_stmt
                }
            }
        }
        Stmt::Match { scrutinee: s, arms: as_ } => {
            let base_s = gen_expr_d(s.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
            let base_sc = {
match expr_ty(s.clone()) {
    IrType::Str => {
        LzAdd::__add__(base_s, ".as_str()".to_string().to_string())
    }
    _ => {
        match s.clone() {
            Expr::Var { name: n, ty: _ } => {
                if (n).to_string() == ("self".to_string()).to_string() { "self.clone()".to_string().to_string() } else { LzAdd::__add__(base_s, ".clone()".to_string().to_string()) }
            }
            _ => {
                base_s
            }
        }
    }
}
    };
            let scrut_slice: bool = (scrut_is_list(expr_ty(s.clone())) && any_arm_pat_is_list(as_.clone()));
            let scrut_s = if scrut_slice { base_sc + &".as_slice()".to_string().to_string()[..] } else { base_sc };
            let elem_ty = list_elem_ty(expr_ty(s.clone()));
            if is_tail { "match ".to_string().to_string() + &scrut_s[..] + &" {\n".to_string().to_string()[..] + &gen_match_arms(as_.clone(), fn_raises.clone(), user_fns.clone(), scrut_slice, tbm.clone(), vem.clone(), elem_ty.clone(), decl.clone())[..] + &"}".to_string().to_string()[..] } else { "let _ = match ".to_string().to_string() + &scrut_s[..] + &" {\n".to_string().to_string()[..] + &gen_match_arms(as_.clone(), fn_raises.clone(), user_fns.clone(), scrut_slice, tbm.clone(), vem.clone(), elem_ty.clone(), decl.clone())[..] + &"};".to_string().to_string()[..] }
        }
        Stmt::Block { stmts: ss } => {
            let ss = *ss;
            "{\n".to_string().to_string() + &gen_body(ss.clone(), true, "".to_string().to_string(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &"}".to_string().to_string()[..]
        }
        Stmt::Assert { cond: c } => {
            "assert!(".to_string().to_string() + &gen_expr_d(c.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &");".to_string().to_string()[..]
        }
        Stmt::Raise { value: v } => {
            match fn_raises.clone() {
                MaybeIrType::YesTy { value: _t } => {
                    "return Result::Err(".to_string().to_string() + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &");".to_string().to_string()[..]
                }
                MaybeIrType::NoTy => {
                    "panic!(\"{:?}\", ".to_string().to_string() + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &");".to_string().to_string()[..]
                }
            }
        }
        Stmt::TypeAlias { name: n, ty: t } => {
            "type ".to_string().to_string() + &n.to_string()[..] + &" = ".to_string().to_string()[..] + &rust_type(t.clone())[..] + &";".to_string().to_string()[..]
        }
        Stmt::BreakLabel { label: l, value: v } => {
            match v.clone() {
                MaybeExpr::YesExpr { value: inner } => {
                    "break \'".to_string().to_string() + &l[..] + &" ".to_string().to_string()[..] + &gen_expr_d(inner.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string().to_string()[..]
                }
                MaybeExpr::NoExpr => {
                    "break \'".to_string().to_string() + &l[..] + &";".to_string().to_string()[..]
                }
            }
        }
        Stmt::BlockLabel { label: l, body: b } => {
            "\'".to_string().to_string() + &l[..] + &": ".to_string().to_string()[..] + &gen_block(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..]
        }
        Stmt::WhileLet { pattern: p, expr: e, guard_e: g, body: b } => {
            "while let ".to_string().to_string() + &gen_pattern(p.clone())[..] + &" = ".to_string().to_string()[..] + &gen_expr_d(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" ".to_string().to_string()[..] + &gen_block(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..]
        }
        Stmt::Defer { body: b } => {
            "{ /* defer */ ".to_string().to_string() + &gen_block(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" }".to_string().to_string()[..]
        }
        Stmt::CheckerBlock { label: l, ps_name: p } => {
            "();  // checker block (defined at module level)".to_string().to_string()
        }
        Stmt::TryCatch { body: b, catches: cs, else_body: eb, finally_body: fb } => {
            let use_result_try: bool = is_result_body(b.clone());
            let result_marker = (if use_result_try { "// [Result base detected]\n".to_string().to_string() } else { "".to_string().to_string() });
            let try_body = gen_block(b.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
            let pr_prefix = "{ let __pr = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {".to_string().to_string();
            let pr_mid = " })); ".to_string().to_string();
            let match_expr = if (cs.len() as i64) == 0i64 {
                match eb.clone() {
                    MaybeBlock::YesBlock { value: eb_blk } => {
                        let else_body_s = gen_block(eb_blk.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                        LzAdd::__add__("match __pr { Ok(_v) => { _v; ".to_string().to_string(), else_body_s) + &" }, Err(_p) => () }".to_string().to_string()[..]
                    }
                    _ => {
                        "__pr.unwrap_or_else(|_p| ())".to_string().to_string()
                    }
                }
            } else {
                let last_idx: i64 = (cs.len() as i64) - 1i64;
                let mut skipped_comments = String::new();
                for ci in 0i64..last_idx {
                    let pre_catch = cs[ci as usize].clone().clone();
                    let pre_pat = pre_catch.0;
                    let cmt = {
                match pre_pat.clone() {
                    MaybePattern::YesPat { value: pp } => {
                        match pp.clone() {
                            Pattern::Ident { name: pn } => {
                                LzAdd::__add__("// catch ".to_string().to_string(), pn) + &" skipped\n".to_string().to_string()[..]
                            }
                            Pattern::Enum { enum_name: en, variant: vv, args: _ } => {
                                LzAdd::__add__(LzAdd::__add__("// catch ".to_string().to_string(), en) + &"::".to_string().to_string()[..], vv) + &" skipped\n".to_string().to_string()[..]
                            }
                            _ => {
                                "// catch _ skipped\n".to_string().to_string()
                            }
                        }
                    }
                    _ => {
                        "// catch _ skipped\n".to_string().to_string()
                    }
                }
                    };
                    skipped_comments.push_str(&cmt);
                }
                let last_catch = cs[last_idx as usize].clone().clone();
                let pat = last_catch.0;
                let catch_blk = last_catch.1;
                let catch_body = gen_block(catch_blk.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
                let mut binds = String::new();
                let _ = match pat.clone() {
                    MaybePattern::YesPat { value: p2 } => {
                        match p2.clone() {
                            Pattern::Ident { name: n } => {
                                let safe_n: String = if (n).to_string() == ("line".to_string()).to_string() || (n).to_string() == ("column".to_string()).to_string() || (n).to_string() == ("file".to_string()).to_string() { n.to_string() + &"_".to_string().to_string()[..] } else { n };
                                binds = "let ".to_string().to_string() + &safe_n[..] + &" = format!(\"{:?}\", _p); ".to_string().to_string()[..];
                            }
                            Pattern::Enum { enum_name: en, variant: v, args: a } => {
                                let a = *a;
                                for ai in 0i64..(a.len() as i64) {
                                    let arg_p = a[ai as usize].clone().clone();
                                    match arg_p.clone() {
                                        Pattern::Ident { name: n2 } => {
                                            let safe_n2 = if n2 == "line".to_string() || n2 == "column".to_string() || n2 == "file".to_string() { LzAdd::__add__(n2, "_".to_string().to_string()) } else { n2 };
                                            binds = binds + &"let ".to_string().to_string()[..] + &safe_n2[..] + &" = format!(\"{:?}\", _p); ".to_string().to_string()[..];
                                        }
                                        _ => {
                                            ();
                                        }
                                    }
                                }
                            }
                            _ => {
                                ()
                            }
                        }
                    }
                    _ => {
                        ()
                    }
                };
                let ok_arm = {
                match eb.clone() {
                    MaybeBlock::YesBlock { value: eb_blk2 } => {
                        LzAdd::__add__("{ _v; ".to_string().to_string(), gen_block(eb_blk2.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())) + &" }".to_string().to_string()[..]
                    }
                    _ => {
                        "_v".to_string().to_string()
                    }
                }
                    };
                LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(skipped_comments, "match __pr { Ok(_v) => ".to_string().to_string()), ok_arm) + &", Err(_p) => { ".to_string().to_string()[..], binds), catch_body) + &" } }".to_string().to_string()[..]
            };
            let try_val_stmt = "let __try_val = ".to_string().to_string() + &match_expr[..] + &"; ".to_string().to_string()[..];
            let finally_part = {
match fb.clone() {
    MaybeBlock::YesBlock { value: fb_blk } => {
        let fb_body = gen_block(fb_blk.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), decl.clone());
        LzAdd::__add__("let __final_val = __try_val; ".to_string().to_string(), fb_body) + &"; __final_val".to_string().to_string()[..]
    }
    _ => {
        "__try_val".to_string().to_string()
    }
}
    };
            result_marker + &pr_prefix[..] + &try_body[..] + &pr_mid[..] + &try_val_stmt[..] + &finally_part[..] + &" }".to_string().to_string()[..]
        }
        Stmt::Yield { value: v } => {
            "__gen_vec.push(".to_string().to_string() + &gen_expr(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &");".to_string().to_string()[..]
        }
        Stmt::YieldFrom { iter: it } => {
            "__gen_vec.extend(".to_string().to_string() + &gen_expr(it.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &".into_iter());".to_string().to_string()[..]
        }
        _ => {
            "// TODO stmt".to_string().to_string()
        }
    }
}

pub fn gen_while(c: Expr, b: BlockIR, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, mut decl: String) -> String {
    let inf: bool = is_true_cond(c.clone());
    return if inf && block_is_pass_only(b.clone()) { "loop {\n        unimplemented!()\n    }".to_string().to_string() } else { "while ".to_string().to_string() + &gen_expr_d(c.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" ".to_string().to_string()[..] + &gen_block(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] };
}

pub fn gen_if(c: Expr, tb: BlockIR, eb: MaybeBlock, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, mut decl: String) -> String {
    let base = "if ".to_string().to_string() + &gen_expr_d(c.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &" ".to_string().to_string()[..] + &gen_block(tb.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..];
    match eb.clone() {
        MaybeBlock::YesBlock { value: b } => {
            base + &" else ".to_string().to_string()[..] + &gen_block(b.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..]
        }
        MaybeBlock::NoBlock => {
            base
        }
    }
}

pub fn is_true_cond(c: Expr) -> bool {
    match c.clone() {
        Expr::LitBool { b: bv, ty: tv } => {
            bv
        }
        _ => {
            false
        }
    }
}

pub fn block_is_pass_only(b: BlockIR) -> bool {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            if (ss.len() as i64) == 1i64 {
                match ss[0i64 as usize].clone().clone() {
                    Stmt::Pass => {
                        true
                    }
                    _ => {
                        false
                    }
                }
            } else { false}
        }
    }
}

pub fn gen_let(mut n: String, t: IrType, v: Expr, m: bool, r: bool, auto_mut: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, decl: String) -> String {
    return if expr_has_var(v.clone(), n.clone()) { gen_rebind_assign(n.clone(), t.clone(), v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())} else {
        let mut_kw = (if (m || str_contains(auto_mut.clone(), n.clone())) { "mut ".to_string() } else { "".to_string() }).to_string();
        let ref_kw = (if r { "ref ".to_string() } else { "".to_string() }).to_string();
        let ty_s = rust_type(t.clone());
        let empty_c: bool = is_empty_container(v.clone());
        let force: bool = empty_c && is_dict_or_set_ty(t.clone());
        if skip_ty_ann(t.clone()) && !force { LzAdd::__add__(LzAdd::__add__("let ".to_string().to_string(), mut_kw), ref_kw) + &n.to_string()[..] + &" = ".to_string().to_string()[..] + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string().to_string()[..] } else { LzAdd::__add__(LzAdd::__add__(LzAdd::__add__("let ".to_string().to_string(), mut_kw), ref_kw) + &n.to_string()[..] + &": ".to_string().to_string()[..], ty_s) + &" = ".to_string().to_string()[..] + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string().to_string()[..] }
    };
}

pub fn gen_rebind_assign(n: String, t: IrType, v: Expr, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, mut decl: String) -> String {
    match v.clone() {
        Expr::BinOp { op: o, lhs: l, rhs: r, ty: tt } => {
            let l = *l;
            let r = *r;
            match l.clone() {
                Expr::Var { name: ln, ty: lt } => {
                    if ((ln).to_string() == (n).to_string()) && is_scalar_ty(t.clone()) {
                        let op_s = binop_compound_symbol(o.clone());
                        if op_s != "".to_string() { LzAdd::__add__(n.to_string() + &" ".to_string()[..], op_s) + &"= ".to_string()[..] + &gen_expr_d(r.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string()[..] } else { n.to_string() + &" = ".to_string()[..] + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string()[..] }
                    } else { n.to_string() + &" = ".to_string()[..] + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string()[..]}
                }
                _ => {
                    n.to_string() + &" = ".to_string()[..] + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string()[..]
                }
            }
        }
        _ => {
            n.to_string() + &" = ".to_string()[..] + &gen_expr_d(v.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), decl.clone())[..] + &";".to_string()[..]
        }
    }
}

pub fn binop_compound_symbol(op: String) -> String {
    return if (op).to_string() == ("+".to_string()).to_string() { "+".to_string() } else { if (op).to_string() == ("-".to_string()).to_string() { "-".to_string() } else { if (op).to_string() == ("*".to_string()).to_string() { "*".to_string() } else { if (op).to_string() == ("/".to_string()).to_string() { "/".to_string() } else { if (op).to_string() == ("%".to_string()).to_string() { "%".to_string() } else { if (op).to_string() == ("&".to_string()).to_string() { "&".to_string() } else { if (op).to_string() == ("|".to_string()).to_string() { "|".to_string() } else { if (op).to_string() == ("^".to_string()).to_string() { "^".to_string() } else { if (op).to_string() == ("<<".to_string()).to_string() { "<<".to_string() } else { if (op).to_string() == (">>".to_string()).to_string() { ">>".to_string() } else { "".to_string() } } } } } } } } } };
}

pub fn is_scalar_ty(t: IrType) -> bool {
    match t.clone() {
        IrType::Int => {
            true
        }
        IrType::F64 => {
            true
        }
        IrType::Bool => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn is_empty_container(v: Expr) -> bool {
    match v.clone() {
        Expr::ListLit { items: xs, ty: t } => {
            let xs = *xs;
            (xs.len() as i64) == 0i64
        }
        Expr::StructCtor { name: nn, fields: fs, ty: t } => {
            let fs = *fs;
            (nn).to_string() == ("Dict".to_string()).to_string() && (fs.len() as i64) == 0i64
        }
        _ => {
            false
        }
    }
}

pub fn is_dict_or_set_ty(t: IrType) -> bool {
    match t.clone() {
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == ("Dict".to_string()).to_string() || (p).to_string() == ("Set".to_string()).to_string()
        }
        _ => {
            false
        }
    }
}

pub fn skip_ty_ann(t: IrType) -> bool {
    match t.clone() {
        IrType::Any => {
            true
        }
        IrType::Unit => {
            true
        }
        IrType::Duck { fields: fs } => {
            let fs = *fs;
            true
        }
        IrType::Generic { name: nn } => {
            true
        }
        IrType::FnType { params: ps, ret: rr } => {
            let ps = *ps;
            let rr = *rr;
            true
        }
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == ("Dict".to_string()).to_string() || (p).to_string() == ("Set".to_string()).to_string() || (p).to_string() == ("Range".to_string()).to_string() || (p).to_string() == ("Nil".to_string()).to_string() || args_is_empty_or_generic(a.clone())
        }
        IrType::Ref { inner: x } => {
            let x = *x;
            match x.clone() {
                IrType::Generic { name: nn } => {
                    true
                }
                _ => {
                    false
                }
            }
        }
        IrType::MutRef { inner: x } => {
            let x = *x;
            match x.clone() {
                IrType::Generic { name: nn } => {
                    true
                }
                _ => {
                    false
                }
            }
        }
        _ => {
            false
        }
    }
}

pub fn args_is_empty_or_generic(mut a: Vec<IrType>) -> bool {
    return if (a.len() as i64) == 0i64 { true} else {
        let mut has_generic: bool = false;
        for idx in 0i64..(a.len() as i64) {
            let ai = a[idx as usize].clone().clone();
            match ai.clone() {
                IrType::Generic { name: nn } => {
                    has_generic = true;
                }
                IrType::Any => {
                    has_generic = true;
                }
                _ => {
                    has_generic = has_generic;
                }
            }
        }
        has_generic
    };
}

pub fn fmt_f64(mut n: f64) -> String {
    let s = n.to_string();
    return if s == "NaN".to_string() { "f64::NAN".to_string().to_string() } else { if s == "inf".to_string() { "f64::INFINITY".to_string().to_string() } else { if s == "-inf".to_string() { "(-f64::INFINITY)".to_string().to_string() } else { if has_dot_or_e(s.clone()) { s + &"f64".to_string().to_string()[..] } else { s + &".0f64".to_string().to_string()[..] } } } };
}

pub fn has_dot_or_e(mut s: String) -> bool {
    return s.contains(".") || s.contains("e");
}

pub fn str_chars(mut s: String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in (s.chars()).into_iter() {
        out.push(c.to_string());
    }
    return out;
}

pub fn chars_slice(mut cs: Vec<String>, from: i64, to: i64) -> String {
    let mut out = "".to_string().to_string();
    let n: i64 = (cs.len() as i64);
    let mut i: i64 = from;
    while i < to && i < n {
        out.push_str(&cs[i as usize].clone().to_string());
        i += 1i64;
    }
    return out;
}

pub fn is_bare_ident(mut s: String) -> bool {
    let mut ok: bool = true;
    if (s.len() as i64) == 0i64 {
        ok = false;
    }
    let mut bad: String = " .()[]{}+-*/%<>=!&|,:\'\"".to_string();
    for idx in 0i64..(bad.len() as i64) {
        if str_contains(s.clone(), bad[((idx) as usize)..(((LzAdd::__add__(idx, 1i64))) as usize)].to_string()) {
            ok = false;
        }
    }
    let mut cs: Vec<String> = str_chars(s.clone());
    if (cs.len() as i64) > 0i64 {
        let c0 = cs[0i64 as usize].clone().to_string();
        if c0 == "0".to_string() || c0 == "1".to_string() || c0 == "2".to_string() || c0 == "3".to_string() || c0 == "4".to_string() || c0 == "5".to_string() || c0 == "6".to_string() || c0 == "7".to_string() || c0 == "8".to_string() || c0 == "9".to_string() {
            ok = false;
        }
    }
    return ok;
}

pub fn unescape_fmt_braces(s: String) -> String {
    let mut cs: Vec<String> = str_chars(s.clone());
    let mut out = "".to_string().to_string();
    let mut i: i64 = 0i64;
    while i < (cs.len() as i64) {
        if (cs[i as usize].clone()).to_string() == ("{".to_string()).to_string() && i + 1i64 < (cs.len() as i64) && (cs[((i + 1i64) as usize)].clone()).to_string() == ("{".to_string()).to_string() {
            out.push_str(&"{".to_string().to_string());
            i += 2i64;
        } else { if (cs[i as usize].clone()).to_string() == ("}".to_string()).to_string() && i + 1i64 < (cs.len() as i64) && (cs[((i + 1i64) as usize)].clone()).to_string() == ("}".to_string()).to_string() {
            out.push_str(&"}".to_string().to_string());
            i += 2i64;
        } else {
            out.push_str(&cs[i as usize].clone());
            i += 1i64;
        }}
    }
    return out;
}

pub fn gen_fstring(s: String, user_fns: Vec<String>) -> String {
    let mut cs: Vec<String> = str_chars(s.clone());
    let mut fmt = "".to_string().to_string();
    let mut args: Vec<String> = Vec::new();
    let n: i64 = (cs.len() as i64);
    let mut i: i64 = 0i64;
    while i < n {
        let c = cs[i as usize].clone().to_string();
        if c == "{".to_string() { if i + 1i64 < n {
            let c2 = cs[(((i + 1i64)) as usize)].clone().to_string();
            if c2 == "{".to_string() {
                fmt.push_str(&"{{".to_string().to_string());
                i += 2i64;
            } else {
                let mut j: i64 = i + 1i64;
                while j < n {
                    let cj = cs[j as usize].clone().to_string();
                    if cj == "}".to_string() {
                        break;
                    }
                    j += 1i64;
                }
                let expr = chars_slice(cs.clone(), i + 1i64, j);
                if is_bare_ident(expr.clone()) && !bound_lookup(user_fns.clone(), expr.clone()) {
                    fmt.push_str(&"{:?}".to_string().to_string());
                    args.push("\"\"".to_string().to_string())
                } else {
                    fmt.push_str(&"{}".to_string().to_string());
                    args.push(LzAdd::__add__("__lz_fmt(&(".to_string().to_string(), expr) + &"))".to_string().to_string()[..])
                }
                i = LzAdd::__add__(j, 1i64);
            }
        } else {
            fmt.push_str(&"{".to_string().to_string());
            i += 1i64;
        }} else { if c == "}".to_string() { if i + 1i64 < n {
            let c2 = cs[(((i + 1i64)) as usize)].clone().to_string();
            if c2 == "}".to_string() {
                fmt.push_str(&"}}".to_string().to_string());
                i += 2i64;
            } else {
                fmt.push_str(&"}".to_string().to_string());
                i += 1i64;
            }
        } else {
            fmt.push_str(&"}".to_string().to_string());
            i += 1i64;
        }} else {
            fmt.push_str(&c);
            i += 1i64;
        }}
    }
    let fmt_q = "\"".to_string().to_string() + &esc_quote_only(fmt.clone())[..] + &"\"".to_string().to_string()[..];
    return if (args.len() as i64) == 0i64 { "\"".to_string().to_string() + &esc_quote_only(unescape_fmt_braces(fmt.clone()))[..] + &"\"".to_string().to_string()[..] + &".to_string()".to_string().to_string()[..] } else { "format!(".to_string().to_string() + &fmt_q[..] + &", ".to_string().to_string()[..] + &args_join(args.clone())[..] + &")".to_string().to_string()[..] };
}

pub fn args_join(mut xs: Vec<String>) -> String {
    return if (xs.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let head = xs[0i64 as usize].clone().to_string();
        if (xs.len() as i64) > 1i64 { LzAdd::__add__(head.to_string(), ", ".to_string().to_string()) + &args_join(aj_tail(xs.clone()))[..] } else { head.to_string() }
    };
}

pub fn aj_tail(mut xs: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for idx in 1i64..(xs.len() as i64) {
        out.push(xs[idx as usize].clone().to_string());
    }
    return out;
}

pub fn esc_quote_only(mut s: String) -> String {
    return s.replace("\"", "\\\"").to_string();
}

pub fn esc_rust(mut s: String) -> String {
    return s.replace("\\", "\\\\").to_string().replace("\"", "\\\"").to_string().replace("\n", "\\n").to_string().replace("\t", "\\t").to_string().replace("\r", "\\r").to_string();
}

pub fn gen_trait_assoc_types(mut ats: Vec<String>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(ats.len() as i64) {
        out = out + &"    type ".to_string().to_string()[..] + &ats[idx as usize].clone().to_string()[..] + &";\n".to_string().to_string()[..];
    }
    return out;
}

pub fn gen_trait_def(mut name: String, generics: Vec<(String, Vec<IrType>)>, mut supertraits: Vec<IrType>, assoc_types: Vec<String>, methods: Vec<(String, Vec<IrType>, IrType, MaybeBlock)>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let st_str = if (supertraits.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let mut st_parts = "".to_string().to_string();
        for idx in 0i64..(supertraits.len() as i64) {
            let st = supertraits[idx as usize].clone().clone();
            if idx > 0i64 {
                st_parts = LzAdd::__add__(st_parts, " + ".to_string().to_string());
            }
            st_parts = LzAdd::__add__(st_parts, rust_type(st.clone()));
        }
        LzAdd::__add__(": ".to_string().to_string(), st_parts)
    };
    return "pub trait ".to_string().to_string() + &name.to_string()[..] + &generic_sig_b(generics.clone(), Vec::<(String, Vec<IrType>)>::new())[..] + &st_str[..] + &" {\n".to_string().to_string()[..] + &gen_trait_assoc_types(assoc_types.clone())[..] + &gen_trait_methods(methods.clone(), assoc_types.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &"\n}".to_string().to_string()[..];
}

pub fn is_self_irtype(mut t: IrType) -> bool {
    let mut __tco_res: bool = false;
    loop {
        match t.clone() {
            IrType::Self_ => {
                __tco_res = true;
                break;
            }
            IrType::Ref { inner: i } => {
                let i = *i;
                let __tco_a0 = i;
                t = __tco_a0;
                continue;
            }
            IrType::MutRef { inner: i } => {
                let i = *i;
                let __tco_a01 = i;
                t = __tco_a01;
                continue;
            }
            _ => {
                __tco_res = false;
                break;
            }
        }
    }
    return __tco_res;
}

pub fn str_in_list(mut xs: Vec<String>, s: String) -> bool {
    let mut found: bool = false;
    for idx in 0i64..(xs.len() as i64) {
        if xs[idx as usize].clone().to_string() == s {
            found = true;
        }
    }
    return found;
}

pub fn rust_type_assoc(t: IrType, ats: Vec<String>) -> String {
    match t.clone() {
        IrType::Named { path: p, args: _ } => {
            if str_in_list(ats.clone(), p.clone()) { "Self::".to_string().to_string() + &p[..] } else { rust_type(t.clone()) }
        }
        _ => {
            rust_type(t.clone())
        }
    }
}

pub fn gen_default_body(tb: BlockIR, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match tb.clone() {
        BlockIR::Block { stmts: ss, ty: _ } => {
            gen_body(ss.clone(), false, auto_mut_names(ss.clone()), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())
        }
    }
}

pub fn gen_trait_methods(mut methods: Vec<(String, Vec<IrType>, IrType, MaybeBlock)>, assoc_types: Vec<String>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(methods.len() as i64) {
        let m = methods[idx as usize].clone().clone();
        let mut params = "&self".to_string().to_string();
        let mut pn: i64 = 1i64;
        for pidx in 0i64..(m.1.len() as i64) {
            let pt = m.1[pidx as usize].clone();
            if !(is_self_irtype(pt.clone())) {
                params = LzAdd::__add__(params + &", _p".to_string().to_string()[..] + &pn.to_string()[..] + &": ".to_string().to_string()[..], rust_type_assoc(pt.clone(), assoc_types.clone()));
                pn += 1i64;
            }
        }
        let sig_s = LzAdd::__add__(LzAdd::__add__("    fn ".to_string().to_string(), m.0.to_string()) + &"(".to_string().to_string()[..] + &params[..] + &") -> ".to_string().to_string()[..], rust_type_assoc(m.2.clone(), assoc_types.clone()));
        match m.3 {
            MaybeBlock::YesBlock { value: tb } => {
                out = LzAdd::__add__(out + &sig_s[..] + &" {\n".to_string().to_string()[..], gen_default_body(tb.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())) + &"    }\n".to_string().to_string()[..];
            }
            MaybeBlock::NoBlock => {
                out = out + &sig_s[..] + &";\n".to_string().to_string()[..];
            }
        }
    }
    return out;
}

pub fn dot_to_path(mut s: String) -> String {
    return s.replace(".", "::").to_string();
}

pub fn impl_where_clause(mut wc: Vec<(String, Vec<IrType>)>) -> String {
    return if (wc.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let mut parts = "".to_string().to_string();
        for idx in 0i64..(wc.len() as i64) {
            let w = wc[idx as usize].clone().clone();
            if idx > 0i64 {
                parts = LzAdd::__add__(parts, ", ".to_string().to_string());
            }
            parts = LzAdd::__add__(LzAdd::__add__(parts, dot_to_path(w.0.clone())) + &": ".to_string().to_string()[..], bounds_join(w.1.clone()));
        }
        LzAdd::__add__(" where ".to_string().to_string(), parts)
    };
}

pub fn bounds_join(mut bs: Vec<IrType>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(bs.len() as i64) {
        if idx > 0i64 {
            out = out + &" + ".to_string().to_string()[..];
        }
        out = LzAdd::__add__(out, rust_type(bs[idx as usize].clone().clone()));
    }
    return out;
}

pub fn wc_bounds_for(tp: String, mut wc: Vec<(String, Vec<IrType>)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(wc.len() as i64) {
        let w = wc[idx as usize].clone().clone();
        if w.0 == tp {
            out = bounds_join(w.1.clone());
        }
    }
    return out;
}

pub fn generic_bounds(g: (String, Vec<IrType>), wc: Vec<(String, Vec<IrType>)>) -> String {
    let nm = g.0.to_string();
    let bnds: Vec<IrType> = g.1.clone();
    let mut out = bounds_join(bnds.clone());
    let mut extra = wc_bounds_for(nm.clone(), wc.clone());
    if (extra.len() as i64) > 0i64 {
        if (out.len() as i64) > 0i64 {
            out = out.to_string() + &" + ".to_string().to_string()[..];
        }
        out = out.to_string() + &extra[..];
    }
    return out;
}

pub fn generic_sig_b(mut gs: Vec<(String, Vec<IrType>)>, wc: Vec<(String, Vec<IrType>)>) -> String {
    return if (gs.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let mut out = "<".to_string().to_string();
        for idx in 0i64..(gs.len() as i64) {
            if idx > 0i64 {
                out = LzAdd::__add__(out, ", ".to_string().to_string());
            }
            let g = gs[idx as usize].clone().clone();
            let nm = g.0.clone();
            out = LzAdd::__add__(out, nm);
            let bd = generic_bounds(g.clone(), wc.clone());
            if (bd.len() as i64) > 0i64 {
                out = LzAdd::__add__(LzAdd::__add__(out, ": ".to_string().to_string()), bd);
            }
        }
        LzAdd::__add__(out, ">".to_string().to_string())
    };
}

pub fn generic_sig_default(mut gs: Vec<(String, Vec<IrType>)>, wc: Vec<(String, Vec<IrType>)>) -> String {
    return if (gs.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let mut out = "<".to_string().to_string();
        for idx in 0i64..(gs.len() as i64) {
            if idx > 0i64 {
                out = LzAdd::__add__(out, ", ".to_string().to_string());
            }
            let g = gs[idx as usize].clone().clone();
            out = LzAdd::__add__(out, g.0.clone());
            let bd = generic_bounds(g.clone(), wc.clone());
            if (bd.len() as i64) > 0i64 {
                out = LzAdd::__add__(LzAdd::__add__(out, ": ".to_string().to_string()), bd);
            } else {
                out = LzAdd::__add__(out, ": Debug + std::clone::Clone".to_string().to_string());
            }
        }
        LzAdd::__add__(out, ">".to_string().to_string())
    };
}

pub fn gen_impl_assoc_bindings(mut atb: Vec<(String, IrType)>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(atb.len() as i64) {
        let b = atb[idx as usize].clone().clone();
        out = LzAdd::__add__(LzAdd::__add__(out + &"    type ".to_string().to_string()[..], b.0.to_string()) + &" = ".to_string().to_string()[..], rust_type(b.1.clone())) + &";\n".to_string().to_string()[..];
    }
    return out;
}

pub fn gen_impl_def(trait_: MaybeIrType, for_type: IrType, generics: Vec<(String, Vec<IrType>)>, where_clause: Vec<(String, Vec<IrType>)>, mut assoc_type_bindings: Vec<(String, IrType)>, mut methods: Vec<ImplMethod>, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let trait_part = {
match trait_.clone() {
    MaybeIrType::YesTy { value: ty } => {
        LzAdd::__add__(rust_type(ty.clone()), " for ".to_string().to_string())
    }
    MaybeIrType::NoTy => {
        "".to_string().to_string()
    }
}
    };
    let force_ref: bool = {
match trait_.clone() {
    MaybeIrType::YesTy { value: ty } => {
        true
    }
    MaybeIrType::NoTy => {
        false
    }
}
    };
    let mut body = gen_impl_assoc_bindings(assoc_type_bindings.clone());
    let mut atb_names: Vec<String> = Vec::new();
    for idx in 0i64..(assoc_type_bindings.len() as i64) {
        atb_names.push(assoc_type_bindings[idx as usize].clone().0);
    }
    for idx in 0i64..(methods.len() as i64) {
        body = LzAdd::__add__(body, gen_impl_method(methods[idx as usize].clone().clone(), force_ref, atb_names.clone(), user_fns.clone(), tbm.clone(), vem.clone()));
    }
    return "impl ".to_string().to_string() + &generic_sig_default(generics.clone(), where_clause.clone())[..] + &trait_part[..] + &rust_type(for_type.clone())[..] + &impl_where_clause(where_clause.clone())[..] + &" {\n".to_string().to_string()[..] + &body[..] + &"}".to_string().to_string()[..];
}

pub fn gen_impl_method(m: ImplMethod, force_ref: bool, atb_names: Vec<String>, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    let ret_s = if r_eq_unit(m.ret.clone()) { "".to_string().to_string() } else { (" -> ".to_string().to_string() + &rust_type_assoc(m.ret.clone(), atb_names.clone())[..]) };
    return "    fn ".to_string().to_string() + &m.name + &"(".to_string().to_string()[..] + &impl_method_params(m.params.clone(), force_ref)[..] + &")".to_string().to_string()[..] + &ret_s[..] + &" {\n".to_string().to_string()[..] + &gen_body(m.body.clone(), false, auto_mut_names(m.body.clone()), m.exc.clone(), user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())[..] + &"    }\n".to_string().to_string()[..];
}

pub fn impl_method_params(mut ps: Vec<(String, IrType, bool, bool, bool, bool, Expr)>, force_ref: bool) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(ps.len() as i64) {
        let p = ps[idx as usize].clone().clone();
        if idx > 0i64 {
            out = out + &", ".to_string().to_string()[..];
        }
        if p.0 == "self".to_string() {
            out = LzAdd::__add__(out, self_param_str(p.clone(), force_ref));
        } else {
            out = LzAdd::__add__(LzAdd::__add__(out, p.0) + &": ".to_string().to_string()[..], rust_type(p.1.clone()));
        }
    }
    return out;
}

pub fn self_param_str(p: (String, IrType, bool, bool, bool, bool, Expr), force_ref: bool) -> String {
    return if force_ref { if p.3 { "&mut self".to_string().to_string() } else { "&self".to_string().to_string() } } else { if p.4 { "self".to_string().to_string() } else { if p.2 { if p.3 { "&mut self".to_string().to_string() } else { "&self".to_string().to_string() } } else { if p.3 { "&mut self".to_string().to_string() } else { "&self".to_string().to_string() } } } };
}

pub fn is_known_std_module(p: String) -> bool {
    let mut mods: Vec<String> = vec!["std".to_string(), "std::io".to_string(), "std::collections".to_string(), "std::sync".to_string(), "std::rc".to_string(), "std::time".to_string(), "std::thread".to_string(), "std::net".to_string(), "std::fs".to_string(), "std::env".to_string(), "std::process".to_string(), "std::path".to_string(), "std::hash".to_string(), "std::iter".to_string(), "std::mem".to_string(), "std::fmt".to_string(), "std::cmp".to_string(), "std::str".to_string(), "std::marker".to_string(), "std::any".to_string(), "std::convert".to_string(), "std::cell".to_string(), "std::os".to_string()];
    let mut found: bool = false;
    for idx in 0i64..(mods.len() as i64) {
        if (mods[idx as usize].clone()).to_string() == (p).to_string() {
            found = true;
        }
    }
    return found;
}

pub fn use_seg_rust(mut s: String) -> String {
    return if (s).to_string() == ("List".to_string()).to_string() { "Vec".to_string().to_string() } else { if (s).to_string() == ("Dict".to_string()).to_string() { "BTreeMap".to_string().to_string() } else { if (s).to_string() == ("Set".to_string()).to_string() { "HashSet".to_string().to_string() } else { if (s).to_string() == ("Nil".to_string()).to_string() { "()".to_string().to_string() } else { if (s).to_string() == ("int".to_string()).to_string() { "i64".to_string().to_string() } else { if (s).to_string() == ("str".to_string()).to_string() { "String".to_string().to_string() } else { if (s).to_string() == (".".to_string()).to_string() { "self".to_string().to_string() } else { if (s).to_string() == ("..".to_string()).to_string() { "super".to_string().to_string() } else { s.to_string() } } } } } } } };
}

pub fn gen_use_stmt(mut path: Vec<String>, alias: MaybeStr, mut items: Vec<String>, is_from: bool) -> String {
    let mut path_parts = "".to_string().to_string();
    for idx in 0i64..(path.len() as i64) {
        let ps = use_seg_rust(path[idx as usize].clone().to_string());
        if idx > 0i64 {
            path_parts = path_parts + &"::".to_string().to_string()[..];
        }
        path_parts = LzAdd::__add__(path_parts, ps);
    }
    let path_str = path_parts;
    return if str_starts(path_str.clone(), "self::".to_string()) || str_starts(path_str.clone(), "super::".to_string()) { "".to_string().to_string()} else { if !(is_known_std_module(path_str.clone())) { "".to_string().to_string()} else { if is_from { if (items.len() as i64) == 1i64 && (items[0i64 as usize].clone()).to_string() == ("*".to_string()).to_string() { "use ".to_string().to_string() + &path_str[..] + &"::*;".to_string().to_string()[..]} else {
        let mut item_parts = "".to_string().to_string();
        for idx in 0i64..(items.len() as i64) {
            let it = items[idx as usize].clone().to_string();
            if idx > 0i64 {
                item_parts = LzAdd::__add__(item_parts, ", ".to_string().to_string());
            }
            item_parts.push_str(&it.to_string());
        }
        LzAdd::__add__("use ".to_string().to_string() + &path_str[..] + &"::{".to_string().to_string()[..], item_parts) + &"}".to_string().to_string()[..]
    }} else { "use ".to_string().to_string() + &path_str[..] + &";".to_string().to_string()[..]}}};
}

pub fn gen_type_alias(mut name: String, ty: IrType) -> String {
    return "pub type ".to_string().to_string() + &name.to_string()[..] + &" = ".to_string().to_string()[..] + &rust_type(ty.clone())[..] + &";".to_string().to_string()[..];
}

pub fn gen_test_def(mut name: String, body: Vec<Stmt>, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return "#[test]\nfn ".to_string().to_string() + &name.to_string()[..] + &"() {\n".to_string().to_string()[..] + &gen_body(body.clone(), false, auto_mut_names(body.clone()), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())[..] + &"}".to_string().to_string()[..];
}

pub fn generic_sig_cd(mut gs: Vec<(String, Vec<IrType>)>) -> String {
    return if (gs.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let mut out = "<".to_string().to_string();
        for idx in 0i64..(gs.len() as i64) {
            if idx > 0i64 {
                out = LzAdd::__add__(out, ", ".to_string().to_string());
            }
            out = LzAdd::__add__(out, gs[idx as usize].clone().clone().0) + &": std::clone::Clone + std::fmt::Debug".to_string()[..];
        }
        LzAdd::__add__(out, ">".to_string().to_string())
    };
}

pub fn gen_struct_unapply(mut name: String, generics: Vec<(String, Vec<IrType>)>, mut fs: Vec<(String, IrType)>) -> String {
    let mut tys = "".to_string().to_string();
    let mut accs = "".to_string().to_string();
    let mut same: bool = true;
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        if idx > 0i64 {
            tys = tys + &", ".to_string().to_string()[..];
            accs = accs + &", ".to_string().to_string()[..];
        }
        tys = LzAdd::__add__(tys, rust_type(f.1.clone()));
        accs = LzAdd::__add__(accs + &"self.".to_string().to_string()[..], f.0.to_string()) + &".clone()".to_string().to_string()[..];
        if idx == 1i64 {
            same = (rust_type(fs[0i64 as usize].clone().clone().1.clone()) == rust_type(f.1.clone()));
        }
        if idx > 1i64 { if rust_type(fs[0i64 as usize].clone().clone().1.clone()) != rust_type(f.1.clone()) {
            same = false;
        }}
    }
    let mut accs_tup = accs.clone();
    if (fs.len() as i64) == 1i64 {
        tys = tys + &",".to_string()[..];
        accs_tup = accs_tup + &",".to_string()[..];
    }
    let mut out = "impl ".to_string().to_string() + &generic_sig_cd(generics.clone())[..] + &name.to_string()[..] + &generic_sig(generics.clone())[..] + &" {\n".to_string().to_string()[..];
    out = out + &"    fn __unapply__(&self) -> (".to_string().to_string()[..] + &tys[..] + &") {\n".to_string().to_string()[..];
    out = out + &"        return (".to_string().to_string()[..] + &accs_tup[..] + &");\n".to_string().to_string()[..];
    out = out + &"    }\n".to_string().to_string()[..];
    if same {
        out = out + &"\n".to_string().to_string()[..];
        out = out + &"    fn __unapply_seq__(&self) -> Vec<".to_string().to_string()[..] + &rust_type(fs[0i64 as usize].clone().clone().1.clone())[..] + &"> {\n".to_string().to_string()[..];
        out = out + &"        return vec![".to_string().to_string()[..] + &accs[..] + &"];\n".to_string().to_string()[..];
        out = out + &"    }\n".to_string().to_string()[..];
    }
    out = out + &"\n}\n".to_string().to_string()[..];
    return out;
}

pub fn split_method_name(mut n: String) -> (String, String) {
    let dot: i64 = find_dot_index(n.clone());
    return if dot >= 0i64 { (n[((0i64) as usize)..((dot) as usize)].to_string(), n[(((dot + 1i64)) as usize)..(((n.len() as i64)) as usize)].to_string()) } else { (n, "".to_string()) };
}

pub fn find_dot_index(mut n: String) -> i64 {
    return n.lz_find(".").unwrap_or(-1i64);
}

pub fn gen_item(i: Item, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match i.clone() {
        Item::FnDef { name: n, generics: gs, params: ps, ret: r, exc: rs, where_clause: wc, body: b } => {
            let __destruct_0: (String, String) = (split_method_name(n.clone())).clone();
            let ty: String = __destruct_0.0;
            let mut mn: String = __destruct_0.1;
            if (mn.len() as i64) > 0i64 {
                let im = ImplMethod { name: (mn).to_string(), params: (ps).clone(), ret: (r).clone(), exc: (rs).clone(), body: (b).clone() };
                let mut empty_atb: Vec<String> = Vec::new();
                LzAdd::__add__("impl ".to_string().to_string(), ty) + &" {\n".to_string().to_string()[..] + &gen_impl_method(im.clone(), false, empty_atb.clone(), user_fns.clone(), tbm.clone(), vem.clone())[..] + &"}\n".to_string().to_string()[..]
            } else {
                let is_main: bool = ((n).to_string() == ("main".to_string()).to_string());
                let typed_main: bool = is_main && !r_eq_unit(r.clone());
                let fn_name_s = (if typed_main { "__lz_main".to_string() } else { n.to_string() }).to_string();
                let pk = pack_lookup(user_fns.clone(), n.clone());
                let is_gen: bool = body_has_yield(b.clone());
                let ret_inner = {
                match r.clone() {
                    IrType::FnType { params: _p, ret: _rr } => {
                        let _p = *_p;
                        let _rr = *_rr;
                        fn_value_rust_type(r.clone())
                    }
                    _ => {
                        (if is_gen { LzAdd::__add__("Vec<".to_string().to_string(), rust_type(r.clone())) + &">".to_string()[..] } else { rust_type(r.clone()) })
                    }
                }
                    };
                let ret_s = if (is_main && !typed_main) { "".to_string().to_string() } else { (LzAdd::__add__(" -> ".to_string().to_string(), ret_inner)) };
                let auto_mut = auto_mut_names(b.clone());
                let body_s = gen_closure_ret_body(b.clone(), r.clone(), is_main && !typed_main, auto_mut.clone(), rs.clone(), user_fns.clone(), tbm.clone(), vem.clone());
                let def_s = default_shadow_lines(ps.clone(), rs.clone(), user_fns.clone(), tbm.clone(), vem.clone(), auto_mut.clone());
                let pro_s = LzAdd::__add__(def_s, (if is_gen { "    let mut __gen_vec = Vec::new();\n".to_string().to_string() } else { "".to_string().to_string() }));
                let epi_s = if is_gen { "    return __gen_vec;\n".to_string().to_string() } else { "".to_string().to_string() };
                let fndef = LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(LzAdd::__add__("pub fn ".to_string().to_string(), fn_name_s) + &generic_sig_default(gs_pack_filtered(gs.clone(), ps.clone(), pk.clone()), wc.clone())[..] + &"(".to_string().to_string()[..] + &fn_param_list_pack(ps.clone(), auto_mut.clone(), pk.clone())[..] + &")".to_string().to_string()[..], ret_s) + &" {\n".to_string().to_string()[..], pro_s), body_s), epi_s) + &"}".to_string().to_string()[..];
                if typed_main { LzAdd::__add__(fndef, "\npub fn main() {\n    std::process::exit(__lz_main() as i32);\n}".to_string().to_string()) } else { fndef }
            }
        }
        Item::StructDef { name: n, generics: gs, fields: fs } => {
            let struct_def = "#[derive(Debug, Clone, PartialEq)]\npub struct ".to_string().to_string() + &n.to_string()[..] + &generic_sig(gs.clone())[..] + &" {\n".to_string().to_string()[..] + &gen_struct_fields(fs.clone(), n.clone())[..] + &"}".to_string().to_string()[..];
            if (fs.len() as i64) > 0i64 { struct_def + &"\n\n".to_string().to_string()[..] + &gen_struct_unapply(n.clone(), gs.clone(), fs.clone())[..] } else { struct_def }
        }
        Item::EnumDef { name: n, generics: gs, variants: vs } => {
            "#[derive(Debug, Clone, PartialEq)]\npub enum ".to_string().to_string() + &n.to_string()[..] + &generic_sig(gs.clone())[..] + &" {\n".to_string().to_string()[..] + &gen_enum_variants(vs.clone(), n.clone())[..] + &"}".to_string().to_string()[..]
        }
        Item::Const { name: n, ty: t, value: v } => {
            gen_const_item(n.clone(), t.clone(), v.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
        Item::TraitDef { name: n, generics: gs, supertraits: sts, assoc_types: ats, methods: ms } => {
            gen_trait_def(n.clone(), gs.clone(), sts.clone(), ats.clone(), ms.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone())
        }
        Item::Impl { trait_: tr, for_type: ft, generics: gs, where_clause: wc, assoc_type_bindings: atb, methods: mns } => {
            gen_impl_def(tr.clone(), ft.clone(), gs.clone(), wc.clone(), atb.clone(), mns.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
        Item::UseStmt { path: pth, alias: al, items: its, is_from: fr } => {
            gen_use_stmt(pth.clone(), al.clone(), its.clone(), fr)
        }
        Item::TypeAlias { name: n, ty: t } => {
            gen_type_alias(n.clone(), t.clone())
        }
        Item::Test { name: n, body: b } => {
            gen_test_def(n.clone(), b.clone(), user_fns.clone(), tbm.clone(), vem.clone())
        }
        Item::CheckerBlock { name: n, ps_name: p } => {
            "fn ".to_string().to_string() + &n.to_string()[..] + &"(ps: &mut __Params) { unimplemented!() }".to_string().to_string()[..]
        }
        Item::ScriptMain { body: b } => {
            if (b.len() as i64) == 0i64 { "pub fn main() {\n}".to_string().to_string() } else { "pub fn main() {\n".to_string().to_string() + &gen_body(b.clone(), false, auto_mut_names(b.clone()), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())[..] + &"}".to_string().to_string()[..] }
        }
        Item::DuckDef { name: n, method_count: mc } => {
            "pub trait ".to_string().to_string() + &n.to_string()[..] + &" { /* ".to_string().to_string()[..] + &mc.to_string()[..] + &" methods */ }".to_string().to_string()[..]
        }
        Item::EmbedBlock { lang: lg, src: s, tier: tr, artifact: ar, dir_rel: dr, wrappers: ws } => {
            gen_embed_block(lg.clone(), s.clone(), tr.clone())
        }
        _ => {
            "// TODO Item ".to_string().to_string() + &display_item(i.clone())[..]
        }
    }
}

pub fn gen_embed_block(lang: String, src: String, tier: String) -> String {
    return if (tier).to_string() == ("src_tnr".to_string()).to_string() { "// #[embed(tnr)] \u{2014} tnr-embed feature \u{672a}\u{542f}\u{7528}".to_string().to_string() + &prefixed_lines(str_lines_of(src.clone()), "// ".to_string())[..] } else { if (tier).to_string() == ("src_raw".to_string()).to_string() { "// #[embed(".to_string().to_string() + &lang[..] + &")]".to_string().to_string()[..] + &prefixed_lines(str_lines_of(src.clone()), "".to_string())[..] } else { "// #[embed(".to_string().to_string() + &lang[..] + &")] \u{2192} Cli \u{6863}\u{ff1a}\u{6e90}\u{7801}\u{5df2}\u{6458}\u{51fa}\u{4e3a}\u{72ec}\u{7acb}\u{4ea7}\u{7269}\u{ff0c}\u{503c}\u{53ea}\u{8d70} argv + \u{5e8f}\u{5217}\u{5316}".to_string().to_string()[..] } };
}

pub fn prefixed_lines(mut ls: Vec<String>, prefix: String) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(ls.len() as i64) {
        out = out + &"\n".to_string().to_string()[..] + &prefix[..] + &ls[idx as usize].clone().to_string()[..];
    }
    return out;
}

pub fn str_lines_of(s: String) -> Vec<String> {
    let mut cs: Vec<String> = str_chars(s.clone());
    let mut out: Vec<String> = Vec::new();
    let mut cur = "".to_string().to_string();
    for idx in 0i64..(cs.len() as i64) {
        let c = cs[idx as usize].clone().to_string();
        if c == "\n".to_string() {
            out.push(strip_cr(cur.clone()));
            cur = "".to_string().to_string();
        } else {
            cur = cur + &c[..];
        }
    }
    if (cs.len() as i64) > 0i64 { if cs[(((cs.len() as i64) - 1i64) as usize)].clone().to_string() != "\n".to_string() { out.push(strip_cr(cur.clone())) } }
    return out;
}

pub fn strip_cr(l: String) -> String {
    let mut cs: Vec<String> = str_chars(l.clone());
    return if (cs.len() as i64) == 0i64 { "".to_string().to_string() } else { if cs[(((cs.len() as i64) - 1i64) as usize)].clone().to_string() == "\r".to_string() { chars_slice(cs.clone(), 0i64, (cs.len() as i64) - 1i64) } else { l } };
}

pub fn embed_wrappers(m: IrModule) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for idx in 0i64..(m.items.len() as i64) {
        match m.items[idx as usize].clone() {
            Item::EmbedBlock { lang: lg, src: s, tier: tr, artifact: ar, dir_rel: dr, wrappers: ws } => {
                for wi in 0i64..(ws.len() as i64) {
                    let w = ws[wi as usize].clone();
                    if !(str_in_list(out.clone(), w.clone())) { out.push(w.clone()) }
                }
            }
            _ => {
                ();
            }
        }
    }
    return out;
}

pub fn r_eq_unit(t: IrType) -> bool {
    match t.clone() {
        IrType::Unit => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn fn_param_list(mut ps: Vec<(String, IrType, bool, bool, bool, bool, Expr)>, auto_mut: String) -> String {
    return if (ps.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let p0 = ps[0i64 as usize].clone().clone();
        fn_param_str(p0.clone(), auto_mut.clone()) + &(if (ps.len() as i64) > 1i64 { ", ".to_string().to_string() + &fn_param_list(pl_tail(ps.clone()), auto_mut.clone())[..] } else { "".to_string() })
    };
}

pub fn fn_param_list_pack(mut ps: Vec<(String, IrType, bool, bool, bool, bool, Expr)>, auto_mut: String, pk: String) -> String {
    return if (ps.len() as i64) == 0i64 { "".to_string().to_string()} else {
        let p0 = ps[0i64 as usize].clone().clone();
        fn_param_str_pack(p0.clone(), auto_mut.clone(), pk.clone()) + &(if (ps.len() as i64) > 1i64 { ", ".to_string().to_string() + &fn_param_list_pack(pl_tail(ps.clone()), auto_mut.clone(), pk.clone())[..] } else { "".to_string() })
    };
}

pub fn fn_param_str_pack(p: (String, IrType, bool, bool, bool, bool, Expr), auto_mut: String, pk: String) -> String {
    return if (p.0).to_string() == ("args".to_string()).to_string() && (pack_kind(pk.clone())).to_string() != ("".to_string()).to_string() { (if auto_mut_has(auto_mut.clone(), p.0.clone()) { "mut ".to_string() } else { "".to_string() }).to_string() + &p.0.to_string()[..] + &": ".to_string().to_string()[..] + &pack_param_type(p.1.clone(), pk.clone())[..] } else { fn_param_str(p.clone(), auto_mut.clone()) };
}

pub fn default_shadow_lines(mut ps: Vec<(String, IrType, bool, bool, bool, bool, Expr)>, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, auto_mut: String) -> String {
    let mut out = String::new();
    for idx in 0i64..(ps.len() as i64) {
        let p = ps[idx as usize].clone().clone();
        if p.5 {
            let kw = (if auto_mut_has(auto_mut.clone(), p.0.clone()) { "mut ".to_string() } else { "".to_string() }).to_string();
            out = LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(LzAdd::__add__(out + &"    let ".to_string().to_string()[..], kw), p.0.to_string()) + &" = ".to_string().to_string()[..], p.0.to_string()) + &".unwrap_or_else(|| ".to_string().to_string()[..], gen_expr(p.6.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())) + &");\n".to_string().to_string()[..];
        }
    }
    return out;
}

pub fn pack_param_type(t: IrType, pk: String) -> String {
    let mut ts: Vec<String> = pack_types(pk.clone());
    let kind: String = pack_kind(pk.clone());
    return if (kind).to_string() == ("H".to_string()).to_string() {
        let mut hn = "i64".to_string().to_string();
        if (ts.len() as i64) > 0i64 {
            hn = ts[0i64 as usize].clone().to_string();
        }
        LzAdd::__add__("&[".to_string().to_string(), hn) + &"]".to_string().to_string()[..]
    } else { if (kind).to_string() == ("T".to_string()).to_string() && (ts.len() as i64) == 0i64 {
        let mut g_nm = "i64".to_string().to_string();
        let _ = match t.clone() {
            IrType::Tuple { elems: es } => {
                let es = *es;
                if (es.len() as i64) == 1i64 {
                    g_nm = rust_type(es[0i64 as usize].clone().clone());
                }
            }
            _ => {
                ()
            }
        };
        LzAdd::__add__("&[".to_string().to_string(), g_nm) + &"]".to_string().to_string()[..]
    } else {
        let mut inner = "".to_string().to_string();
        for idx in 0i64..(ts.len() as i64) {
            if idx > 0i64 {
                inner = LzAdd::__add__(inner, ", ".to_string().to_string());
            }
            inner.push_str(&ts[idx as usize].clone().to_string());
        }
        if (kind).to_string() == ("V".to_string()).to_string() {
            if (ts.len() as i64) > 0i64 {
                inner = LzAdd::__add__(inner, ", ".to_string().to_string());
            }
            inner = LzAdd::__add__(inner, "Vec<Box<dyn Any>>".to_string().to_string());
        }
        if (ts.len() as i64) == 1i64 { LzAdd::__add__("(".to_string().to_string(), inner) + &",)".to_string().to_string()[..] } else { LzAdd::__add__("(".to_string().to_string(), inner) + &")".to_string().to_string()[..] }
    }};
}

pub fn gs_pack_filtered(mut gs: Vec<(String, Vec<IrType>)>, mut ps: Vec<(String, IrType, bool, bool, bool, bool, Expr)>, pk: String) -> Vec<(String, Vec<IrType>)> {
    return if (pack_kind(pk.clone())).to_string() != ("T".to_string()).to_string() || (pack_types(pk.clone()).len() as i64) == 0i64 { gs.clone()} else {
        let mut pack_g = "".to_string().to_string();
        for idx in 0i64..(ps.len() as i64) {
            let p = ps[idx as usize].clone().clone();
            if p.0 == "args".to_string() {
                match p.1 {
                    IrType::Tuple { elems: es } => {
                        let es = *es;
                        if (es.len() as i64) == 1i64 {
                            let e0 = es[0i64 as usize].clone();
                            match e0.clone() {
                                IrType::Generic { name: g } => {
                                    pack_g = g.clone();
                                }
                                _ => {
                                    ()
                                }
                            }
                        }
                    }
                    _ => {
                        ()
                    }
                }
            }
        }
        let mut out: Vec<(String, Vec<IrType>)> = Vec::new();
        for idx in 0i64..(gs.len() as i64) {
            let g = gs[idx as usize].clone().clone();
            if (pack_g.len() as i64) == 0i64 || g.0 != pack_g { out.push(g.clone()) }
        }
        out
    };
}

pub fn body_has_yield(mut ss: Vec<Stmt>) -> bool {
    let mut found: bool = false;
    for idx in 0i64..(ss.len() as i64) {
        if stmt_has_yield(ss[idx as usize].clone().clone()) {
            found = true;
        }
    }
    return found;
}

pub fn stmt_has_yield(s: Stmt) -> bool {
    match s.clone() {
        Stmt::Yield { value: v } => {
            true
        }
        Stmt::YieldFrom { iter: it } => {
            true
        }
        Stmt::If { cond: c, then: th, els: el } => {
            block_has_yield(th.clone()) || maybe_block_has_yield(el.clone())
        }
        Stmt::For { var: v, iter: it, guard_e: g, body: b, else_body: eb } => {
            block_has_yield(b.clone()) || maybe_block_has_yield(eb.clone())
        }
        Stmt::While { cond: c, guard_e: g, body: b, else_body: eb } => {
            block_has_yield(b.clone()) || maybe_block_has_yield(eb.clone())
        }
        Stmt::Block { stmts: ss } => {
            let ss = *ss;
            body_has_yield(ss.clone())
        }
        Stmt::BlockLabel { label: l, body: b } => {
            block_has_yield(b.clone())
        }
        Stmt::Defer { body: b } => {
            block_has_yield(b.clone())
        }
        Stmt::WhileLet { pattern: p, expr: e, guard_e: g, body: b } => {
            block_has_yield(b.clone())
        }
        Stmt::TryCatch { body: b, catches: cs, else_body: eb, finally_body: fb } => {
            let mut found0: bool = block_has_yield(b.clone()) || maybe_block_has_yield(eb.clone()) || maybe_block_has_yield(fb.clone());
            for idx in 0i64..(cs.len() as i64) {
                if block_has_yield(cs[idx as usize].clone().clone().1.clone()) {
                    found0 = true;
                }
            }
            found0
        }
        Stmt::Match { scrutinee: sc, arms: as_ } => {
            let mut found0: bool = false;
            for idx in 0i64..(as_.len() as i64) {
                if block_has_yield(as_[idx as usize].clone().clone().2.clone()) {
                    found0 = true;
                }
            }
            found0
        }
        _ => {
            false
        }
    }
}

pub fn block_has_yield(b: BlockIR) -> bool {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            body_has_yield(ss.clone())
        }
    }
}

pub fn maybe_block_has_yield(mb: MaybeBlock) -> bool {
    match mb.clone() {
        MaybeBlock::YesBlock { value: b } => {
            block_has_yield(b.clone())
        }
        MaybeBlock::NoBlock => {
            false
        }
    }
}

pub fn fn_param_str(p: (String, IrType, bool, bool, bool, bool, Expr), auto_mut: String) -> String {
    return if p.5 { ((if auto_mut_has(auto_mut.clone(), p.0.clone()) { "mut ".to_string() } else { "".to_string() }).to_string()) + &p.0.to_string()[..] + &": Option<".to_string().to_string()[..] + &rust_type(p.1.clone())[..] + &">".to_string().to_string()[..] } else { ((if auto_mut_has(auto_mut.clone(), p.0.clone()) { "mut ".to_string() } else { "".to_string() }).to_string()) + &p.0.to_string()[..] + &": ".to_string().to_string()[..] + &rust_type(p.1.clone())[..] };
}

pub fn auto_mut_has(mut list: String, name: String) -> bool {
    return if (list.len() as i64) == 0i64 { false} else {
        let padded = ",".to_string().to_string() + &list[..] + &",".to_string()[..];
        str_contains(padded.clone(), ",".to_string().to_string() + &name[..] + &",".to_string()[..])
    };
}

pub fn pl_tail(mut ps: Vec<(String, IrType, bool, bool, bool, bool, Expr)>) -> Vec<(String, IrType, bool, bool, bool, bool, Expr)> {
    let mut out: Vec<(String, IrType, bool, bool, bool, bool, Expr)> = Vec::new();
    for idx in 1i64..(ps.len() as i64) {
        out.push(ps[idx as usize].clone().clone());
    }
    return out;
}

pub fn decl_has(decl: String, mut n: String) -> bool {
    return if (n.len() as i64) == 0i64 { false} else {
        let padded = ",".to_string().to_string() + &decl[..] + &",".to_string()[..];
        str_contains(padded.clone(), ",".to_string().to_string() + &n[..] + &",".to_string()[..])
    };
}

pub fn decl_add(mut decl: String, mut n: String) -> String {
    return if (n.len() as i64) == 0i64 { decl.clone()} else { if decl_has(decl.clone(), n.clone()) { decl.clone()} else {
        let sep = if (decl.len() as i64) > 0i64 { ",".to_string().to_string() } else { "".to_string().to_string() };
        LzAdd::__add__(decl, sep) + &n.to_string()[..]
    }};
}

pub fn decl_after_stmt(s: Stmt, mut decl: String) -> String {
    match s.clone() {
        Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
            decl_add(decl.clone(), n.clone())
        }
        _ => {
            decl.clone()
        }
    }
}

pub fn gen_closure_ret_body(mut ss: Vec<Stmt>, ret: IrType, is_main: bool, auto_mut: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if !is_fn_ty(ret.clone()) || (ss.len() as i64) != 1i64 { gen_body(ss.clone(), is_main, auto_mut.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())} else {
        match ss[0i64 as usize].clone() {
            Stmt::ExprStmt { expr: e } => {
                match e.clone() {
                    Expr::Lambda { params: _p, body: _b, ty: _t } => {
                        let _b = *_b;
                        LzAdd::__add__("    return Arc::new(".to_string().to_string(), gen_expr(e.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())) + &");\n".to_string().to_string()[..]
                    }
                    _ => {
                        gen_body(ss.clone(), is_main, auto_mut.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())
                    }
                }
            }
            Stmt::Return { value: MaybeExpr::YesExpr { value: inner } } => {
                match inner.clone() {
                    Expr::Lambda { params: _p, body: _b, ty: _t } => {
                        let _b = *_b;
                        LzAdd::__add__("    return Arc::new(".to_string().to_string(), gen_expr(inner.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone())) + &");\n".to_string().to_string()[..]
                    }
                    _ => {
                        gen_body(ss.clone(), is_main, auto_mut.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())
                    }
                }
            }
            _ => {
                gen_body(ss.clone(), is_main, auto_mut.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), "".to_string().to_string())
            }
        }
    };
}

pub fn is_fn_ty(t: IrType) -> bool {
    match t.clone() {
        IrType::FnType { params: _p, ret: _r } => {
            let _p = *_p;
            let _r = *_r;
            true
        }
        _ => {
            false
        }
    }
}

pub fn gen_body(mut ss: Vec<Stmt>, is_main: bool, auto_mut: String, fn_raises: MaybeIrType, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>, mut decl: String) -> String {
    let n: i64 = (ss.len() as i64);
    return if n == 0i64 { "    loop {\n        unimplemented!()\n    }\n".to_string().to_string()} else {
        let mut out = String::new();
        let mut scope = decl.clone();
        for idx in 0i64..n {
            let is_tail: bool = (idx == n - 1i64);
            out = LzAdd::__add__(out + &"    ".to_string().to_string()[..], gen_stmt(ss[idx as usize].clone().clone(), is_tail, is_main, auto_mut.clone(), fn_raises.clone(), user_fns.clone(), tbm.clone(), vem.clone(), scope.clone())) + &"\n".to_string().to_string()[..];
            scope = decl_after_stmt(ss[idx as usize].clone().clone(), scope.clone());
        }
        out
    };
}

pub fn stmt_type_label(s: Stmt) -> String {
    match s.clone() {
        Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
            "Let".to_string().to_string()
        }
        Stmt::ExprStmt { expr: e } => {
            "Expr".to_string().to_string()
        }
        Stmt::TryCatch { body: b, catches: cs, else_body: eb, finally_body: fb } => {
            "Try".to_string().to_string()
        }
        Stmt::Block { stmts: b } => {
            let b = *b;
            "Block".to_string().to_string()
        }
        Stmt::Defer { body: b } => {
            "Defer".to_string().to_string()
        }
        Stmt::If { cond: c, then: t, els: e } => {
            "If".to_string().to_string()
        }
        Stmt::For { var: v, iter: it, guard_e: g, body: b, else_body: eb } => {
            "For".to_string().to_string()
        }
        _ => {
            "Other".to_string().to_string()
        }
    }
}

pub fn auto_mut_names(mut ss: Vec<Stmt>) -> String {
    let mut out = String::new();
    for idx in 0i64..(ss.len() as i64) {
        out = scan_stmt_auto_mut(ss[idx as usize].clone().clone(), out.clone());
    }
    return out;
}

pub fn scan_stmt_auto_mut(s: Stmt, mut out: String) -> String {
    let mut acc = out.clone();
    match s.clone() {
        Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
            let mut acc0 = scan_expr_auto_mut(v.clone(), out.clone());
            if expr_has_var(v.clone(), n.clone()) { acc0 = add_var_auto_mut(Expr::Var { name: n.to_string(), ty: t.clone() }, acc0.clone()) } else { () }
            acc0
        }
        Stmt::Assign { target: tg, value: v } => {
            acc = add_var_auto_mut(tg.clone(), acc.clone());
            acc = scan_expr_auto_mut(tg.clone(), acc.clone());
            acc = scan_expr_auto_mut(v.clone(), acc.clone());
            acc
        }
        Stmt::ExprStmt { expr: e } => {
            scan_expr_auto_mut(e.clone(), out.clone())
        }
        Stmt::Return { value: v } => {
            match v.clone() {
                MaybeExpr::YesExpr { value: inner } => {
                    scan_expr_auto_mut(inner.clone(), out.clone())
                }
                MaybeExpr::NoExpr => {
                    out
                }
            }
        }
        Stmt::If { cond: c, then: t, els: e } => {
            acc = scan_expr_auto_mut(c.clone(), acc.clone());
            acc = scan_block_stmts_auto_mut(t.clone(), acc.clone());
            acc = scan_block_maybe_auto_mut(e.clone(), acc.clone());
            acc
        }
        _ => {
            out
        }
    }
}

pub fn scan_block_stmts_auto_mut(b: BlockIR, mut out: String) -> String {
    let mut acc = out.clone();
    match b.clone() {
        BlockIR::Block { stmts: bss, ty: bt } => {
            for idx in 0i64..(bss.len() as i64) {
                acc = scan_stmt_auto_mut(bss[idx as usize].clone().clone(), acc.clone());
            }
            acc
        }
    }
}

pub fn scan_block_maybe_auto_mut(mb: MaybeBlock, mut out: String) -> String {
    let mut acc = out.clone();
    match mb.clone() {
        MaybeBlock::YesBlock { value: es } => {
            scan_block_stmts_auto_mut(es.clone(), acc.clone())
        }
        MaybeBlock::NoBlock => {
            out
        }
    }
}

pub fn add_var_auto_mut(e: Expr, mut out: String) -> String {
    match e.clone() {
        Expr::Var { name: n, ty: t } => {
            if str_contains(out.clone(), n.clone()) { out.clone()} else {
                let sep = if (out.len() as i64) > 0i64 { ",".to_string().to_string() } else { "".to_string().to_string() };
                LzAdd::__add__(out, sep) + &n.to_string()[..]
            }
        }
        _ => {
            out.clone()
        }
    }
}

pub fn str_contains(mut s: String, mut sub: String) -> bool {
    return if (sub.len() as i64) == 0i64 { false } else { s.contains(&sub.to_string()) };
}

pub fn scan_expr_auto_mut(e: Expr, mut out: String) -> String {
    let mut acc = out.clone();
    match e.clone() {
        Expr::Call { callee: c, args: a, ty: t } => {
            let c = *c;
            let a = *a;
            acc = scan_expr_auto_mut(c.clone(), acc.clone());
            for idx in 0i64..(a.len() as i64) {
                acc = scan_expr_auto_mut(a[idx as usize].clone().clone(), acc.clone());
            }
            if callee_is_mut_fn(c.clone()) && (a.len() as i64) > 0i64 {
                acc = add_var_auto_mut(a[0i64 as usize].clone().clone(), acc.clone());
            }
            acc
        }
        Expr::MethodCall { receiver: r, method: m, args: a, ty: t } => {
            let r = *r;
            let a = *a;
            acc = add_var_auto_mut(r.clone(), acc.clone());
            acc = scan_expr_auto_mut(r.clone(), acc.clone());
            for idx in 0i64..(a.len() as i64) {
                acc = scan_expr_auto_mut(a[idx as usize].clone().clone(), acc.clone());
            }
            acc
        }
        Expr::IndexSet { base: b, key: k, value: v, ty: t } => {
            let b = *b;
            let k = *k;
            let v = *v;
            acc = add_var_auto_mut(b.clone(), acc.clone());
            acc = scan_expr_auto_mut(b.clone(), acc.clone());
            acc = scan_expr_auto_mut(k.clone(), acc.clone());
            acc = scan_expr_auto_mut(v.clone(), acc.clone());
            acc
        }
        Expr::AssignExpr { target: tg, value: v, ty: t } => {
            let tg = *tg;
            let v = *v;
            acc = add_var_auto_mut(tg.clone(), acc.clone());
            acc = scan_expr_auto_mut(tg.clone(), acc.clone());
            acc = scan_expr_auto_mut(v.clone(), acc.clone());
            acc
        }
        Expr::FieldAccess { base: b, field: f, ty: t } => {
            let b = *b;
            acc = add_var_auto_mut(b.clone(), acc.clone());
            scan_expr_auto_mut(b.clone(), acc.clone())
        }
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            acc = add_var_auto_mut(b.clone(), acc.clone());
            acc = scan_expr_auto_mut(b.clone(), acc.clone());
            scan_expr_auto_mut(k.clone(), acc.clone())
        }
        _ => {
            out
        }
    }
}

pub fn callee_is_mut_fn(c: Expr) -> bool {
    match c.clone() {
        Expr::Var { name: nn, ty: tt } => {
            if (nn).to_string() == ("add".to_string()).to_string() || (nn).to_string() == ("push".to_string()).to_string() || (nn).to_string() == ("append".to_string()).to_string() || (nn).to_string() == ("pop".to_string()).to_string() || (nn).to_string() == ("extend".to_string()).to_string() || (nn).to_string() == ("insert".to_string()).to_string() || (nn).to_string() == ("remove".to_string()).to_string() || (nn).to_string() == ("delete".to_string()).to_string() { true } else { false }
        }
        _ => {
            false
        }
    }
}

pub fn field_needs_box(ty: IrType, name: String) -> bool {
    match ty.clone() {
        IrType::Self_ => {
            true
        }
        IrType::Named { path: p, args: a } => {
            let a = *a;
            (p).to_string() == (name).to_string()
        }
        IrType::Opt { inner: i } => {
            let i = *i;
            match i.clone() {
                IrType::Self_ => {
                    true
                }
                IrType::Named { path: p, args: a } => {
                    let a = *a;
                    (p).to_string() == (name).to_string()
                }
                _ => {
                    false
                }
            }
        }
        _ => {
            false
        }
    }
}

pub fn field_ty_str(ty: IrType, name: String) -> String {
    return if field_needs_box(ty.clone(), name.clone()) {
        match ty.clone() {
            IrType::Opt { inner: i } => {
                let i = *i;
                LzAdd::__add__("Option<Box<".to_string().to_string(), box_inner_ty(i.clone(), name.clone())) + &">>".to_string().to_string()[..]
            }
            IrType::Named { path: p, args: a } => {
                let a = *a;
                if (p).to_string() == ("Option".to_string()).to_string() { LzAdd::__add__("Option<Box<".to_string().to_string(), rust_type(ty.clone())) + &">>".to_string().to_string()[..] } else { if (p).to_string() == ("Vec".to_string()).to_string() || (p).to_string() == ("List".to_string()).to_string() { LzAdd::__add__("Vec<Box<".to_string().to_string(), rust_type(a[0i64 as usize].clone())) + &">>".to_string().to_string()[..] } else { LzAdd::__add__("Box<".to_string().to_string(), rust_type(ty.clone())) + &">".to_string().to_string()[..] } }
            }
            _ => {
                LzAdd::__add__("Box<".to_string().to_string(), rust_type(ty.clone())) + &">".to_string().to_string()[..]
            }
        }
    } else { rust_type(ty.clone())};
}

pub fn box_inner_ty(i: IrType, name: String) -> String {
    match i.clone() {
        IrType::Self_ => {
            name
        }
        _ => {
            rust_type(i.clone())
        }
    }
}

pub fn gen_struct_fields(mut fs: Vec<(String, IrType)>, sname: String) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        out = LzAdd::__add__(LzAdd::__add__(out + &"    pub ".to_string().to_string()[..], f.0.to_string()) + &": ".to_string().to_string()[..], field_ty_str(f.1.clone(), sname.clone())) + &",\n".to_string().to_string()[..];
    }
    return out;
}

pub fn gen_enum_variants(mut vs: Vec<(String, Vec<(String, IrType)>)>, ename: String) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(vs.len() as i64) {
        let v = vs[idx as usize].clone().clone();
        out = LzAdd::__add__(LzAdd::__add__(out + &"    ".to_string().to_string()[..], v.0.to_string()), gen_enum_variant_body(v.1.clone(), ename.clone())) + &",\n".to_string().to_string()[..];
    }
    return out;
}

pub fn gen_enum_variant_body(mut fs: Vec<(String, IrType)>, ename: String) -> String {
    return if (fs.len() as i64) == 0i64 { "".to_string().to_string()} else { if variant_fields_named(fs.clone()) {
        let mut body = " {\n".to_string().to_string();
        for idx in 0i64..(fs.len() as i64) {
            let f = fs[idx as usize].clone().clone();
            body = LzAdd::__add__(LzAdd::__add__(body + &"        ".to_string().to_string()[..], f.0.to_string()) + &": ".to_string().to_string()[..], field_ty_str(f.1.clone(), ename.clone())) + &",\n".to_string().to_string()[..];
        }
        LzAdd::__add__(body, "    }".to_string().to_string())
    } else { "(".to_string().to_string() + &variant_field_types(fs.clone(), ename.clone())[..] + &")".to_string().to_string()[..]}};
}

pub fn variant_fields_named(mut fs: Vec<(String, IrType)>) -> bool {
    let mut all_named: bool = true;
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        if f.0 == "".to_string() {
            all_named = false;
        }
    }
    return all_named;
}

pub fn variant_field_types(mut fs: Vec<(String, IrType)>, ename: String) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(fs.len() as i64) {
        let f = fs[idx as usize].clone().clone();
        if idx > 0i64 {
            out = out + &", ".to_string().to_string()[..];
        }
        out = LzAdd::__add__(out, field_ty_str(f.1.clone(), ename.clone()));
    }
    return out;
}

pub fn gen_enum_variant_args(mut ts: Vec<IrType>) -> String {
    return if (ts.len() as i64) == 0i64 { "".to_string().to_string() } else { "(".to_string().to_string() + &type_rust_list(ts.clone())[..] + &")".to_string().to_string()[..] };
}

pub fn gen_const_item(mut n: String, t: IrType, v: Expr, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    match t.clone() {
        IrType::Str => {
            match v.clone() {
                Expr::LitStr { s: sv, ty: tv } => {
                    "const ".to_string().to_string() + &n.to_string()[..] + &": &str = \"".to_string().to_string()[..] + &esc_rust(sv.clone())[..] + &"\";".to_string().to_string()[..]
                }
                _ => {
                    "const ".to_string().to_string() + &n.to_string()[..] + &": String = ".to_string().to_string()[..] + &gen_expr(v.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone())[..] + &";".to_string().to_string()[..]
                }
            }
        }
        _ => {
            "const ".to_string().to_string() + &n.to_string()[..] + &": ".to_string().to_string()[..] + &rust_type(t.clone())[..] + &" = ".to_string().to_string()[..] + &gen_expr(v.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone())[..] + &";".to_string().to_string()[..]
        }
    }
}

pub fn is_magic_name(n: String) -> bool {
    return (n).to_string() == ("__name__".to_string()).to_string() || (n).to_string() == ("__file__".to_string()).to_string() || (n).to_string() == ("__package__".to_string()).to_string() || (n).to_string() == ("__path__".to_string()).to_string() || (n).to_string() == ("__doc__".to_string()).to_string() || (n).to_string() == ("__is_macro__".to_string()).to_string();
}

pub fn gen_magic_const(mut n: String, t: IrType, v: Expr, user_fns: Vec<String>, tbm: Vec<(String, Vec<(String, bool)>)>, vem: Vec<(String, Vec<(String, Vec<String>)>)>) -> String {
    return if (n).to_string() == ("__is_macro__".to_string()).to_string() { "const ".to_string().to_string() + &n.to_string()[..] + &": bool = ".to_string().to_string()[..] + &gen_expr(v.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone())[..] + &";".to_string().to_string()[..] } else { "const ".to_string().to_string() + &n.to_string()[..] + &": &str = ".to_string().to_string()[..] + &gen_expr(v.clone(), MaybeIrType::NoTy, user_fns.clone(), tbm.clone(), vem.clone())[..] + &";".to_string().to_string()[..] };
}

pub fn find_sub_byte(s: String, ch: String) -> i64 {
    let mut cs: Vec<String> = str_chars(s.clone());
    let mut at: i64 = -1i64;
    let mut off: i64 = 0i64;
    for idx in 0i64..(cs.len() as i64) {
        let mut c = cs[idx as usize].clone().to_string();
        if at < 0i64 && c == ch {
            at = off;
        }
        off += (c.len() as i64);
    }
    return at;
}

pub fn str_starts(s: String, pre: String) -> bool {
    let mut cs: Vec<String> = str_chars(s.clone());
    let mut ps: Vec<String> = str_chars(pre.clone());
    return if (ps.len() as i64) == 0i64 || (cs.len() as i64) < (ps.len() as i64) { false} else {
        let mut ok: bool = true;
        for i in 0i64..(ps.len() as i64) {
            if cs[i as usize].clone().to_string() != ps[i as usize].clone().to_string() {
                ok = false;
            }
        }
        ok
    };
}

pub fn str_after(s: String, pre: String) -> String {
    let mut cs: Vec<String> = str_chars(s.clone());
    let mut ps: Vec<String> = str_chars(pre.clone());
    let mut out = "".to_string().to_string();
    for i in 0i64..(cs.len() as i64) {
        if i >= (ps.len() as i64) {
            out = out + &cs[i as usize].clone().to_string()[..];
        }
    }
    return out;
}

pub fn str_split_semi(mut s: String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = s.to_string();
    let mut going: bool = true;
    while going {
        let p: i64 = find_sub_byte(rest.clone(), ";".to_string());
        if p >= 0i64 {
            let head = rest[((0i64) as usize)..((p) as usize)].to_string();
            let tail = rest[(((p + 1i64)) as usize)..(((rest.len() as i64)) as usize)].to_string();
            out.push(head);
            rest = tail;
        } else {
            if (rest.len() as i64) > 0i64 { out.push(rest.clone()) }
            going = false;
        }
    }
    return out;
}

pub fn count_char(mut s: String, ch: String) -> i64 {
    let mut n: i64 = 0i64;
    for idx in 0i64..(s.len() as i64) {
        if (s[((idx) as usize)..(((LzAdd::__add__(idx, 1i64))) as usize)].to_string()).to_string() == (ch).to_string() {
            n += 1i64;
        }
    }
    return n;
}

pub fn str_join_semi(mut ts: Vec<IrType>) -> String {
    let mut out = "".to_string().to_string();
    for idx in 0i64..(ts.len() as i64) {
        if idx > 0i64 {
            out = out + &";".to_string().to_string()[..];
        }
        out = LzAdd::__add__(out, rust_type(ts[idx as usize].clone().clone()));
    }
    return out;
}

pub fn pack_lookup(mut user_fns: Vec<String>, fn_name: String) -> String {
    let mut found = "".to_string().to_string();
    let vp = "@packV:".to_string().to_string() + &fn_name[..] + &"#".to_string().to_string()[..];
    let tp = "@packT:".to_string().to_string() + &fn_name[..] + &"#".to_string().to_string()[..];
    let hp = "@packH:".to_string().to_string() + &fn_name[..] + &"#".to_string().to_string()[..];
    for idx in 0i64..(user_fns.len() as i64) {
        let e = user_fns[idx as usize].clone().to_string();
        if str_starts(e.clone(), vp.clone()) {
            found = LzAdd::__add__("V#".to_string().to_string(), str_after(e.clone(), vp.clone()));
        } else { if str_starts(e.clone(), tp.clone()) {
            found = LzAdd::__add__("T#".to_string().to_string(), str_after(e.clone(), tp.clone()));
        } else { if str_starts(e.clone(), hp.clone()) {
            found = LzAdd::__add__("H#".to_string().to_string(), str_after(e.clone(), hp.clone()));
        }}}
    }
    return found;
}

pub fn pack_kind(mut pk: String) -> String {
    return if (pk.len() as i64) == 0i64 { "".to_string().to_string() } else { pk[((0i64) as usize)..((1i64) as usize)].to_string() };
}

pub fn pack_idx(mut pk: String) -> i64 {
    return if (pk.len() as i64) == 0i64 { -1i64} else {
        let rest: String = pk[((2i64) as usize)..(((pk.len() as i64)) as usize)].to_string();
        let eq: i64 = find_sub_byte(rest.clone(), "=".to_string());
        if eq >= 0i64 { count_char(rest[((0i64) as usize)..((eq) as usize)].to_string().clone(), "|".to_string()) } else { -1i64 }
    };
}

pub fn pack_types(mut pk: String) -> Vec<String> {
    return if (pk.len() as i64) == 0i64 { Vec::<String>::new()} else {
        let rest: String = pk[((2i64) as usize)..(((pk.len() as i64)) as usize)].to_string();
        let eq: i64 = find_sub_byte(rest.clone(), "=".to_string());
        if eq >= 0i64 { str_split_semi(rest[(((LzAdd::__add__(eq, 1i64))) as usize)..(((rest.len() as i64)) as usize)].to_string()) } else { Vec::<String>::new() }
    };
}

pub fn is_generic_irtype(t: IrType) -> bool {
    match t.clone() {
        IrType::Generic { name: g } => {
            true
        }
        _ => {
            false
        }
    }
}

pub fn calls_of_module(m: IrModule) -> Vec<(String, Vec<IrType>)> {
    let mut acc: Vec<(String, Vec<IrType>)> = Vec::new();
    for idx in 0i64..(m.items.len() as i64) {
        let it = m.items[idx as usize].clone();
        match it.clone() {
            Item::FnDef { name: n, generics: gs, params: ps, ret: r, exc: rs, where_clause: wc, body: b } => {
                acc = calls_in_stmts(b.clone(), acc.clone());
            }
            Item::Const { name: n, ty: t, value: v } => {
                acc = calls_in_expr(v.clone(), acc.clone());
            }
            Item::ScriptMain { body: b } => {
                acc = calls_in_stmts(b.clone(), acc.clone());
            }
            Item::Test { name: n, body: b } => {
                acc = calls_in_stmts(b.clone(), acc.clone());
            }
            Item::Impl { trait_: tr, for_type: ft, generics: gs, where_clause: wc, assoc_type_bindings: atb, methods: ms } => {
                for mi in 0i64..(ms.len() as i64) {
                    acc = calls_in_stmts(ms[mi as usize].clone().body.clone(), acc.clone());
                }
            }
            _ => {
                ();
            }
        }
    }
    return acc;
}

pub fn calls_in_block(b: BlockIR, acc: Vec<(String, Vec<IrType>)>) -> Vec<(String, Vec<IrType>)> {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            calls_in_stmts(ss.clone(), acc.clone())
        }
    }
}

pub fn calls_in_maybe_block(mb: MaybeBlock, acc: Vec<(String, Vec<IrType>)>) -> Vec<(String, Vec<IrType>)> {
    match mb.clone() {
        MaybeBlock::YesBlock { value: b } => {
            calls_in_block(b.clone(), acc.clone())
        }
        MaybeBlock::NoBlock => {
            acc
        }
    }
}

pub fn calls_in_maybe_expr(me: MaybeExpr, acc: Vec<(String, Vec<IrType>)>) -> Vec<(String, Vec<IrType>)> {
    match me.clone() {
        MaybeExpr::YesExpr { value: e } => {
            calls_in_expr(e.clone(), acc.clone())
        }
        MaybeExpr::NoExpr => {
            acc
        }
    }
}

pub fn calls_in_stmts(mut ss: Vec<Stmt>, mut acc0: Vec<(String, Vec<IrType>)>) -> Vec<(String, Vec<IrType>)> {
    let mut acc: Vec<(String, Vec<IrType>)> = acc0.clone();
    for idx in 0i64..(ss.len() as i64) {
        acc = calls_in_stmt(ss[idx as usize].clone().clone(), acc.clone());
    }
    return acc;
}

pub fn calls_in_stmt(s: Stmt, mut acc0: Vec<(String, Vec<IrType>)>) -> Vec<(String, Vec<IrType>)> {
    let mut acc: Vec<(String, Vec<IrType>)> = acc0.clone();
    match s.clone() {
        Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
            calls_in_expr(v.clone(), acc.clone())
        }
        Stmt::Assign { target: tg, value: v } => {
            calls_in_expr(v.clone(), calls_in_expr(tg.clone(), acc.clone()))
        }
        Stmt::Return { value: v } => {
            calls_in_maybe_expr(v.clone(), acc.clone())
        }
        Stmt::ExprStmt { expr: e } => {
            calls_in_expr(e.clone(), acc.clone())
        }
        Stmt::If { cond: c, then: th, els: el } => {
            let mut a1: Vec<(String, Vec<IrType>)> = calls_in_expr(c.clone(), acc.clone());
            calls_in_maybe_block(el.clone(), calls_in_block(th.clone(), a1.clone()))
        }
        Stmt::For { var: v, iter: it, guard_e: g, body: b, else_body: eb } => {
            let mut a1: Vec<(String, Vec<IrType>)> = calls_in_expr(it.clone(), acc.clone());
            let a2: Vec<(String, Vec<IrType>)> = calls_in_maybe_expr(g.clone(), a1.clone());
            calls_in_maybe_block(eb.clone(), calls_in_block(b.clone(), a2.clone()))
        }
        Stmt::While { cond: c, guard_e: g, body: b, else_body: eb } => {
            let mut a1: Vec<(String, Vec<IrType>)> = calls_in_expr(c.clone(), acc.clone());
            let a2: Vec<(String, Vec<IrType>)> = calls_in_maybe_expr(g.clone(), a1.clone());
            calls_in_maybe_block(eb.clone(), calls_in_block(b.clone(), a2.clone()))
        }
        Stmt::Block { stmts: ss } => {
            let ss = *ss;
            calls_in_stmts(ss.clone(), acc.clone())
        }
        Stmt::Match { scrutinee: sc, arms: as_ } => {
            let mut a1: Vec<(String, Vec<IrType>)> = calls_in_expr(sc.clone(), acc.clone());
            for idx in 0i64..(as_.len() as i64) {
                let arm = as_[idx as usize].clone().clone();
                let a2 = calls_in_maybe_expr(arm.1.clone(), a1.clone());
                a1 = calls_in_block(arm.2.clone(), a2.clone());
            }
            a1
        }
        Stmt::Yield { value: v } => {
            calls_in_expr(v.clone(), acc.clone())
        }
        Stmt::YieldFrom { iter: it } => {
            calls_in_expr(it.clone(), acc.clone())
        }
        Stmt::Raise { value: v } => {
            calls_in_expr(v.clone(), acc.clone())
        }
        Stmt::Assert { cond: c } => {
            calls_in_expr(c.clone(), acc.clone())
        }
        Stmt::Defer { body: b } => {
            calls_in_block(b.clone(), acc.clone())
        }
        Stmt::BlockLabel { label: l, body: b } => {
            calls_in_block(b.clone(), acc.clone())
        }
        Stmt::WhileLet { pattern: p, expr: e, guard_e: g, body: b } => {
            let mut a1: Vec<(String, Vec<IrType>)> = calls_in_expr(e.clone(), acc.clone());
            let a2: Vec<(String, Vec<IrType>)> = calls_in_maybe_expr(g.clone(), a1.clone());
            calls_in_block(b.clone(), a2.clone())
        }
        Stmt::TryCatch { body: b, catches: cs, else_body: eb, finally_body: fb } => {
            let mut a1: Vec<(String, Vec<IrType>)> = calls_in_block(b.clone(), acc.clone());
            for idx in 0i64..(cs.len() as i64) {
                a1 = calls_in_block(cs[idx as usize].clone().clone().1.clone(), a1.clone());
            }
            let a2: Vec<(String, Vec<IrType>)> = calls_in_maybe_block(eb.clone(), a1.clone());
            calls_in_maybe_block(fb.clone(), a2.clone())
        }
        _ => {
            acc
        }
    }
}

pub fn calls_in_expr(e: Expr, mut acc0: Vec<(String, Vec<IrType>)>) -> Vec<(String, Vec<IrType>)> {
    let mut acc: Vec<(String, Vec<IrType>)> = acc0.clone();
    match e.clone() {
        Expr::Call { callee: c, args: a, ty: t } => {
            let c = *c;
            let a = *a;
            let _ = match c.clone() {
                Expr::Var { name: n, ty: t2 } => {
                    let mut ts: Vec<IrType> = Vec::new();
                    for idx in 0i64..(a.len() as i64) {
                        ts.push(expr_ty(a[idx as usize].clone().clone()));
                    }
                    acc.push((n, ts))
                }
                _ => {
                    ()
                }
            };
            acc = calls_in_expr(c.clone(), acc.clone());
            for idx in 0i64..(a.len() as i64) {
                acc = calls_in_expr(a[idx as usize].clone().clone(), acc.clone());
            }
            acc
        }
        Expr::MethodCall { receiver: r, method: m, args: a, ty: t } => {
            let r = *r;
            let a = *a;
            acc = calls_in_expr(r.clone(), acc.clone());
            for idx in 0i64..(a.len() as i64) {
                acc = calls_in_expr(a[idx as usize].clone().clone(), acc.clone());
            }
            acc
        }
        Expr::FieldAccess { base: b, field: f, ty: t } => {
            let b = *b;
            calls_in_expr(b.clone(), acc.clone())
        }
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            calls_in_expr(k.clone(), calls_in_expr(b.clone(), acc.clone()))
        }
        Expr::IndexSet { base: b, key: k, value: v, ty: t } => {
            let b = *b;
            let k = *k;
            let v = *v;
            calls_in_expr(v.clone(), calls_in_expr(k.clone(), calls_in_expr(b.clone(), acc.clone())))
        }
        Expr::BinOp { op: o, lhs: l, rhs: r, ty: t } => {
            let l = *l;
            let r = *r;
            calls_in_expr(r.clone(), calls_in_expr(l.clone(), acc.clone()))
        }
        Expr::UnOp { op: o, operand: p, ty: t } => {
            let p = *p;
            calls_in_expr(p.clone(), acc.clone())
        }
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            let mut a1: Vec<(String, Vec<IrType>)> = acc.clone();
            for idx in 0i64..(fs.len() as i64) {
                a1 = calls_in_expr(fs[idx as usize].clone().clone().1.clone(), a1.clone());
            }
            a1
        }
        Expr::EnumCtor { enum_name: en, variant: v, args: a, ty: t } => {
            let a = *a;
            let mut a1: Vec<(String, Vec<IrType>)> = acc.clone();
            for idx in 0i64..(a.len() as i64) {
                a1 = calls_in_expr(a[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        Expr::EnumFieldGet { base: b, enum_name: en, variants: vs, field: f, ty: t } => {
            let b = *b;
            calls_in_expr(b.clone(), acc.clone())
        }
        Expr::Cast { inner: i, target: tg, ty: t } => {
            let i = *i;
            calls_in_expr(i.clone(), acc.clone())
        }
        Expr::MagicCall { magic: m, args: a, ty: t } => {
            let a = *a;
            let mut a1: Vec<(String, Vec<IrType>)> = acc.clone();
            for idx in 0i64..(a.len() as i64) {
                a1 = calls_in_expr(a[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        Expr::IfExpr { cond: c, then: th, els: el, ty: t } => {
            let c = *c;
            let th = *th;
            let el = *el;
            calls_in_expr(el.clone(), calls_in_expr(th.clone(), calls_in_expr(c.clone(), acc.clone())))
        }
        Expr::Lambda { params: ps, body: b, ty: t } => {
            let b = *b;
            calls_in_expr(b.clone(), acc.clone())
        }
        Expr::Pipe { receiver: r, callee: c, args: a, ty: t } => {
            let r = *r;
            let c = *c;
            let a = *a;
            let mut a1: Vec<(String, Vec<IrType>)> = calls_in_expr(c.clone(), calls_in_expr(r.clone(), acc.clone()));
            for idx in 0i64..(a.len() as i64) {
                a1 = calls_in_expr(a[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        Expr::TupleLit { elems: es, ty: t } => {
            let es = *es;
            let mut a1: Vec<(String, Vec<IrType>)> = acc.clone();
            for idx in 0i64..(es.len() as i64) {
                a1 = calls_in_expr(es[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        Expr::ListLit { items: xs, ty: t } => {
            let xs = *xs;
            let mut a1: Vec<(String, Vec<IrType>)> = acc.clone();
            for idx in 0i64..(xs.len() as i64) {
                a1 = calls_in_expr(xs[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        Expr::BlockExpr { stmts: ss, ty: t } => {
            calls_in_stmts(ss.clone(), acc.clone())
        }
        Expr::GenExpr { yield_of: y, ty: t } => {
            let y = *y;
            calls_in_expr(y.clone(), acc.clone())
        }
        Expr::Paren { inner: i, ty: t } => {
            let i = *i;
            calls_in_expr(i.clone(), acc.clone())
        }
        Expr::Range { end: en, inclusive: inc, ty: t } => {
            let en = *en;
            calls_in_expr(en, acc.clone())
        }
        Expr::Dict { pairs: ps, ty: t } => {
            let ps = *ps;
            let mut a1: Vec<(String, Vec<IrType>)> = acc.clone();
            for idx in 0i64..(ps.len() as i64) {
                let pr = ps[idx as usize].clone().clone();
                a1 = calls_in_expr(pr.1.clone(), calls_in_expr(pr.0.clone(), a1.clone()));
            }
            a1
        }
        Expr::AssignExpr { target: tg, value: v, ty: t } => {
            let tg = *tg;
            let v = *v;
            calls_in_expr(v.clone(), calls_in_expr(tg.clone(), acc.clone()))
        }
        Expr::ImplicitConvert { source: s, target_ty: tt, ty: t } => {
            let s = *s;
            calls_in_expr(s.clone(), acc.clone())
        }
        _ => {
            acc
        }
    }
}

pub fn bound_names_of_module(m: IrModule) -> Vec<String> {
    let mut acc: Vec<String> = Vec::new();
    for idx in 0i64..(m.items.len() as i64) {
        let it = m.items[idx as usize].clone();
        match it.clone() {
            Item::FnDef { name: n, generics: gs, params: ps, ret: r, exc: rs, where_clause: wc, body: b } => {
                acc = add_name(acc.clone(), n.clone());
                for pi in 0i64..(ps.len() as i64) {
                    acc = add_name(acc.clone(), ps[pi as usize].clone().0.clone());
                }
                acc = bound_in_stmts(b.clone(), acc.clone());
            }
            Item::Const { name: n, ty: t, value: v } => {
                acc = add_name(acc.clone(), n.clone());
            }
            Item::StructDef { name: n, generics: gs, fields: fs } => {
                acc = add_name(acc.clone(), n.clone());
                for fi in 0i64..(fs.len() as i64) {
                    acc = add_name(acc.clone(), fs[fi as usize].clone().0.clone());
                }
            }
            Item::EnumDef { name: n, generics: gs, variants: vs } => {
                acc = add_name(acc.clone(), n.clone());
            }
            Item::ScriptMain { body: b } => {
                acc = bound_in_stmts(b.clone(), acc.clone());
            }
            Item::Test { name: n, body: b } => {
                acc = bound_in_stmts(b.clone(), acc.clone());
            }
            Item::Impl { trait_: tr, for_type: ft, generics: gs, where_clause: wc, assoc_type_bindings: atb, methods: ms } => {
                for mi in 0i64..(ms.len() as i64) {
                    let mm = ms[mi as usize].clone();
                    for pi in 0i64..(mm.params.len() as i64) {
                        acc = add_name(acc.clone(), mm.params[pi as usize].clone().0.clone());
                    }
                    acc = bound_in_stmts(mm.body.clone(), acc.clone());
                }
            }
            _ => {
                ();
            }
        }
    }
    return acc;
}

pub fn add_name(mut acc: Vec<String>, mut n: String) -> Vec<String> {
    return if (n.len() as i64) == 0i64 { acc.clone() } else { { let mut __cat = acc.clone(); __cat.extend(vec![n.to_string()]); __cat } };
}

pub fn bound_in_stmts(mut ss: Vec<Stmt>, mut acc0: Vec<String>) -> Vec<String> {
    let mut acc: Vec<String> = acc0.clone();
    for idx in 0i64..(ss.len() as i64) {
        acc = bound_in_stmt(ss[idx as usize].clone().clone(), acc.clone());
    }
    return acc;
}

pub fn bound_in_block(b: BlockIR, acc: Vec<String>) -> Vec<String> {
    match b.clone() {
        BlockIR::Block { stmts: ss, ty: t } => {
            bound_in_stmts(ss.clone(), acc.clone())
        }
    }
}

pub fn bound_in_maybe_block(mb: MaybeBlock, acc: Vec<String>) -> Vec<String> {
    match mb.clone() {
        MaybeBlock::YesBlock { value: b } => {
            bound_in_block(b.clone(), acc.clone())
        }
        MaybeBlock::NoBlock => {
            acc
        }
    }
}

pub fn bound_in_stmt(s: Stmt, mut acc0: Vec<String>) -> Vec<String> {
    let mut acc: Vec<String> = acc0.clone();
    match s.clone() {
        Stmt::Let { name: n, ty: t, value: v, is_mut: m, is_ref: r } => {
            bound_in_expr(v.clone(), add_name(acc.clone(), n.clone()))
        }
        Stmt::Assign { target: tg, value: v } => {
            bound_in_expr(v.clone(), bound_in_expr(tg.clone(), acc.clone()))
        }
        Stmt::ExprStmt { expr: e } => {
            bound_in_expr(e.clone(), acc.clone())
        }
        Stmt::Return { value: v } => {
            match v.clone() {
                MaybeExpr::YesExpr { value: e } => {
                    bound_in_expr(e.clone(), acc.clone())
                }
                MaybeExpr::NoExpr => {
                    acc
                }
            }
        }
        Stmt::If { cond: c, then: th, els: el } => {
            let mut a1: Vec<String> = bound_in_expr(c.clone(), acc.clone());
            bound_in_maybe_block(el.clone(), bound_in_block(th.clone(), a1.clone()))
        }
        Stmt::For { var: v, iter: it, guard_e: g, body: b, else_body: eb } => {
            let mut a1: Vec<String> = bound_in_expr(it.clone(), add_name(acc.clone(), v.clone()));
            let a2: Vec<String> = {
match g.clone() {
    MaybeExpr::YesExpr { value: ge } => {
        bound_in_expr(ge.clone(), a1.clone())
    }
    MaybeExpr::NoExpr => {
        a1
    }
}
    };
            bound_in_maybe_block(eb.clone(), bound_in_block(b.clone(), a2.clone()))
        }
        Stmt::While { cond: c, guard_e: g, body: b, else_body: eb } => {
            let mut a1: Vec<String> = bound_in_expr(c.clone(), acc.clone());
            bound_in_maybe_block(eb.clone(), bound_in_block(b.clone(), a1.clone()))
        }
        Stmt::Block { stmts: ss } => {
            let ss = *ss;
            bound_in_stmts(ss.clone(), acc.clone())
        }
        Stmt::Match { scrutinee: sc, arms: as_ } => {
            let mut a1: Vec<String> = bound_in_expr(sc.clone(), acc.clone());
            for idx in 0i64..(as_.len() as i64) {
                let arm = as_[idx as usize].clone().clone();
                let a2 = {
match arm.1 {
    MaybeExpr::YesExpr { value: ge } => {
        bound_in_expr(ge.clone(), a1.clone())
    }
    MaybeExpr::NoExpr => {
        a1.clone()
    }
}
    };
                a1 = bound_in_block(arm.2.clone(), a2.clone());
            }
            a1
        }
        Stmt::Raise { value: v } => {
            bound_in_expr(v.clone(), acc.clone())
        }
        Stmt::Assert { cond: c } => {
            bound_in_expr(c.clone(), acc.clone())
        }
        Stmt::Yield { value: v } => {
            bound_in_expr(v.clone(), acc.clone())
        }
        Stmt::YieldFrom { iter: it } => {
            bound_in_expr(it.clone(), acc.clone())
        }
        Stmt::Defer { body: b } => {
            bound_in_block(b.clone(), acc.clone())
        }
        Stmt::BlockLabel { label: l, body: b } => {
            bound_in_block(b.clone(), acc.clone())
        }
        Stmt::WhileLet { pattern: p, expr: e, guard_e: g, body: b } => {
            let mut a1: Vec<String> = bound_in_expr(e.clone(), acc.clone());
            bound_in_block(b.clone(), a1.clone())
        }
        Stmt::TryCatch { body: b, catches: cs, else_body: eb, finally_body: fb } => {
            let mut a1: Vec<String> = bound_in_block(b.clone(), acc.clone());
            for idx in 0i64..(cs.len() as i64) {
                a1 = bound_in_block(cs[idx as usize].clone().clone().1.clone(), a1.clone());
            }
            let a2: Vec<String> = bound_in_maybe_block(eb.clone(), a1.clone());
            bound_in_maybe_block(fb.clone(), a2.clone())
        }
        _ => {
            acc
        }
    }
}

pub fn bound_in_expr(e: Expr, mut acc0: Vec<String>) -> Vec<String> {
    let mut acc: Vec<String> = acc0.clone();
    match e.clone() {
        Expr::Lambda { params: ps, body: b, ty: t } => {
            let b = *b;
            let mut a1: Vec<String> = acc.clone();
            for idx in 0i64..(ps.len() as i64) {
                a1 = add_name(a1.clone(), ps[idx as usize].clone().to_string());
            }
            bound_in_expr(b.clone(), a1.clone())
        }
        Expr::Call { callee: c, args: a, ty: t } => {
            let c = *c;
            let a = *a;
            let mut a1: Vec<String> = bound_in_expr(c.clone(), acc.clone());
            for idx in 0i64..(a.len() as i64) {
                a1 = bound_in_expr(a[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        Expr::MethodCall { receiver: r, method: m, args: a, ty: t } => {
            let r = *r;
            let a = *a;
            let mut a1: Vec<String> = bound_in_expr(r.clone(), acc.clone());
            for idx in 0i64..(a.len() as i64) {
                a1 = bound_in_expr(a[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        Expr::BinOp { op: o, lhs: l, rhs: r, ty: t } => {
            let l = *l;
            let r = *r;
            bound_in_expr(r.clone(), bound_in_expr(l.clone(), acc.clone()))
        }
        Expr::IndexGet { base: b, key: k, ty: t } => {
            let b = *b;
            let k = *k;
            bound_in_expr(k.clone(), bound_in_expr(b.clone(), acc.clone()))
        }
        Expr::IndexSet { base: b, key: k, value: v, ty: t } => {
            let b = *b;
            let k = *k;
            let v = *v;
            bound_in_expr(v.clone(), bound_in_expr(k.clone(), bound_in_expr(b.clone(), acc.clone())))
        }
        Expr::FieldAccess { base: b, field: f, ty: t } => {
            let b = *b;
            bound_in_expr(b.clone(), acc.clone())
        }
        Expr::Cast { inner: i, target: tg, ty: t } => {
            let i = *i;
            bound_in_expr(i.clone(), acc.clone())
        }
        Expr::Paren { inner: i, ty: t } => {
            let i = *i;
            bound_in_expr(i.clone(), acc.clone())
        }
        Expr::IfExpr { cond: c, then: th, els: el, ty: t } => {
            let c = *c;
            let th = *th;
            let el = *el;
            bound_in_expr(el.clone(), bound_in_expr(th.clone(), bound_in_expr(c.clone(), acc.clone())))
        }
        Expr::TupleLit { elems: es, ty: t } => {
            let es = *es;
            let mut a1: Vec<String> = acc.clone();
            for idx in 0i64..(es.len() as i64) {
                a1 = bound_in_expr(es[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        Expr::ListLit { items: xs, ty: t } => {
            let xs = *xs;
            let mut a1: Vec<String> = acc.clone();
            for idx in 0i64..(xs.len() as i64) {
                a1 = bound_in_expr(xs[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        Expr::BlockExpr { stmts: ss, ty: t } => {
            bound_in_stmts(ss.clone(), acc.clone())
        }
        Expr::StructCtor { name: n, fields: fs, ty: t } => {
            let fs = *fs;
            let mut a1: Vec<String> = acc.clone();
            for idx in 0i64..(fs.len() as i64) {
                a1 = bound_in_expr(fs[idx as usize].clone().clone().1.clone(), a1.clone());
            }
            a1
        }
        Expr::EnumCtor { enum_name: en, variant: v, args: a, ty: t } => {
            let a = *a;
            let mut a1: Vec<String> = acc.clone();
            for idx in 0i64..(a.len() as i64) {
                a1 = bound_in_expr(a[idx as usize].clone().clone(), a1.clone());
            }
            a1
        }
        _ => {
            acc
        }
    }
}

pub fn bound_names_has(mut names: Vec<String>, n: String) -> bool {
    let mut found: bool = false;
    for idx in 0i64..(names.len() as i64) {
        if (names[idx as usize].clone()).to_string() == (n).to_string() {
            found = true;
        }
    }
    return found;
}

pub fn is_builtin_fn_name(n: String) -> bool {
    let mut builtins: Vec<String> = vec!["print".to_string(), "panic".to_string(), "panic!".to_string(), "len".to_string(), "set!".to_string(), "sorted".to_string(), "reversed".to_string(), "min".to_string(), "max".to_string(), "sum".to_string(), "abs".to_string(), "zip".to_string(), "Dict".to_string(), "Set".to_string(), "HashMap".to_string(), "HashSet".to_string(), "range".to_string(), "int".to_string(), "str".to_string(), "float".to_string(), "bool".to_string(), "list".to_string(), "dict".to_string(), "tuple".to_string(), "type".to_string(), "spawn".to_string(), "await".to_string(), "read".to_string(), "input".to_string(), "open".to_string(), "Some".to_string(), "None".to_string(), "Ok".to_string(), "Err".to_string(), "comp!".to_string(), "dict_comp!".to_string(), "set_comp!".to_string(), "comp_mid!".to_string(), "comp_leaf!".to_string(), "dict_comp_mid!".to_string(), "dict_comp_leaf!".to_string(), "set_comp_mid!".to_string(), "set_comp_leaf!".to_string(), "comp_outer!".to_string(), "dict_comp_outer!".to_string(), "set_comp_outer!".to_string(), "assert".to_string(), "raise".to_string(), "pass".to_string(), "format".to_string(), "repr".to_string(), "id".to_string(), "hash".to_string(), "chr".to_string(), "ord".to_string(), "divmod".to_string(), "round".to_string(), "any".to_string(), "all".to_string(), "enumerate".to_string(), "map".to_string(), "filter".to_string()];
    let mut found: bool = false;
    for idx in 0i64..(builtins.len() as i64) {
        if (builtins[idx as usize].clone()).to_string() == (n).to_string() {
            found = true;
        }
    }
    return found;
}

pub fn str_ends(s: String, suf: String) -> bool {
    let mut cs: Vec<String> = str_chars(s.clone());
    let mut ss: Vec<String> = str_chars(suf.clone());
    return if (ss.len() as i64) == 0i64 || (cs.len() as i64) < (ss.len() as i64) { false} else {
        let off: i64 = (cs.len() as i64) - (ss.len() as i64);
        let mut ok: bool = true;
        for i in 0i64..(ss.len() as i64) {
            if cs[((LzAdd::__add__(off, i)) as usize)].clone().to_string() != ss[i as usize].clone().to_string() {
                ok = false;
            }
        }
        ok
    };
}

pub fn extern_stub_lines(m: IrModule, user_fns: Vec<String>, decl_names: Vec<String>, wrappers: Vec<String>) -> String {
    let mut calls: Vec<(String, Vec<IrType>)> = calls_of_module(m.clone());
    let mut names: Vec<String> = Vec::new();
    let mut arities: Vec<i64> = Vec::new();
    for idx in 0i64..(calls.len() as i64) {
        let c = calls[idx as usize].clone().clone();
        let mut n = c.0.clone();
        let ar = (c.1.len() as i64);
        if !is_builtin_fn_name(n.clone()) && !is_user_fn(user_fns.clone(), n.clone()) && !bound_names_has(decl_names.clone(), n.clone()) && !str_ends(n.clone(), "!".to_string()) && !str_contains(n.clone(), "::".to_string()) && !starts_upper(n.clone()) && !str_in_list(wrappers.clone(), n.clone()) {
            let mut at: i64 = -1i64;
            for k in 0i64..(names.len() as i64) {
                if names[k as usize].clone() == n {
                    at = k;
                }
            }
            if at < 0i64 {
                names.push(n.clone());
                arities.push(ar.clone())
            } else { if ar > arities[at as usize] {
                arities[at as usize] = ar;
            }}
        }
    }
    let mut out = "".to_string().to_string();
    for k in 0i64..(names.len() as i64) {
        let mut params = "".to_string().to_string();
        for pi in 0i64..arities[k as usize] {
            if pi > 0i64 {
                params = params + &", ".to_string().to_string()[..];
            }
            params = LzAdd::__add__(params + &"__a".to_string().to_string()[..], pi.to_string()) + &": i64".to_string().to_string()[..];
        }
        out = out + &"#[allow(non_snake_case)] #[allow(dead_code)]\nfn ".to_string().to_string()[..] + &names[k as usize].clone().to_string()[..] + &"(".to_string().to_string()[..] + &params[..] + &") -> i64 { i64::MAX }\n".to_string().to_string()[..];
    }
    return out;
}

pub fn module_user_fn_names(m: IrModule) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for idx in 0i64..(m.items.len() as i64) {
        let it = m.items[idx as usize].clone();
        match it.clone() {
            Item::FnDef { name: n, generics: gs, params: ps, ret: r, exc: rs, where_clause: wc, body: b } => {
                if n != "main".to_string() {
                    out.push(n.clone());
                }
            }
            _ => {
                ();
            }
        }
    }
    return out;
}

pub fn codegen_module(m: IrModule, user_fns: Vec<String>, mut embed_shim: String) -> String {
    let tbm: Vec<(String, Vec<(String, bool)>)> = type_box_map(m.clone());
    let vem: Vec<(String, Vec<(String, Vec<String>)>)> = enum_variant_map(m.clone());
    let env: Vec<String> = { let mut __cat = user_fns.clone(); __cat.extend(module_prelude_entries(m.clone(), user_fns.clone())); __cat };
    let wrap: Vec<String> = embed_wrappers(m.clone());
    let mut stubs = extern_stub_lines(m.clone(), env.clone(), bound_names_of_module(m.clone()), wrap.clone());
    let mut out = module_header() + &stubs[..] + &(if (stubs.len() as i64) > 0i64 { "\n".to_string().to_string() } else { "".to_string().to_string() });
    for idx in 0i64..(m.items.len() as i64) {
        let sep = if idx == 0i64 { "".to_string().to_string() } else { "\n\n".to_string().to_string() };
        out = LzAdd::__add__(out + &sep[..], gen_item(m.items[idx as usize].clone(), env.clone(), tbm.clone(), vem.clone()));
    }
    return if (embed_shim.len() as i64) > 0i64 { out + &"\n\npub mod __lz_embed {\n".to_string().to_string()[..] + &embed_shim[..] + &"}\nuse __lz_embed::*;".to_string().to_string()[..] } else { out + &"\n".to_string().to_string()[..] };
}

pub fn module_prelude_entries(m: IrModule, user_fns: Vec<String>) -> Vec<String> {
    let calls: Vec<(String, Vec<IrType>)> = calls_of_module(m.clone());
    let mut out: Vec<String> = Vec::new();
    for idx in 0i64..(m.items.len() as i64) {
        let it = m.items[idx as usize].clone();
        match it.clone() {
            Item::FnDef { name: n, generics: gs, params: ps, ret: r, exc: rs, where_clause: wc, body: b } => {
                for pi in 0i64..(ps.len() as i64) {
                    let p = ps[pi as usize].clone();
                    if p.0 == "args".to_string() {
                        match p.1 {
                            IrType::Tuple { elems: es } => {
                                let es = *es;
                                if (es.len() as i64) == 1i64 && is_generic_irtype(es[0i64 as usize].clone()) {
                                    let cts = call_arg_types_of(calls.clone(), n.clone());
                                    if (cts.len() as i64) > 0i64 { out.push(LzAdd::__add__(LzAdd::__add__(LzAdd::__add__("@packT:".to_string().to_string(), n.clone()) + &"#".to_string().to_string()[..], bars(pi)) + &"=".to_string().to_string()[..], str_join_semi(cts.clone()))) }
                                } else { out.push(LzAdd::__add__(LzAdd::__add__(LzAdd::__add__("@packV:".to_string().to_string(), n.clone()) + &"#".to_string().to_string()[..], bars(pi)) + &"=".to_string().to_string()[..], str_join_semi(es.clone())))}
                            }
                            _ => {
                                out.push(LzAdd::__add__(LzAdd::__add__(LzAdd::__add__("@packH:".to_string().to_string(), n.clone()) + &"#".to_string().to_string()[..], bars(pi)) + &"=".to_string().to_string()[..], rust_type(p.1.clone())))
                            }
                        }
                    }
                }
                let mut dfc_n = (ps.len() as i64);
                let mut dfc_d: i64 = 0i64;
                for pi in 0i64..(ps.len() as i64) {
                    if ps[pi as usize].clone().5 {
                        dfc_d += 1i64;
                    }
                }
                if dfc_d > 0i64 && !ps_has_variadic(ps.clone()) { out.push(LzAdd::__add__(LzAdd::__add__("@dfc:".to_string().to_string(), n.clone()) + &"#".to_string().to_string()[..], dfc_n.to_string()) + &"#".to_string().to_string()[..] + &dfc_d.to_string()[..]) }
            }
            _ => {
                ();
            }
        }
    }
    let mut bound: Vec<String> = bound_names_of_module(m.clone());
    for idx in 0i64..(bound.len() as i64) {
        out.push("@bound:".to_string().to_string() + &bound[idx as usize].clone().to_string()[..]);
    }
    return out;
}

pub fn bars(n: i64) -> String {
    let mut out = "".to_string().to_string();
    for i in 0i64..n {
        out = out + &"|".to_string().to_string()[..];
    }
    return out;
}

pub fn ps_has_variadic(mut ps: Vec<(String, IrType, bool, bool, bool, bool, Expr)>) -> bool {
    let mut found: bool = false;
    for idx in 0i64..(ps.len() as i64) {
        if ps[idx as usize].clone().clone().0 == "args".to_string() {
            found = true;
        }
    }
    return found;
}

pub fn dfc_lookup_total(env: Vec<String>, fn_name: String) -> i64 {
    return dfc_lookup(env.clone(), fn_name.clone()).0;
}

pub fn dfc_lookup_defc(env: Vec<String>, fn_name: String) -> i64 {
    return dfc_lookup(env.clone(), fn_name.clone()).1;
}

pub fn dfc_lookup(mut env: Vec<String>, fn_name: String) -> (i64, i64) {
    let key = "@dfc:".to_string().to_string() + &fn_name[..] + &"#".to_string().to_string()[..];
    let mut total: i64 = -1i64;
    let mut defc: i64 = 0i64;
    for idx in 0i64..(env.len() as i64) {
        let e = env[idx as usize].clone().to_string();
        if str_starts(e.clone(), key.clone()) {
            let rest = str_after(e.clone(), key.clone());
            let cs = str_chars(rest.clone());
            let mut acc0: i64 = 0i64;
            let mut acc1: i64 = 0i64;
            let mut seen_hash: bool = false;
            for ci in 0i64..(cs.len() as i64) {
                let ch = cs[ci as usize].clone();
                if ch == "#".to_string() {
                    seen_hash = true;
                } else { if !(seen_hash) {
                    acc0 = LzAdd::__add__(acc0 * 10i64, digit_of(ch.clone()));
                } else {
                    acc1 = LzAdd::__add__(acc1 * 10i64, digit_of(ch.clone()));
                }}
            }
            total = acc0;
            defc = acc1;
        }
    }
    return (total, defc);
}

pub fn digit_of(ch: String) -> i64 {
    return if (ch).to_string() == ("1".to_string()).to_string() { 1i64 } else { if (ch).to_string() == ("2".to_string()).to_string() { 2i64 } else { if (ch).to_string() == ("3".to_string()).to_string() { 3i64 } else { if (ch).to_string() == ("4".to_string()).to_string() { 4i64 } else { if (ch).to_string() == ("5".to_string()).to_string() { 5i64 } else { if (ch).to_string() == ("6".to_string()).to_string() { 6i64 } else { if (ch).to_string() == ("7".to_string()).to_string() { 7i64 } else { if (ch).to_string() == ("8".to_string()).to_string() { 8i64 } else { if (ch).to_string() == ("9".to_string()).to_string() { 9i64 } else { 0i64 } } } } } } } } };
}

pub fn call_arg_types_of(mut calls: Vec<(String, Vec<IrType>)>, fn_name: String) -> Vec<IrType> {
    let mut found: Vec<IrType> = Vec::new();
    let mut hit: bool = false;
    for idx in 0i64..(calls.len() as i64) {
        let c = calls[idx as usize].clone().clone();
        if c.0 == fn_name && !hit {
            found = c.1.clone();
            hit = true;
        }
    }
    return found;
}

pub fn bound_lookup(mut user_fns: Vec<String>, n: String) -> bool {
    let key = "@bound:".to_string().to_string() + &n[..];
    let mut found: bool = false;
    for idx in 0i64..(user_fns.len() as i64) {
        if user_fns[idx as usize].clone() == key {
            found = true;
        }
    }
    return found;
}

pub fn module_header() -> String {
    return "\n// \u{2500}\u{2500} LZ rustc link recipe (BUG-10: lz_builtins re-exports num-bigint/num-complex) \u{2500}\u{2500}\n// To compile & run this generated file in isolation:\n//   rustc --edition 2021 --extern lz_builtins=<rlib> -L dependency=<deps_dir> -O <this_file>.rs\n//   <rlib>     = liblz_builtins.rlib (build it: `cargo build -p lz_builtins`)\n//   <deps_dir> = the directory containing that rlib (e.g. <workspace>/target/debug/deps)\n// Omitting -L gives error[E0463] even if this program never uses BigInt/Complex.\n// \u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\n\n#[allow(unused_imports)]\n#[allow(unused_variables)]\n#[allow(dead_code)]\n#[allow(non_snake_case)]\n\nuse std::collections::{HashMap, HashSet};\nuse std::any::Any;\nuse std::rc::Rc;\nuse std::sync::Arc;\nuse std::fmt::Debug;\nuse std::fmt::Display;\n\nuse lz_builtins::*;\n\n// BUG-536\u{ff1a}f-string \u{63d2}\u{503c}\u{57ab}\u{7247}\u{2014}\u{2014}Debug \u{6e32}\u{67d3}\u{540e}\u{5265}\u{6389}\u{5b57}\u{7b26}\u{4e32}\u{5916}\u{5c42}\u{5f15}\u{53f7}\u{ff08}\u{542b}\u{8f6c}\u{4e49}\u{8fd8}\u{539f}\u{ff09}\u{ff0c}\n// \u{4f7f} f\"{name}\"\u{ff08}str\u{ff09}\u{8f93}\u{51fa} LZ \u{800c}\u{975e} \"LZ\"\u{ff1b}\u{6570}\u{503c}/bool/\u{5bb9}\u{5668}\u{7684} Debug \u{6587}\u{672c}\u{4e0e}\u{539f}\u{8bed}\u{4e49}\u{4e00}\u{81f4}\u{3002}\n#[allow(dead_code)]\nfn __lz_unquote(s: &str) -> String {\n    let b = s.as_bytes();\n    if b.len() >= 2 && b[0] == b\'\"\' && b[b.len() - 1] == b\'\"\' {\n        let mut out = String::new();\n        let mut esc = false;\n        for ch in s[1..s.len() - 1].chars() {\n            if esc {\n                out.push(match ch { \'n\' => \'\\n\', \'t\' => \'\\t\', \'r\' => \'\\r\', \'0\' => \'\\0\', other => other });\n                esc = false;\n            } else if ch == \'\\\\\' { esc = true; } else { out.push(ch); }\n        }\n        out\n    } else { s.to_string() }\n}\n#[allow(dead_code)]\nfn __lz_fmt<T: std::fmt::Debug>(v: &T) -> String { __lz_unquote(&format!(\"{:?}\", v)) }\n\n".to_string().to_string();
}

const __name__: &str = "main";

const __file__: &str = "lz_codegen_lib.lz";

const __package__: &str = "ir";

const __path__: &str = "src/ir";

const __doc__: &str = "";

const __is_macro__: bool = false;

pub fn main() {
}
