// Varian fungsi untuk argumen pertama yang DIPINDAHKAN (`x = f(x, i)`): `return x + [i]` menjadi `x = x + [i]  return x`,
// yang tumbuh di tempat. Pemanggil lain tetap memakai fungsi aslinya, jadi `x` mereka tidak tersentuh.

use crate::interpreter::capture::{ditangkap_closure_blok, names_mentioned};
use crate::lexer::Span;
use crate::parser::*;

use super::codegen::Codegen;
use super::types::JrgType;

/// Akhiran simbol variannya.
pub(crate) const AKHIRAN_PINDAH: &str = "$pindah";

/// `None` kalau tidak ada `return` yang bisa diubah, atau parameternya dipegang closure.
pub(crate) fn varian_pindah(d: &FnDecl, jenis: &JrgType) -> Option<FnDecl> {
    let p = d.params.first().filter(|p| !p.is_variadic)?;
    let nama = super::codegen_access::pattern_simple_name_pub(&p.pattern)?;
    let mut badan = match &*d.body {
        FnBody::Block(b) => b.clone(),
        FnBody::Expr(e) => Block { stmts: Vec::new(), tail: Some(e.clone()), span: e.span() },
        FnBody::Abstrak => return None,
    };
    if ditangkap_closure_blok(&badan).contains(&nama) { return None; }
    ekor_jadi_return(&mut badan);
    if !blok(&mut badan, &nama, jenis) { return None; }
    let mut baru = d.clone();
    baru.body = std::sync::Arc::new(FnBody::Block(badan));
    Some(baru)
}

/// Ekspresi ekor fungsi ditulis sebagai `return`, juga di tiap cabang `if`/`match`-nya. Cabangnya sendiri tetap ekor:
/// sebagai pernyataan, blok sesudahnya terbaca sebagai jalur tanpa nilai.
fn ekor_jadi_return(b: &mut Block) {
    let Some(e) = b.tail.take() else { return };
    let s = match *e {
        Expr::If(mut i) if i.else_.is_some() => {
            ekor_jadi_return(&mut i.then);
            for (_, _, c) in &mut i.else_ifs { ekor_jadi_return(c); }
            if let Some(c) = &mut i.else_ { ekor_jadi_return(c); }
            b.tail = Some(Box::new(Expr::If(i)));
            return;
        }
        Expr::Match { scrutinee, mut arms, span } => {
            for a in &mut arms {
                let mut c = match std::mem::replace(&mut a.body, MatchBody::Block(Block { stmts: Vec::new(), tail: None, span })) {
                    MatchBody::Block(c) => c,
                    MatchBody::Expr(e) => Block { stmts: Vec::new(), span: e.span(), tail: Some(e) },
                };
                ekor_jadi_return(&mut c);
                a.body = MatchBody::Block(c);
            }
            b.tail = Some(Box::new(Expr::Match { scrutinee, arms, span }));
            return;
        }
        Expr::Block(mut c) => {
            ekor_jadi_return(&mut c);
            b.tail = Some(Box::new(Expr::Block(c)));
            return;
        }
        // `if` tanpa `else` tidak bernilai: tetap pernyataan.
        e @ Expr::If(_) => Stmt::Expr(Box::new(e)),
        e => { let span = e.span(); Stmt::Return(ReturnStmt { values: vec![e], span }) }
    };
    b.stmts.push(s);
}

fn blok(b: &mut Block, nama: &str, jenis: &JrgType) -> bool {
    let mut ada = false;
    let mut baru = Vec::with_capacity(b.stmts.len());
    for mut s in std::mem::take(&mut b.stmts) {
        match &mut s {
            Stmt::Return(r) if r.values.len() == 1 => if let Some(ganti) = tumbuh(&r.values[0], nama, jenis, r.span) {
                baru.extend(ganti);
                ada = true;
                continue;
            },
            Stmt::Block(c) => ada |= blok(c, nama, jenis),
            Stmt::If(i) => {
                ada |= blok(&mut i.then, nama, jenis);
                for (_, _, c) in &mut i.else_ifs { ada |= blok(c, nama, jenis); }
                if let Some(c) = &mut i.else_ { ada |= blok(c, nama, jenis); }
            }
            Stmt::Match(m) => for a in &mut m.arms {
                if let MatchBody::Block(c) = &mut a.body { ada |= blok(c, nama, jenis); }
            },
            _ => {}
        }
        baru.push(s);
    }
    b.stmts = baru;
    match b.tail.as_deref_mut() {
        Some(Expr::If(i)) => {
            ada |= blok(&mut i.then, nama, jenis);
            for (_, _, c) in &mut i.else_ifs { ada |= blok(c, nama, jenis); }
            if let Some(c) = &mut i.else_ { ada |= blok(c, nama, jenis); }
        }
        Some(Expr::Match { arms, .. }) => for a in arms {
            if let MatchBody::Block(c) = &mut a.body { ada |= blok(c, nama, jenis); }
        },
        Some(Expr::Block(c)) => ada |= blok(c, nama, jenis),
        _ => {}
    }
    ada
}

/// `return x + [i]` dan `return (x + [i], v)` jadi penugasan ke `x` lalu `return x`.
fn tumbuh(e: &Expr, nama: &str, jenis: &JrgType, span: Span) -> Option<Vec<Stmt>> {
    let diri = Expr::Ident(nama.to_string(), e.span());
    // `return Q { isi: q.isi + [v], .. }` dan `return (t.0 + [v], ..)`: `q = Q { .. }  return q`, ditulis per bidang.
    if sejenis(e, jenis) && menumbuhkan_bidang(e, nama) {
        return Some(vec![tugas(diri.clone(), e.clone()), Stmt::Return(ReturnStmt { values: vec![diri], span })]);
    }
    // `return f(x + [i], j)`: `x` tumbuh dulu, lalu dipindahkan ke panggilannya (`kembali_dipindahkan`).
    if let Expr::Call { func, args, span: sc } = e {
        let (x0, sisa) = args.split_first()?;
        let mut langkah = Vec::new();
        let bersih = matches!(jenis, JrgType::Slice(_)) && matches!(&**func, Expr::Ident(n, _) if n != nama)
            && sisa.iter().all(|x| !names_mentioned(x).contains(nama));
        if !bersih || !pecah(x0, &diri, nama, &mut langkah) { return None; }
        let mut keluar: Vec<Stmt> = langkah.into_iter().map(|v| tugas(diri.clone(), v)).collect();
        let args = std::iter::once(diri).chain(sisa.iter().cloned()).collect();
        keluar.push(Stmt::Return(ReturnStmt { values: vec![Expr::Call { func: func.clone(), args, span: *sc }], span }));
        return Some(keluar);
    }
    if !matches!(jenis, JrgType::Slice(_)) { return None; }
    let (inti, sisa) = match e {
        Expr::Tuple { elems, .. } => elems.split_first()?,
        e => (e, &[][..]),
    };
    if sisa.iter().any(|x| names_mentioned(x).contains(nama)) { return None; }
    let mut langkah = Vec::new();
    if !pecah(inti, &diri, nama, &mut langkah) { return None; }
    let mut keluar: Vec<Stmt> = langkah.into_iter().map(|v| tugas(diri.clone(), v)).collect();
    let hasil = match e {
        Expr::Tuple { span, .. } => Expr::Tuple { elems: std::iter::once(diri).chain(sisa.iter().cloned()).collect(), span: *span },
        _ => diri,
    };
    keluar.push(Stmt::Return(ReturnStmt { values: vec![hasil], span }));
    Some(keluar)
}

/// `x + [a] + [b]`, `x.push(a).push(b)`, `arr::push(x, a)` sebagai deretan nilai untuk `x = ..`; langkah kedua dan
/// seterusnya tidak boleh menyebut `x`, karena yang dibacanya sudah tumbuh.
fn pecah(e: &Expr, tempat: &Expr, nama: &str, langkah: &mut Vec<Expr>) -> bool {
    let diri = |x: &Expr| super::codegen_tumbuh::jalur_sama(x, tempat);
    let mut baru = e.clone();
    let (dalam, lain) = match &mut baru {
        Expr::Binary { op: BinaryOp::Add, lhs, rhs, .. } => (lhs, &**rhs),
        Expr::Method { obj, method, args, .. } if method == "push" && args.len() == 1 => (obj, &args[0]),
        Expr::Call { func, args, .. } => {
            let cocok = matches!(&**func, Expr::PathExpr { segments, .. } if segments.len() == 2 && segments[0] == "arr"
                && matches!(segments[1].as_str(), "push" | "concat"));
            if !cocok || args.len() != 2 || !diri(&args[0]) { return false; }
            langkah.push(baru);
            return true;
        }
        _ => return false,
    };
    if !diri(dalam) {
        if names_mentioned(lain).contains(nama) || !pecah(dalam, tempat, nama, langkah) { return false; }
        **dalam = tempat.clone();
    }
    langkah.push(baru);
    true
}

/// Literal struct atau tuple bertipe `jenis` sendiri.
fn sejenis(e: &Expr, jenis: &JrgType) -> bool {
    match (e, jenis) {
        (Expr::Struct { ty: TypeExpr::Named(nt), .. }, JrgType::Struct(s)) =>
            nt.package.is_none() && nt.args.is_empty() && (nt.name == "Self" || nt.name == *s),
        (Expr::Tuple { elems, .. }, JrgType::Tuple(ts)) => elems.len() == ts.len(),
        _ => false,
    }
}

/// Bidang `nama.f` yang dibaca `e`, atau `false` kalau `nama` dipakai utuh (atau lewat bentuk yang tidak dikenali).
fn bidang_dibaca(e: &Expr, nama: &str, out: &mut std::collections::HashSet<String>) -> bool {
    if !names_mentioned(e).contains(nama) { return true; }
    match e {
        Expr::Field { obj, field, .. } if matches!(&**obj, Expr::Ident(n, _) if n == nama) => { out.insert(field.clone()); true }
        Expr::Field { obj: x, .. } | Expr::Unary { expr: x, .. } | Expr::Cast { expr: x, .. } => bidang_dibaca(x, nama, out),
        Expr::Binary { lhs: a, rhs: b, .. } | Expr::Index { obj: a, idx: b, .. } =>
            bidang_dibaca(a, nama, out) & bidang_dibaca(b, nama, out),
        Expr::Ternary { cond, then, else_, .. } => [cond, then, else_].into_iter().all(|x| bidang_dibaca(x, nama, out)),
        Expr::Array { elems, .. } | Expr::Tuple { elems, .. } => elems.iter().all(|x| bidang_dibaca(x, nama, out)),
        Expr::Call { func, args, .. } => !names_mentioned(func).contains(nama) && args.iter().all(|x| bidang_dibaca(x, nama, out)),
        Expr::Method { obj, args, .. } => bidang_dibaca(obj, nama, out) && args.iter().all(|x| bidang_dibaca(x, nama, out)),
        _ => false,
    }
}

/// Nilai yang membacanya tidak bisa gagal, tidak berefek, dan tidak menyebut `nama`: boleh dihitung belakangan.
fn polos(e: &Expr, nama: &str) -> bool {
    match e {
        Expr::Literal(..) => true,
        Expr::Ident(n, _) => n != nama,
        Expr::Array { elems, .. } | Expr::Tuple { elems, .. } => elems.iter().all(|x| polos(x, nama)),
        _ => false,
    }
}

/// Isi literal struct atau tuple sebagai pasangan bidang dan nilainya, urut tulis. `...nama` di ujung berarti sisanya tetap.
fn isi_literal(e: &Expr, nama: &str) -> Option<(Vec<(String, Expr)>, bool)> {
    match e {
        Expr::Tuple { elems, .. } => Some((elems.iter().enumerate().map(|(i, x)| (i.to_string(), x.clone())).collect(), false)),
        Expr::Struct { fields, spread, .. } => {
            let sisa = match spread.as_deref() { None => false, Some(Expr::Ident(n, _)) if n == nama => true, Some(_) => return None };
            Some((fields.iter().map(|f| (f.name.clone(), f.value.clone())).collect(), sisa))
        }
        _ => None,
    }
}

fn bidang(nama: &str, f: &str, span: Span) -> Expr {
    Expr::Field { obj: Box::new(Expr::Ident(nama.to_string(), span)), field: f.to_string(), span }
}

fn tugas(t: Expr, v: Expr) -> Stmt {
    Stmt::Assign(AssignStmt { span: v.span(), targets: vec![t], op: AssignOp::Eq, values: vec![v], bentuk_f32: Default::default() })
}

/// Apakah `e` literal struct/tuple yang salah satu isinya menumbuhkan bidang `nama` sendiri (`Q { isi: q.isi + [v] }`)?
fn menumbuhkan_bidang(e: &Expr, nama: &str) -> bool {
    isi_literal(e, nama).is_some_and(|(isi, _)| isi.iter().any(|(f, v)| pecah(v, &bidang(nama, f, v.span()), nama, &mut Vec::new())))
}

/// `Q { isi: q.isi + [v], n: q.n + 1 }` untuk `q` sendiri sebagai penugasan per bidang. Urutan hitungnya tetap: bidang yang
/// masih dibaca nilai sesudahnya ditulis belakangan. `None` kalau tidak bisa dijamin.
fn per_bidang(isi: &[(String, Expr)], nama: &str) -> Option<Vec<Stmt>> {
    let baca: Vec<Option<std::collections::HashSet<String>>> = isi.iter().map(|(_, v)| {
        let mut s = Default::default();
        bidang_dibaca(v, nama, &mut s).then_some(s)
    }).collect();
    let (mut awal, mut akhir) = (Vec::new(), Vec::new());
    for (i, (f, v)) in isi.iter().enumerate() {
        let tempat = bidang(nama, f, v.span());
        if super::codegen_tumbuh::jalur_sama(v, &tempat) { continue; }
        let masih_dibaca = baca[i + 1..].iter().any(|b| b.as_ref().is_none_or(|b| b.contains(f)));
        let mut langkah = Vec::new();
        if pecah(v, &tempat, nama, &mut langkah) {
            let ke = langkah.into_iter().map(|x| tugas(tempat.clone(), x));
            if !masih_dibaca { awal.extend(ke); }
            else if tambahan_polos(v, &tempat, nama) { akhir.extend(ke); }
            else { return None; }
        } else if !masih_dibaca {
            awal.push(tugas(tempat, v.clone()));
        } else {
            let sementara = format!("$bidang{}_{}", i, v.span().lo.0);
            awal.push(Stmt::Let(LetStmt { is_mut: false, ownership: None, ty: None, lifetime: None, span: v.span(),
                pattern: Pattern::Ident { name: sementara.clone(), is_mut: false, span: v.span() }, init: Box::new(v.clone()) }));
            akhir.push(tugas(tempat, Expr::Ident(sementara, v.span())));
        }
    }
    awal.extend(akhir);
    Some(awal)
}

/// Yang ditambahkan `x + [a] + [b]` ke `diri` semuanya polos.
fn tambahan_polos(e: &Expr, diri: &Expr, nama: &str) -> bool {
    if super::codegen_tumbuh::jalur_sama(e, diri) { return true; }
    match e {
        Expr::Binary { lhs, rhs, .. } => tambahan_polos(lhs, diri, nama) && polos(rhs, nama),
        Expr::Method { obj, args, .. } => tambahan_polos(obj, diri, nama) && args.iter().all(|x| polos(x, nama)),
        Expr::Call { args, .. } => args[1..].iter().all(|x| polos(x, nama)),
        _ => false,
    }
}

/// Varian method ber-`self` milik: `return Q { isi: self.isi + [v] }` jadi `self = Q { .. }  return self`.
pub(crate) fn varian_diri(d: &FnDecl, jenis: &JrgType) -> Option<FnDecl> {
    let mut badan = match &*d.body {
        FnBody::Block(b) => b.clone(),
        FnBody::Expr(e) => Block { stmts: Vec::new(), tail: Some(e.clone()), span: e.span() },
        FnBody::Abstrak => return None,
    };
    if ditangkap_closure_blok(&badan).contains("self") { return None; }
    if let Some(Stmt::Return(ReturnStmt { values, .. })) = badan.stmts.last() {
        if let (None, [v]) = (&badan.tail, values.as_slice()) { badan.tail = Some(Box::new(v.clone())); badan.stmts.pop(); }
    }
    let ekor = badan.tail.take()?;
    let mut ada = blok(&mut badan, "self", jenis);
    let cabang = super::codegen_lipat::badan_tugas(&ekor, "self")?;
    if !semua_diri(&cabang, jenis, &mut ada) || !ada { return None; }
    badan.stmts.extend(cabang.stmts);
    badan.stmts.push(Stmt::Return(ReturnStmt { values: vec![Expr::Ident("self".to_string(), ekor.span())], span: ekor.span() }));
    if !crate::interpreter::capture::blok_mengubah_lalu_kembali_self(&badan) { return None; }
    let mut baru = d.clone();
    baru.body = std::sync::Arc::new(FnBody::Block(badan));
    Some(baru)
}

/// Tiap penugasan utuh ke `self` di sini bernilai literal struct; `ada` menyala kalau salah satunya menumbuhkan bidang.
fn semua_diri(b: &Block, jenis: &JrgType, ada: &mut bool) -> bool {
    b.stmts.iter().all(|s| match s {
        Stmt::Assign(a) if matches!(a.targets.as_slice(), [Expr::Ident(n, _)] if n == "self") => {
            *ada |= menumbuhkan_bidang(&a.values[0], "self");
            sejenis(&a.values[0], jenis)
        }
        Stmt::If(i) => semua_diri(&i.then, jenis, ada) & i.else_ifs.iter().all(|(_, _, c)| semua_diri(c, jenis, ada))
            & i.else_.as_ref().is_none_or(|c| semua_diri(c, jenis, ada)),
        Stmt::Match(m) => m.arms.iter().all(|l| match &l.body { MatchBody::Block(c) => semua_diri(c, jenis, ada), MatchBody::Expr(_) => true }),
        _ => true,
    })
}

/// Apakah ada penugasan ke `nama` di cabang-cabang ini yang menumbuhkannya?
fn ada_tumbuh(b: &Block, nama: &str) -> bool {
    b.stmts.iter().any(|s| match s {
        Stmt::Assign(a) => match (a.targets.as_slice(), a.values.as_slice()) {
            ([t @ Expr::Ident(n, _)], [v]) if n == nama => pecah(v, t, nama, &mut Vec::new()) || menumbuhkan_bidang(v, nama),
            _ => false,
        },
        Stmt::If(i) => ada_tumbuh(&i.then, nama) || i.else_ifs.iter().any(|(_, _, c)| ada_tumbuh(c, nama))
            || i.else_.as_ref().is_some_and(|c| ada_tumbuh(c, nama)),
        Stmt::Match(m) => m.arms.iter().any(|l| matches!(&l.body, MatchBody::Block(c) if ada_tumbuh(c, nama))),
        _ => false,
    })
}

impl Codegen {
    /// `o = if c { o + [i] } else { o }` ditulis di tiap cabangnya, dan `q = Q { isi: q.isi + [i], .. }` per bidang, jadi
    /// lariknya tumbuh di tempat. Dulu seluruh isinya disalin tiap putaran, seperti di dua mesin lain (#1744).
    pub(crate) fn tugas_di_tempat(&mut self, a: &AssignStmt) -> Option<Block> {
        let ([t @ Expr::Ident(n, _)], AssignOp::Eq, [v]) = (a.targets.as_slice(), &a.op, a.values.as_slice()) else { return None };
        if !matches!(v, Expr::If(_) | Expr::Match { .. } | Expr::Ternary { .. } | Expr::Block(_) | Expr::Struct { .. } | Expr::Tuple { .. })
            || !self.akar_lokal_polos(t) { return None; }
        let (ptr, ty) = self.lookup_local(n)?;
        if self.tangkapan.contains(n) || self.bendera_isi.contains_key(&ptr) { return None; }
        if !matches!(v, Expr::Struct { .. } | Expr::Tuple { .. }) {
            let b = super::codegen_lipat::badan_tugas(v, n)?;
            return ada_tumbuh(&b, n).then_some(b);
        }
        if !menumbuhkan_bidang(v, n) { return None; }
        let (mut isi, sisa) = isi_literal(v, n)?;
        match (&ty, v) {
            (JrgType::Tuple(ts), Expr::Tuple { .. }) if ts.len() == isi.len() => {}
            (JrgType::Struct(s), Expr::Struct { ty: te @ TypeExpr::Named(nt), .. }) if nt.args.is_empty() && !s.contains('$')
                && self.resolve_type_pub(te).ok().as_ref() == Some(&ty) => {
                let bidang = &self.types.structs.get(s)?.fields;
                let kenal = |f: &String| bidang.iter().any(|(m, _)| m == f);
                if !isi.iter().all(|(f, _)| kenal(f)) || (!sisa && isi.len() != bidang.len()) { return None; }
            }
            _ => return None,
        }
        let ganda = (1..isi.len()).any(|i| isi[..i].iter().any(|(f, _)| *f == isi[i].0));
        // Yang ditumbuhkan harus larik; teks dan bilangan (`q.n + 1`) lewat penugasan biasa.
        let larik = isi.iter().any(|(f, x)| pecah(x, &bidang(n, f, x.span()), n, &mut Vec::new())
            && matches!(self.tipe_jalur(&bidang(n, f, x.span())), Some(JrgType::Slice(_))));
        if ganda || !larik { return None; }
        isi.retain(|(f, x)| !super::codegen_tumbuh::jalur_sama(x, &bidang(n, f, x.span())));
        Some(Block { stmts: per_bidang(&isi, n)?, tail: None, span: a.span })
    }

    /// `return f(x, i)` di varian pindah: `x` sudah milik fungsi ini dan mati sesudahnya, jadi dipindahkan lagi.
    pub(crate) fn kembali_dipindahkan(&self, v: &Expr) -> Option<String> {
        if !self.rekursi_kini.as_ref().is_some_and(|(m, _)| m.ends_with(AKHIRAN_PINDAH)) { return None; }
        let Expr::Call { func, args, .. } = v else { return None };
        let (x @ Expr::Ident(n, _), sisa) = args.split_first()? else { return None };
        if self.param_pindah.as_deref() != Some(n.as_str()) || !self.akar_lokal_polos(x)
            || sisa.iter().any(|e| names_mentioned(e).contains(n.as_str())) { return None; }
        self.fungsi_program(func).then(|| n.clone())
    }
}
