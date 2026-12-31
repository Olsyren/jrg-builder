// `fold`/`reduce` dengan akumulator berpenyangga (larik, dict, tuple atau struct berisi itu) diturunkan sebagai `for`
// biasa: `a + [x]` tumbuh di tempat dan memori tiap putaran dipulihkan, dulu tiap putaran menyalin semuanya (#1697).

use crate::interpreter::capture::{ada_keluar, names_mentioned};
use crate::lexer::Span;
use crate::parser::*;

use super::codegen::{Codegen, Val};
use super::codegen_closure::nama_naik_ke_heap_ekspr;
use super::types::JrgType;

/// `|_, x| ..`: akumulator yang tidak dibaca tetap punya tempat.
pub(super) fn nama_akumulator(a: &str) -> String { if a == "_" { "$akum".to_string() } else { a.to_string() } }

/// Badan closure sebagai pernyataan yang menaruh hasilnya di `a`; cabang yang menjawab `a` sendiri tidak menulis apa pun.
/// `None`: ada jalan yang tidak menghasilkan nilai.
pub(super) fn badan_tugas(e: &Expr, a: &str) -> Option<Block> {
    let span = e.span();
    let blok = |b: &Block| -> Option<Block> {
        let ekor = badan_tugas(b.tail.as_deref()?, a)?;
        Some(Block { stmts: b.stmts.iter().cloned().chain(ekor.stmts).collect(), tail: None, span: b.span })
    };
    let satu = |s: Stmt| Some(Block { stmts: vec![s], tail: None, span });
    match e {
        Expr::Ident(n, _) if n == a => Some(Block { stmts: Vec::new(), tail: None, span }),
        Expr::Block(b) => blok(b),
        Expr::Ternary { cond, then, else_, .. } => satu(Stmt::If(IfStmt {
            init: None, cond: cond.clone(), then: badan_tugas(then, a)?, else_ifs: Vec::new(), else_: Some(badan_tugas(else_, a)?), span,
        })),
        Expr::If(i) => satu(Stmt::If(IfStmt {
            init: i.init.clone(), cond: i.cond.clone(), then: blok(&i.then)?,
            else_ifs: i.else_ifs.iter().map(|(s, c, b)| Some((s.clone(), c.clone(), blok(b)?))).collect::<Option<_>>()?,
            else_: Some(blok(i.else_.as_ref()?)?), span: i.span,
        })),
        Expr::Match { scrutinee, arms, .. } => {
            let arms = arms.iter().map(|l| Some(MatchArm {
                body: MatchBody::Block(match &l.body { MatchBody::Expr(e) => badan_tugas(e, a)?, MatchBody::Block(b) => blok(b)? }),
                ..l.clone()
            })).collect::<Option<_>>()?;
            satu(Stmt::Match(MatchStmt { scrutinee: scrutinee.clone(), arms, span }))
        }
        lain => satu(Stmt::Assign(AssignStmt { bentuk_f32: Default::default(), targets: vec![Expr::Ident(a.to_string(), span)],
            op: AssignOp::Eq, values: vec![lain.clone()], span })),
    }
}

/// `var b = a` di kepala badan (salinan parameter yang ditulis, `nama_lokal`) dibuang: `b` langsung jadi akumulatornya.
fn akumulator(isi: &mut Expr, a: &str) -> Option<String> {
    let Expr::Block(b) = isi else { return None };
    let dari = |s: &Stmt| match s {
        Stmt::Var(VarStmt { name, ty: None, init: Some(e), .. }) => match &**e { Expr::Ident(n, _) => Some((name.clone(), n == a)), _ => None },
        _ => None,
    };
    let i = b.stmts.iter().map_while(dari).position(|(_, milik)| milik)?;
    let nama = dari(&b.stmts[i])?.0;
    b.stmts.remove(i);
    Some(nama)
}

impl Codegen {
    /// `None`: bentuknya bukan urusan jalur ini, dan closure-nya diturunkan sebagai fungsi seperti biasa.
    pub(crate) fn lipat_sebaris(&mut self, obj: &Val, elem: &JrgType, awal: &Val, awal_e: &Expr, fungsi: &Expr, span: Span)
        -> Result<Option<Val>, String>
    {
        let Expr::Closure { params, body, is_move: false, .. } = fungsi else { return Ok(None) };
        let [pa, px] = params.as_slice() else { return Ok(None) };
        let polos = |p: &FnParam| matches!(p.ty, TypeExpr::Inferred) && p.default.is_none() && !p.is_variadic;
        let (Pattern::Ident { name: a, .. }, Pattern::Ident { name: x, .. }) = (&pa.pattern, &px.pattern) else { return Ok(None) };
        if !polos(pa) || !polos(px) || !self.butuh_salin(&awal.ty) || ada_keluar(body) { return Ok(None); }
        let mut isi = (**body).clone();
        let nama = akumulator(&mut isi, a).unwrap_or_else(|| nama_akumulator(a));
        let disebut = names_mentioned(&isi);
        let dalam = nama_naik_ke_heap_ekspr(&isi);
        if (nama != *a && disebut.contains(a)) || dalam.contains(&nama) { return Ok(None); }
        let Some(blok) = badan_tugas(&isi, &nama) else { return Ok(None) };

        // Nama milik badan ini bukan tangkapan lagi, kecuali yang disebut closure di dalamnya.
        let (tangkapan, ditangkap, tumbuh, bagi) = (self.tangkapan.clone(), self.ditangkap_closure.clone(),
            self.lokal_tumbuh.clone(), std::mem::take(&mut self.calon_bagi));
        for n in disebut.iter().chain([&nama, x]) {
            if self.lookup_local(n).is_none() && !dalam.contains(n) { self.tangkapan.remove(n); self.ditangkap_closure.remove(n); }
        }
        let terlihat: Vec<(String, JrgType)> = disebut.iter().filter_map(|n| Some((n.clone(), self.lookup_local(n)?.1))).collect();
        let mut benih = self.benih_closure(&terlihat);
        benih.insert(nama.clone(), awal.ty.clone());
        benih.insert(x.clone(), elem.clone());
        let subst = self.cur_fn_generics.clone();
        for (n, t) in self.tumbuh_dari(&[], &blok, benih.clone(), &subst, "$closure") {
            if n != nama && self.lookup_local(&n).is_none() { self.lokal_tumbuh.insert(n, t); }
        }
        self.tandai_lokal_berganti(&blok, &subst, &benih);

        self.push_scope();
        let mulai = self.ambil_milik(awal_e, awal.clone());
        let hasil = mulai.and_then(|v| {
            let slot = self.alloca_typed("hofa.", &awal.ty);
            self.emit(format!("store {} {}, ptr {}", awal.ty.llvm_ty(), v.text, slot));
            self.define_local(&nama, slot.clone(), awal.ty.clone());
            self.slot_lipat.insert(slot.clone(), span);
            let tempat = self.spill_to_place(obj);
            let (data, n) = self.data_dan_panjang(&tempat, &obj.ty, elem);
            let panjang = Val { text: n, ty: JrgType::lebar_mesin() };
            self.codegen_for_elems(&["_".to_string(), x.clone()], &data, elem, panjang, &blok, &None, true)?;
            Ok(self.load_place(&slot, &awal.ty))
        });
        self.pop_scope();
        (self.tangkapan, self.ditangkap_closure, self.lokal_tumbuh, self.calon_bagi) = (tangkapan, ditangkap, tumbuh, bagi);
        hasil.map(Some)
    }
}
