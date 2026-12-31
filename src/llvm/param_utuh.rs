// src/llvm/param_utuh.rs — tipe parameter TANPA anotasi yang menerima larik berpanjang tetap. `[N]T` disimpan di tempat dan
// murah selama badannya cuma membaca elemennya; kalau larik itu dipakai utuh (`w + [h]`, `return xs`, diteruskan ke fungsi
// lain), panjangnya bukan bagian tipenya, jadi parameternya larik biasa.

use crate::interpreter::capture::kumpul_nama_blok;
use crate::parser::*;

use super::codegen_any::luruh;
use super::infer::pola_nama;
use super::types::JrgType;

fn punya_larik_tetap(t: &JrgType) -> bool {
    match t {
        JrgType::Array(..) => true,
        JrgType::Slice(e) | JrgType::Dict(e) => punya_larik_tetap(e),
        JrgType::Tuple(ts) => ts.iter().any(punya_larik_tetap),
        _ => false,
    }
}

fn biasa(t: &JrgType) -> JrgType {
    match t {
        // `[]` belum punya jenis elemen: yang disambungkan kepadanya boleh berjenis apa saja.
        JrgType::Array(e, 0) if **e == JrgType::int_bawaan() => JrgType::Slice(Box::new(JrgType::Any)),
        JrgType::Tuple(ts) => JrgType::Tuple(ts.iter().map(biasa).collect()),
        lain => luruh(lain),
    }
}

/// Tipe parameter ke-`i` milik `d` untuk argumen bertipe `t`.
pub(crate) fn untuk_fungsi(t: &JrgType, d: &FnDecl, i: usize) -> JrgType {
    let per_elemen = |n: &str| match &*d.body { FnBody::Block(b) => blok(b, n), FnBody::Expr(e) => ekspr(e, n), FnBody::Abstrak => false };
    untuk(t, d.params.get(i), per_elemen)
}

/// Sama, untuk parameter `p` sebuah closure berbadan `badan`.
pub(crate) fn untuk_closure(t: &JrgType, p: &FnParam, badan: &Expr) -> JrgType { untuk(t, Some(p), |n| ekspr(badan, n)) }

fn untuk(t: &JrgType, p: Option<&FnParam>, per_elemen: impl Fn(&str) -> bool) -> JrgType {
    let bebas = p.is_some_and(|p| matches!(p.ty, TypeExpr::Inferred));
    if !bebas || !punya_larik_tetap(t) { return t.clone(); }
    match p.and_then(|p| pola_nama(&p.pattern)) { Some(n) if !per_elemen(&n) => biasa(t), _ => t.clone() }
}

/// `n` sendiri, atau komponen tuple `n.0`.
fn tepat(e: &Expr, n: &str) -> bool {
    match e {
        Expr::Ident(m, _) => m == n,
        Expr::Field { obj, field, .. } => matches!(&**obj, Expr::Ident(m, _) if m == n) && field.bytes().all(|b| b.is_ascii_digit()),
        _ => false,
    }
}

/// Tiap sebutan `n` di sini cuma membaca elemennya atau panjangnya. Bentuk yang tidak dikenali dijawab `false`.
fn ekspr(e: &Expr, n: &str) -> bool {
    let semua = |xs: &[Expr]| xs.iter().all(|x| ekspr(x, n));
    match e {
        Expr::Ident(m, _) => m != n,
        Expr::Literal(..) | Expr::PathExpr { .. } => true,
        Expr::Index { obj, idx, .. } => (tepat(obj, n) || ekspr(obj, n)) && ekspr(idx, n),
        Expr::Call { func, args, .. } if matches!(&**func, Expr::Ident(f, _) if matches!(f.as_str(), "len" | "wok" | "str")) =>
            args.iter().all(|x| tepat(x, n) || ekspr(x, n)),
        Expr::Call { func, args, .. } => ekspr(func, n) && semua(args),
        Expr::Method { obj, method, args, .. } => semua(args)
            && (ekspr(obj, n) || tepat(obj, n) && matches!(method.as_str(), "len" | "is_empty" | "sum" | "contains")),
        Expr::Binary { lhs, rhs, .. } => ekspr(lhs, n) && ekspr(rhs, n),
        Expr::Unary { expr, .. } | Expr::Cast { expr, .. } | Expr::Field { obj: expr, .. } => ekspr(expr, n),
        Expr::Ternary { cond, then, else_, .. } => ekspr(cond, n) && ekspr(then, n) && ekspr(else_, n),
        Expr::Array { elems, .. } | Expr::Tuple { elems, .. } => semua(elems),
        Expr::Struct { fields, spread, .. } => fields.iter().all(|f| ekspr(&f.value, n)) && spread.as_ref().is_none_or(|s| ekspr(s, n)),
        Expr::Template { parts, .. } => parts.iter().all(|p| match p { TemplatePart::Expr(x) => ekspr(x, n), _ => true }),
        Expr::Match { scrutinee, arms, .. } => ekspr(scrutinee, n) && arms.iter().all(|a| lengan(a, n)),
        Expr::Block(b) => blok(b, n),
        Expr::If(i) => jika(i, n),
        lain => !crate::interpreter::capture::names_mentioned(lain).contains(n),
    }
}

fn lengan(a: &MatchArm, n: &str) -> bool {
    a.guard.as_ref().is_none_or(|g| ekspr(g, n)) && match &a.body { MatchBody::Expr(x) => ekspr(x, n), MatchBody::Block(b) => blok(b, n) }
}

fn jika(i: &IfStmt, n: &str) -> bool {
    i.init.is_none() && ekspr(&i.cond, n) && blok(&i.then, n) && i.else_.as_ref().is_none_or(|b| blok(b, n))
        && i.else_ifs.iter().all(|(awal, c, b)| awal.is_none() && ekspr(c, n) && blok(b, n))
}

fn blok(b: &Block, n: &str) -> bool { b.stmts.iter().all(|s| pernyataan(s, n)) && b.tail.as_ref().is_none_or(|t| ekspr(t, n)) }

fn pernyataan(s: &Stmt, n: &str) -> bool {
    match s {
        Stmt::Let(l) => ekspr(&l.init, n),
        Stmt::Var(v) => v.init.as_ref().is_none_or(|x| ekspr(x, n)),
        Stmt::ShortDecl(d) => d.values.iter().all(|x| ekspr(x, n)),
        Stmt::Assign(a) => a.targets.iter().chain(&a.values).all(|x| ekspr(x, n)),
        Stmt::Expr(e) => ekspr(e, n),
        Stmt::Return(r) => r.values.iter().all(|x| ekspr(x, n)),
        Stmt::If(i) => jika(i, n),
        Stmt::Block(b) => blok(b, n),
        Stmt::While(w) => ekspr(&w.cond, n) && blok(&w.body, n),
        Stmt::Loop(l) => blok(&l.body, n),
        Stmt::Match(m) => ekspr(&m.scrutinee, n) && m.arms.iter().all(|a| lengan(a, n)),
        Stmt::For(ForStmt::Range { iter, body, .. }) => (tepat(iter, n) || ekspr(iter, n)) && blok(body, n),
        lain => {
            let mut disebut = std::collections::HashSet::new();
            kumpul_nama_blok(&Block { stmts: vec![lain.clone()], tail: None, span: crate::lexer::Span::dummy() }, &mut disebut);
            !disebut.contains(n)
        }
    }
}
