// src/llvm/induk.rs — tempat beranotasi struct yang diisi nilai lain (`[]Induk` berisi `Anak`, #1651): anotasi tidak
// ditegakkan mesin lain, jadi nilainya tetap utuh. Penurun yang menemukannya mencatat struct itu, lalu program disusun ulang
// dengan tempat-tempat itu dibuka. Program lain tidak disusun ulang dan IR-nya tidak berubah.
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::sync::Arc;

use crate::parser::*;

/// Tipe bertag yang tidak bisa ditulis pemakai (`sema::resolve_named`).
pub(crate) const BERTAG: &str = "$campur";

thread_local! {
    static BUKA: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    static MINTA: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    /// Struct yang polanya diuji lewat nama: ia ternyata punya bentuk lebih (`json::merge`), yang tipe tetapnya bukan struct itu.
    static UMUM: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    static MINTA_UMUM: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    /// Kembalian `-> Induk` jadi bertag, bukan disimpulkan dari badannya: jalan kedua kalau penyimpulan gagal.
    static KEMBALI_BERTAG: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn minta(induk: &str) { MINTA.with(|m| { m.borrow_mut().insert(induk.to_string()); }); }

pub(crate) fn minta_umum(n: &str) { MINTA_UMUM.with(|m| { m.borrow_mut().insert(n.to_string()); }); }
pub(crate) fn pola_umum(n: &str) -> bool { UMUM.with(|u| u.borrow().contains(n)) }
pub(crate) fn terbuka(n: &str) -> bool { BUKA.with(|b| b.borrow().contains(n)) }

/// Jalankan `susun`, ulangi selama ia menemukan struct baru yang tempatnya harus dibuka. Kalau tetap gagal, galatnya
/// yang pertama: itu tentang program yang ditulis pemakai, bukan yang anotasinya sudah dibuka.
pub(crate) fn dengan_induk<T>(mut susun: impl FnMut() -> Result<T, Vec<String>>) -> Result<T, Vec<String>> {
    BUKA.with(|b| b.borrow_mut().clear());
    UMUM.with(|b| b.borrow_mut().clear());
    KEMBALI_BERTAG.with(|k| k.set(false));
    let mut pertama = None;
    loop {
        for m in [&MINTA, &MINTA_UMUM] { m.with(|m| m.borrow_mut().clear()); }
        let r = susun();
        let mut tambah = false;
        for (minta, simpan) in [(&MINTA, &BUKA), (&MINTA_UMUM, &UMUM)] {
            let baru = minta.with(|m| std::mem::take(&mut *m.borrow_mut()));
            tambah |= simpan.with(|b| { let mut b = b.borrow_mut(); let n = b.len(); b.extend(baru); b.len() > n });
        }
        if tambah {
            if let Err(e) = r { pertama.get_or_insert(e); }
            continue;
        }
        let terbuka = BUKA.with(|b| !b.borrow().is_empty());
        if r.is_err() && terbuka && !KEMBALI_BERTAG.with(|k| k.replace(true)) { continue; }
        return r.map_err(|e| pertama.unwrap_or(e));
    }
}

/// Buka anotasi yang menyebut induk tercatat. Literal, kepala `impl`, induk warisan, dan pola tetap menyebut struct-nya.
pub(crate) fn buka_anotasi(file: &mut ParsedFile) {
    let buka = BUKA.with(|b| b.borrow().clone());
    if buka.is_empty() { return; }
    let p = Pembuka { buka, kembali_bertag: KEMBALI_BERTAG.with(|k| k.get()) };
    for it in &mut file.items { p.item(it); }
}

struct Pembuka { buka: BTreeSet<String>, kembali_bertag: bool }

impl Pembuka {
    fn induk(&self, t: &TypeExpr) -> bool {
        matches!(t, TypeExpr::Named(nt) if nt.package.is_none() && self.buka.contains(&nt.name))
    }

    fn tipe(&self, t: &mut TypeExpr) {
        if self.induk(t) {
            if let TypeExpr::Named(nt) = t { nt.name = BERTAG.to_string(); nt.args.clear(); }
            return;
        }
        match t {
            TypeExpr::Named(nt) => for a in &mut nt.args { self.tipe(a); },
            TypeExpr::Tuple(ts) => for x in ts { self.tipe(x); },
            TypeExpr::Array(a) => self.tipe(&mut a.elem),
            TypeExpr::Slice(s) => self.tipe(&mut s.elem),
            TypeExpr::Pointer(p) => self.tipe(&mut p.inner),
            TypeExpr::Ownership(o) => self.tipe(&mut o.inner),
            TypeExpr::Map(m) => { self.tipe(&mut m.key); self.tipe(&mut m.val); }
            TypeExpr::Chan(c) => self.tipe(&mut c.elem),
            TypeExpr::Fn(f) => {
                for x in &mut f.params { self.tipe(x); }
                if let Some(r) = &mut f.ret { self.tipe(r); }
            }
            _ => {}
        }
    }

    /// Anotasi yang boleh tidak ditulis: `Induk` sendirian dibuang supaya tipenya dibaca dari nilainya.
    fn lepas(&self, t: &mut Option<TypeExpr>) {
        if t.as_ref().is_some_and(|x| self.induk(x)) { *t = None; } else if let Some(x) = t { self.tipe(x); }
    }

    fn param(&self, ps: &mut [FnParam]) {
        for p in ps {
            if self.induk(&p.ty) { p.ty = TypeExpr::Inferred; } else { self.tipe(&mut p.ty); }
            if let Some(e) = &mut p.default { self.expr(e); }
        }
    }

    fn fungsi(&self, f: &mut FnDecl) {
        self.param(&mut f.params);
        if self.kembali_bertag { if let Some(r) = &mut f.ret_type { self.tipe(r); } } else { self.lepas(&mut f.ret_type); }
        match Arc::make_mut(&mut f.body) {
            FnBody::Block(b) => self.blok(b),
            FnBody::Expr(e) => self.expr(e),
            FnBody::Abstrak => {}
        }
    }

    fn item(&self, it: &mut Item) {
        match it {
            Item::Fn(f) => self.fungsi(f),
            Item::Struct(d) => for f in &mut d.fields {
                self.tipe(&mut f.ty);
                if let Some(e) = &mut f.default { self.expr(e); }
            },
            Item::Enum(d) => for v in &mut d.variants {
                match &mut v.kind {
                    EnumVariantKind::Struct(fs) => for f in fs { self.tipe(&mut f.ty); },
                    EnumVariantKind::Tuple(ts) => for t in ts { self.tipe(t); },
                    EnumVariantKind::Unit => {}
                }
            },
            Item::Trait(t) => for x in &mut t.items {
                match x { TraitItem::Method(f) | TraitItem::DefaultMethod(f) => self.fungsi(f) }
            },
            Item::Impl(d) => for x in &mut d.items {
                match x {
                    ImplItem::Method(f) => self.fungsi(f),
                    ImplItem::Const(c) => self.expr(&mut c.value),
                    ImplItem::TypeAlias(_) => {}
                }
            },
            Item::Const(c) => { self.lepas(&mut c.ty); self.expr(&mut c.value); }
            Item::Var(v) => {
                if v.value.is_some() { self.lepas(&mut v.ty); } else if let Some(t) = &mut v.ty { self.tipe(t); }
                if let Some(e) = &mut v.value { self.expr(e); }
            }
            Item::Mod(m) => if let Some(isi) = &mut m.items { for x in isi { self.item(x); } },
            Item::TypeAlias(_) | Item::Extern(_) | Item::Use(_) | Item::Error(_) => {}
        }
    }

    fn blok(&self, b: &mut Block) {
        for s in &mut b.stmts { self.stmt(s); }
        if let Some(e) = &mut b.tail { self.expr(e); }
    }

    fn let_(&self, l: &mut LetStmt) { self.lepas(&mut l.ty); self.expr(&mut l.init); }

    fn stmt(&self, s: &mut Stmt) {
        match s {
            Stmt::Let(l) => self.let_(l),
            Stmt::Var(v) => {
                if v.init.is_some() { self.lepas(&mut v.ty); } else if let Some(t) = &mut v.ty { self.tipe(t); }
                if let Some(e) = &mut v.init { self.expr(e); }
            }
            Stmt::Const(c) => { self.lepas(&mut c.ty); self.expr(&mut c.value); }
            Stmt::Expr(e) => self.expr(e),
            Stmt::Assign(a) => for e in a.targets.iter_mut().chain(&mut a.values) { self.expr(e); },
            Stmt::ShortDecl(d) => for e in &mut d.values { self.expr(e); },
            Stmt::If(i) => self.jika(i),
            Stmt::For(ForStmt::Classic { init, cond, post, body, .. }) => {
                if let Some(s) = init { self.stmt(s); }
                if let Some(e) = cond { self.expr(e); }
                if let Some(s) = post { self.stmt(s); }
                self.blok(body);
            }
            Stmt::For(ForStmt::Range { iter, body, .. }) => { self.expr(iter); self.blok(body); }
            Stmt::While(w) => { self.expr(&mut w.cond); self.blok(&mut w.body); }
            Stmt::Loop(l) => self.blok(&mut l.body),
            Stmt::Match(m) => { self.expr(&mut m.scrutinee); self.lengan(&mut m.arms); }
            Stmt::Return(r) => for e in &mut r.values { self.expr(e); },
            Stmt::Spawn(sp) => {
                if let Some(ps) = &mut sp.params { self.param(ps); }
                self.blok(&mut sp.body);
            }
            Stmt::Select(sel) => {
                for c in &mut sel.cases {
                    match c {
                        SelectCase::Send { chan, val, body, .. } => { self.expr(chan); self.expr(val); self.blok(body); }
                        SelectCase::Recv { chan, body, .. } => { self.expr(chan); self.blok(body); }
                        SelectCase::Let { stmt, body, .. } => { self.let_(stmt); self.blok(body); }
                    }
                }
                if let Some(b) = &mut sel.default { self.blok(b); }
            }
            Stmt::Defer(d) => self.expr(&mut d.expr),
            Stmt::Block(b) => self.blok(b),
            Stmt::Fn(f) => self.fungsi(f),
            Stmt::Break(_) | Stmt::Continue(_) | Stmt::Error(_) => {}
        }
    }

    fn jika(&self, i: &mut IfStmt) {
        if let Some(s) = &mut i.init { self.stmt(s); }
        self.expr(&mut i.cond);
        self.blok(&mut i.then);
        for (init, cond, blok) in &mut i.else_ifs {
            if let Some(s) = init { self.stmt(s); }
            self.expr(cond);
            self.blok(blok);
        }
        if let Some(b) = &mut i.else_ { self.blok(b); }
    }

    fn lengan(&self, arms: &mut [MatchArm]) {
        for a in arms {
            if let Some(g) = &mut a.guard { self.expr(g); }
            match &mut a.body {
                MatchBody::Expr(e) => self.expr(e),
                MatchBody::Block(b) => self.blok(b),
            }
        }
    }

    fn opsi(&self, e: &mut Option<Box<Expr>>) { if let Some(x) = e { self.expr(x); } }

    fn expr(&self, e: &mut Expr) {
        match e {
            Expr::Literal(..) | Expr::Ident(..) | Expr::Error(_) | Expr::PathExpr { .. } => {}
            Expr::Unary { expr, .. } | Expr::Cast { expr, .. } | Expr::Field { obj: expr, .. }
            | Expr::Await { expr, .. } | Expr::Propagate { expr, .. } | Expr::Recv { chan: expr, .. } => self.expr(expr),
            Expr::Binary { lhs, rhs, .. } | Expr::Pipe { lhs, rhs, .. }
            | Expr::Index { obj: lhs, idx: rhs, .. } | Expr::Send { chan: lhs, val: rhs, .. }
            | Expr::ArrayRepeat { elem: lhs, count: rhs, .. } => { self.expr(lhs); self.expr(rhs); }
            Expr::Ternary { cond, then, else_, .. } => { self.expr(cond); self.expr(then); self.expr(else_); }
            Expr::Method { obj, args, .. } | Expr::Call { func: obj, args, .. } => {
                self.expr(obj);
                for a in args { self.expr(a); }
            }
            Expr::Slice { obj, lo, hi, .. } => { self.expr(obj); self.opsi(lo); self.opsi(hi); }
            Expr::Closure { params, ret, body, .. } => {
                self.param(params);
                if let Some(r) = ret { self.tipe(r); }
                self.expr(Arc::make_mut(body));
            }
            Expr::Block(b) => self.blok(b),
            Expr::Struct { fields, spread, .. } => { for f in fields { self.expr(&mut f.value); } self.opsi(spread); }
            Expr::Array { elems, .. } | Expr::Tuple { elems, .. } => for x in elems { self.expr(x); },
            Expr::Range { lo, hi, .. } => { self.opsi(lo); self.opsi(hi); }
            Expr::MakeChan { ty, cap, .. } => { self.tipe(ty); self.opsi(cap); }
            Expr::Match { scrutinee, arms, .. } => { self.expr(scrutinee); self.lengan(arms); }
            Expr::If(i) => self.jika(i),
            Expr::Template { parts, .. } => for p in parts { if let TemplatePart::Expr(x) = p { self.expr(x); } },
        }
    }
}
