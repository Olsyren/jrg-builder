// Penugasan yang menulis ulang tempatnya sendiri, disiapkan supaya jalur di tempat
// (`codegen_tumbuh.rs`) mengenalinya: indeks hitungan diangkat jadi nama, pengelompokan `g[k] = g.get_or(k, []) + [x]`
// jadi sisip lalu tumbuh, dan `q = q[1:]` cukup menggeser penunjuknya.

use crate::interpreter::capture::{ekspr_menulis, names_mentioned};
use crate::lexer::Span;
use crate::parser::*;

use super::codegen::Codegen;
use super::codegen_tumbuh::{akar, jalur_murni};
use super::types::JrgType;

/// Dua ekspresi tanpa efek yang bentuknya sama persis.
fn sama(a: &Expr, b: &Expr) -> bool {
    match (a, b) {
        (Expr::Ident(x, _), Expr::Ident(y, _)) => x == y,
        (Expr::Literal(LitKind::Int(x, _), _), Expr::Literal(LitKind::Int(y, _), _)) => x == y,
        (Expr::Literal(LitKind::Str(x), _), Expr::Literal(LitKind::Str(y), _)) => x == y,
        (Expr::Field { obj: p, field: f, .. }, Expr::Field { obj: q, field: g, .. }) => f == g && sama(p, q),
        (Expr::Index { obj: p, idx: i, .. }, Expr::Index { obj: q, idx: j, .. }) => sama(p, q) && sama(i, j),
        (Expr::Binary { op: o, lhs: p, rhs: i, .. }, Expr::Binary { op: r, lhs: q, rhs: j, .. }) => o == r && sama(p, q) && sama(i, j),
        (Expr::Unary { op: o, expr: p, .. }, Expr::Unary { op: r, expr: q, .. }) => o == r && sama(p, q),
        (Expr::Call { func: f, args: x, .. }, Expr::Call { func: g, args: y, .. }) =>
            sama(f, g) && x.len() == y.len() && x.iter().zip(y).all(|(p, q)| sama(p, q)),
        _ => false,
    }
}

fn sederhana(i: &Expr) -> bool { matches!(i, Expr::Literal(LitKind::Int(..) | LitKind::Str(_), _) | Expr::Ident(..)) }

/// `jalur` dengan indeks hitungannya diganti nama; yang diangkat masuk `out`.
fn angkat(jalur: &Expr, out: &mut Vec<(String, Expr)>) -> Expr {
    match jalur {
        Expr::Field { obj, field, span } => Expr::Field { obj: Box::new(angkat(obj, out)), field: field.clone(), span: *span },
        Expr::Index { obj, idx, span } => {
            let obj = Box::new(angkat(obj, out));
            let idx = if sederhana(idx) { idx.clone() } else {
                let nama = format!("$indeks{}_{}", idx.span().lo.0, out.len());
                out.push((nama.clone(), (**idx).clone()));
                Box::new(Expr::Ident(nama, idx.span()))
            };
            Expr::Index { obj, idx, span: *span }
        }
        lain => lain.clone(),
    }
}

/// Tempat di dalam `v` yang dibaca pertama kali: `T + [x]`, `T.push(x)`, `arr::push(T, x)`, `f(T, i)`, `arr::pop(T)[0]`, `T[1:]`.
fn kepala<'e>(v: &'e mut Expr, t: &Expr) -> Option<&'e mut Expr> {
    if sama(v, t) { return Some(v); }
    match v {
        Expr::Binary { op: BinaryOp::Add, lhs, .. } => kepala(lhs, t),
        Expr::Method { obj, .. } | Expr::Slice { obj, .. } => kepala(obj, t),
        Expr::Index { obj, .. } if matches!(&**obj, Expr::Call { .. } | Expr::Method { .. }) => kepala(obj, t),
        Expr::Call { args, .. } => kepala(args.first_mut()?, t),
        _ => None,
    }
}

fn ikat(nama: String, nilai: Expr) -> Stmt {
    let span = nilai.span();
    Stmt::Let(LetStmt { is_mut: false, ownership: None, ty: None, lifetime: None, span,
        pattern: Pattern::Ident { name: nama, is_mut: false, span }, init: Box::new(nilai) })
}

fn blok(stmts: Vec<Stmt>, span: Span) -> Block { Block { stmts, tail: None, span } }

/// Nama dan argumen `dict::nama(d, ..)` atau `d.nama(..)`.
fn panggilan_dict(e: &Expr) -> Option<(&str, Vec<&Expr>)> {
    match e {
        Expr::Method { obj, method, args, .. } => Some((method, std::iter::once(&**obj).chain(args).collect())),
        Expr::Call { func, args, .. } => match &**func {
            Expr::PathExpr { segments, .. } => match segments.iter().map(String::as_str).filter(|s| !s.is_empty()).collect::<Vec<_>>()[..] {
                ["dict", nama] => Some((nama, args.iter().collect())),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

/// `d.get_or(k, awal)`, `d.get(k).unwrap_or(awal)` dan `d.get(k) ?? awal` sebagai `(d, k, awal)`.
fn baca_atau(e: &Expr) -> Option<(&Expr, &Expr, &Expr)> {
    fn dalam(e: &Expr) -> Option<(&Expr, &Expr)> {
        match panggilan_dict(e)? { ("get", v) if v.len() == 2 => Some((v[0], v[1])), _ => None }
    }
    if let Expr::Match { scrutinee, arms, .. } = e {
        let [kosong, _] = arms.as_slice() else { return None };
        // Cuma turunan `??` dari pengurai: ikatannya bernama yang tidak bisa ditulis di sumber.
        let asli = matches!(&arms[1].body, MatchBody::Expr(x) if matches!(&**x, Expr::Ident(n, _) if n.starts_with("$koalesensi")));
        let (MatchBody::Expr(awal), true) = (&kosong.body, asli) else { return None };
        let (d, k) = dalam(scrutinee)?;
        return Some((d, k, awal));
    }
    match panggilan_dict(e)? {
        ("get_or", v) => match v[..] { [d, k, awal] => Some((d, k, awal)), _ => None },
        ("unwrap_or", v) => match v[..] { [o, awal] => dalam(o).map(|(d, k)| (d, k, awal)), _ => None },
        _ => None,
    }
}

/// `[]` dan literal larik berisi literal: menghitungnya tidak berefek dan tidak bisa gagal.
fn awal_polos(e: &Expr) -> bool { matches!(e, Expr::Array { elems, .. } if elems.iter().all(|x| matches!(x, Expr::Literal(..)))) }

impl Codegen {
    /// Bilangan atau teks dari nama, field, elemen, dan hitungan: dihitung sekali atau dua kali, jawabannya sama.
    fn hitung_murni(&mut self, e: &Expr) -> bool {
        let bagian = match e {
            Expr::Literal(..) => return true,
            Expr::Ident(..) | Expr::Field { .. } => true,
            Expr::Index { obj, idx, .. } => self.hitung_dalam(obj) && self.hitung_murni(idx),
            Expr::Unary { op: UnaryOp::Neg, expr, .. } => self.hitung_murni(expr),
            Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul, lhs, rhs, .. } => self.hitung_murni(lhs) && self.hitung_murni(rhs),
            Expr::Binary { op: BinaryOp::Div | BinaryOp::Rem, lhs, rhs, .. } =>
                self.hitung_murni(lhs) && matches!(&**rhs, Expr::Literal(LitKind::Int(n, _), _) if *n != 0),
            Expr::Call { func, args, .. } if args.len() == 1 => matches!(&**func, Expr::Ident(f, _) if f == "str"
                && self.lookup_local(f).is_none() && !self.tables.functions.contains_key(&self.k(f))) && self.hitung_murni(&args[0]),
            _ => false,
        };
        bagian && self.tipe_tanpa_kode(e).is_some_and(|t| t.is_int() || matches!(t, JrgType::Str | JrgType::Rune))
    }

    fn hitung_dalam(&mut self, e: &Expr) -> bool {
        match e {
            Expr::Ident(..) => true,
            Expr::Field { obj, .. } => self.hitung_dalam(obj),
            Expr::Index { obj, idx, .. } => self.hitung_dalam(obj) && self.hitung_murni(idx),
            _ => false,
        }
    }

    /// `ks[i % 2].nilai = ks[i % 2].nilai + [i]`: `i % 2` diangkat jadi nama, lalu tumbuh di tempat (#1748).
    pub(crate) fn angkat_jalur(&mut self, a: &AssignStmt) -> Option<Block> {
        let ([t], [v], AssignOp::Eq | AssignOp::PlusEq) = (a.targets.as_slice(), a.values.as_slice(), &a.op) else { return None };
        if !matches!(t, Expr::Index { .. } | Expr::Field { .. }) || jalur_murni(t) { return None; }
        let n = akar(t)?;
        if !self.hitung_dalam(t) || self.indeks_bisa_ditulis(t, v) || self.kanan_bisa_menulis(n, v) || ekspr_menulis(v, n) { return None; }
        if !matches!(self.tipe_jalur_dict(t)?, JrgType::Slice(_) | JrgType::Dict(_) | JrgType::Struct(_) | JrgType::Tuple(_)) { return None; }
        let (mut baru, mut diangkat) = (a.clone(), Vec::new());
        if matches!(a.op, AssignOp::Eq) {
            // Letak galatnya dari sisi kanan, yang dibaca lebih dulu.
            let k = kepala(&mut baru.values[0], t)?;
            *k = angkat(k, &mut diangkat);
            baru.targets[0] = k.clone();
        } else {
            baru.targets[0] = angkat(t, &mut diangkat);
        }
        let mut isi: Vec<Stmt> = diangkat.into_iter().map(|(n, e)| ikat(n, e)).collect();
        isi.push(Stmt::Assign(baru));
        Some(blok(isi, a.span))
    }

    /// `g[k] = g.get_or(k, []) + [x]`: kunci yang belum ada diisi `[]` dulu, lalu `g[k]` tumbuh di tempat (#1749). Cuma
    /// lokal polos: kalau `x` gagal, tidak ada yang bisa melihat kunci yang terlanjur diisi.
    pub(crate) fn kelompokkan(&mut self, a: &AssignStmt) -> Option<Block> {
        let ([sasaran], [nilai], AssignOp::Eq) = (a.targets.as_slice(), a.values.as_slice(), &a.op) else { return None };
        if self.unit_alias("dict").is_some() { return None; }
        // `g = dict::set(g, k, v)` sama dengan `g[k] = v`.
        let (t, nilai) = match (sasaran, panggilan_dict(nilai)) {
            (Expr::Index { .. }, _) => (sasaran.clone(), nilai),
            (_, Some(("set", v))) if v.len() == 3 && sama(v[0], sasaran) =>
                (Expr::Index { obj: Box::new(v[0].clone()), idx: Box::new(v[1].clone()), span: sasaran.span() }, v[2]),
            _ => return None,
        };
        let (Expr::Index { obj: g, idx: k, .. }, Expr::Binary { op: BinaryOp::Add, lhs, rhs, span, .. }) = (&t, nilai) else { return None };
        let (g2, k2, awal) = baca_atau(lhs)?;
        let n = akar(g)?;
        if !jalur_murni(g) || !sama(g, g2) || !sama(k, k2) || !awal_polos(awal) || !self.hitung_murni(k) { return None; }
        if !self.akar_lokal_polos(g) || self.tangkapan.contains(n) || self.tangkap_masuk.contains(n)
            || names_mentioned(rhs).contains(n) || names_mentioned(k).contains(n) || self.indeks_bisa_ditulis(&t, rhs)
            || self.kanan_bisa_menulis(n, rhs) { return None; }
        let Some(JrgType::Dict(isi)) = self.tipe_jalur_dict(g) else { return None };
        if !matches!(*isi, JrgType::Slice(_) | JrgType::Any) { return None; }
        let mut stmts = Vec::new();
        let k = if sederhana(k) { (**k).clone() } else {
            let nama = format!("$kunci{}", k.span().lo.0);
            stmts.push(ikat(nama.clone(), k2.clone()));
            Expr::Ident(nama, k.span())
        };
        let s = a.span;
        let tempat = Expr::Index { obj: g.clone(), idx: Box::new(k.clone()), span: t.span() };
        let ada = Expr::Call { func: Box::new(Expr::PathExpr { segments: vec![String::new(), "dict".into(), "has".into()], span: s }),
            args: vec![(**g).clone(), k], span: s };
        let tugas = |v: Expr| Stmt::Assign(AssignStmt { targets: vec![tempat.clone()], values: vec![v], ..a.clone() });
        stmts.push(Stmt::If(IfStmt { init: None, cond: Box::new(Expr::Unary { op: UnaryOp::Not, expr: Box::new(ada), span: s }),
            then: blok(vec![tugas(awal.clone())], s), else_ifs: Vec::new(), else_: None, span: s }));
        stmts.push(tugas(Expr::Binary { op: BinaryOp::Add, lhs: Box::new(tempat.clone()), rhs: rhs.clone(), span: *span, lit_pecahan: false }));
        Some(blok(stmts, s))
    }

    /// `q = q[a:b]` atas larik milik sendiri: penunjuk dan panjangnya digeser, isinya tidak disalin (#1747).
    pub(crate) fn coba_geser(&mut self, a: &AssignStmt) -> Result<bool, String> {
        let ([t], [Expr::Slice { obj, lo, hi, span }], AssignOp::Eq) = (a.targets.as_slice(), a.values.as_slice(), &a.op) else { return Ok(false) };
        if !jalur_murni(t) || !sama(t, obj) { return Ok(false); }
        let Some(n) = akar(t) else { return Ok(false) };
        if [lo, hi].into_iter().flatten().any(|b| ekspr_menulis(b, n) || self.kanan_bisa_menulis(n, b) || self.indeks_bisa_ditulis(t, b)) {
            return Ok(false);
        }
        let Some(ty @ JrgType::Slice(_)) = self.tipe_jalur(t) else { return Ok(false) };
        let JrgType::Slice(elem) = &ty else { return Ok(false) };
        let ukuran = self.types.sizeof(elem);
        if ukuran == 0 { return Ok(false); }
        let (_, oty) = self.get_place(obj)?;
        if oty != ty { return Ok(false); }
        let batas = |cg: &mut Self, e: &Option<Box<Expr>>| -> Result<Option<super::codegen::Val>, String> {
            e.as_ref().map(|e| cg.codegen_expr(e, Some(&JrgType::int_bawaan()))).transpose()
        };
        let (lo, hi) = (batas(self, lo)?, batas(self, hi)?);
        let (slot, _) = self.tempat_tugas(t, &a.op)?;
        let (lp, ln) = (self.fresh("gsr."), self.fresh("gsr."));
        self.emit(format!("{} = getelementptr %JrgSlice, ptr {}, i32 0, i32 1", lp, slot));
        self.emit(format!("{} = load i64, ptr {}", ln, lp));
        let panjang = super::codegen::Val { text: ln, ty: JrgType::lebar_mesin() };
        let Some((lo, hi)) = self.batas_potongan_dicek(lo, hi, &panjang, *span)? else { return Ok(true) };
        let sisa = self.fresh("gsr.");
        self.emit(format!("{} = sub i64 {}, {}", sisa, hi.text, lo.text));
        let di_kotak = self.tangkapan.contains(n) || self.tangkap_masuk.contains(n);
        let kap = if matches!(t, Expr::Ident(..)) && !di_kotak { self.slot_kapasitas(&slot) } else { "null".to_string() };
        self.ensure_extern("declare void @jrg_slice_geser(ptr, ptr, i64, i64, i64)", "jrg_slice_geser");
        self.emit(format!("call void @jrg_slice_geser(ptr {}, ptr {}, i64 {}, i64 {}, i64 {})", slot, kap, lo.text, sisa, ukuran));
        Ok(true)
    }
}
