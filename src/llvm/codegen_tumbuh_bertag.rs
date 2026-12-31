// src/llvm/codegen_tumbuh_bertag.rs — larik di dalam nilai bertag ditumbuhkan dan dipendekkan di tempat (#1660).
// Kotak larik memegang `{ penunjuk, panjang }` langsung, jadi `jrg_slice_tumbuh_umum` bekerja atas muatannya. Tabel
// kapasitasnya mencatat jumlah isi penyangga: pemegang lain yang panjangnya berbeda selalu menyalin dulu.

use crate::parser::{AssignOp, AssignStmt, BinaryOp, Expr, LitKind};
use super::codegen::Codegen;
use super::codegen_any as ka;
use super::codegen_tumbuh::{akar, jalur_murni, jalur_sama};
use super::types::JrgType;

/// `T = T + r`, `T += r`, `T = T.push(e)`, `T = arr::push(T, e)`, dan `concat`: (yang ditambahkan, apakah satu elemen).
fn bentuk_tumbuh(a: &AssignStmt) -> Option<(&Expr, &Expr, bool)> {
    let ([t], [nilai]) = (a.targets.as_slice(), a.values.as_slice()) else { return None };
    if !jalur_murni(t) { return None; }
    Some(match (&a.op, nilai) {
        (AssignOp::PlusEq, r) => (t, r, false),
        (AssignOp::Eq, Expr::Binary { op: BinaryOp::Add, lhs, rhs, .. }) if jalur_sama(lhs, t) => (t, rhs, false),
        (AssignOp::Eq, Expr::Method { obj, method, args, .. })
            if args.len() == 1 && matches!(method.as_str(), "push" | "concat") && jalur_sama(obj, t) => (t, &args[0], method == "push"),
        (AssignOp::Eq, Expr::Call { func, args, .. }) if args.len() == 2 && jalur_sama(&args[0], t) => match &**func {
            Expr::PathExpr { segments, .. } if segments.len() == 2 && segments[0] == "arr"
                && matches!(segments[1].as_str(), "push" | "concat") => (t, &args[1], segments[1] == "push"),
            _ => return None,
        },
        _ => return None,
    })
}

/// Penugasan yang sama dengan yang ditambahkan diganti `r`.
fn dengan_kanan(a: &AssignStmt, r: Expr) -> AssignStmt {
    let nilai = match &a.values[0] {
        _ if !matches!(a.op, AssignOp::Eq) => r,
        Expr::Binary { op, lhs, span, .. } => Expr::biner(op.clone(), lhs.clone(), Box::new(r), *span),
        Expr::Method { obj, method, span, .. } => Expr::Method { obj: obj.clone(), method: method.clone(), args: vec![r], span: *span },
        Expr::Call { func, args, span } => Expr::Call { func: func.clone(), args: vec![args[0].clone(), r], span: *span },
        lain => lain.clone(),
    };
    AssignStmt { values: vec![nilai], ..a.clone() }
}

impl Codegen {
    /// Bentuk tumbuh yang sisi kanannya pasti larik (atau satu elemen) dan tidak bisa menulis sasarannya, dengan
    /// sasaran bertag (`dalam`: wadah sasarannya yang bertag).
    fn tumbuh_bertag_sah<'a>(&mut self, a: &'a AssignStmt, dalam: bool) -> Option<(&'a Expr, &'a Expr, bool)> {
        if self.tumbuh_lambat || self.unit_alias("arr").is_some() { return None; }
        let (t, kanan, elemen) = bentuk_tumbuh(a)?;
        let wadah = if dalam { let (Expr::Field { obj, .. } | Expr::Index { obj, .. }) = t else { return None }; &**obj } else { t };
        if self.tipe_jalur_isi(wadah) != Some(JrgType::Any) { return None; }
        let ty = self.tipe_tanpa_kode(kanan)?;
        let isi = match (elemen, &ty) { (true, t) => t, (false, JrgType::Array(e, _) | JrgType::Slice(e)) => &**e, _ => return None };
        if matches!(isi, JrgType::Never | JrgType::Unit) || matches!(ty, JrgType::Array(_, 0)) { return None; }
        let n = akar(t)?;
        if matches!(a.op, AssignOp::Eq) && (self.kanan_bisa_menulis(n, kanan) || self.indeks_bisa_ditulis(t, kanan)) { return None; }
        Some((t, kanan, elemen))
    }

    /// Tempat bertag yang bisa ditunjuk langsung: lokal, `var` modul, elemen atau field bertipe campur.
    pub(crate) fn coba_tumbuh_bertag(&mut self, a: &AssignStmt) -> Result<bool, String> {
        let Some((t, kanan, elemen)) = self.tumbuh_bertag_sah(a, false) else { return Ok(false) };
        self.push_scope();
        let r = (|| {
            // Bentuk `=` membaca tempatnya dulu: kunci atau indeks yang tidak ada gagal di sana.
            if matches!(a.op, AssignOp::Eq) && !matches!(t, Expr::Ident(..)) { self.codegen_expr(t, None)?; }
            let k = self.titip_nilai(kanan)?;
            let (slot, ty) = self.tempat_tugas(t, &a.op)?;
            let biasa = dengan_kanan(a, k.clone());
            // Dict campur mengingat tipe tiap kuncinya: tempatnya bisa ternyata bertipe.
            if ty != JrgType::Any {
                let lama = std::mem::replace(&mut self.tumbuh_lambat, true);
                let r = self.codegen_assign(&biasa);
                self.tumbuh_lambat = lama;
                return r;
            }
            self.tumbuh_slot(&slot, &k, elemen, |cg| cg.codegen_assign(&biasa))
        })();
        self.pop_scope();
        r.map(|_| true)
    }

    /// `x.f = x.f + r` dan `x[k] = x[k] + r` dengan `x` nilai bertag: lariknya ditumbuhkan di lokal, lalu kotak `x` diganti tanpa menyalin isinya.
    pub(crate) fn tumbuh_isi_bertag(&mut self, a: &AssignStmt) -> Option<Result<(), String>> {
        let (t, kanan, elemen) = self.tumbuh_bertag_sah(a, true)?;
        let span = t.span();
        self.push_scope();
        let r = (|| {
            let s = self.alloca_typed("tmb.", &JrgType::Any);
            let isi = |cg: &mut Self| -> Result<(), String> {
                let v = cg.codegen_expr(t, None)?;
                let v = cg.coerce(&v, &JrgType::Any);
                cg.emit(format!("store %JrgAny {}, ptr {}", v.text, s));
                Ok(())
            };
            let dulu = matches!(a.op, AssignOp::Eq);
            if dulu { isi(self)?; }
            let k = self.titip_nilai(kanan)?;
            if !dulu { isi(self)?; }
            let lama = self.lokal_sementara(s.clone(), JrgType::Any, span);
            let hitung = match &dengan_kanan(a, k.clone()).values[0] {
                r if !dulu => Expr::biner(BinaryOp::Add, Box::new(lama), Box::new(r.clone()), a.span),
                Expr::Binary { op, rhs, span, .. } => Expr::biner(op.clone(), Box::new(lama), rhs.clone(), *span),
                Expr::Method { method, args, span, .. } => Expr::Method { obj: Box::new(lama), method: method.clone(), args: args.clone(), span: *span },
                Expr::Call { func, args, span } => Expr::Call { func: func.clone(), args: vec![lama, args[1].clone()], span: *span },
                _ => unreachable!(),
            };
            self.tumbuh_slot(&s, &k, elemen, |cg| {
                let v = cg.codegen_expr(&hitung, None)?;
                let v = cg.coerce(&v, &JrgType::Any);
                cg.emit(format!("store %JrgAny {}, ptr {}", v.text, s));
                Ok(())
            })?;
            let v = self.load_place(&s, &JrgType::Any);
            match t {
                Expr::Field { obj, field, .. } => self.tulis_field_nilai(obj, field, v, span),
                Expr::Index { obj, idx, .. } => self.tulis_indeks_nilai(obj, idx, v, span),
                _ => unreachable!(),
            }
        })();
        self.pop_scope();
        Some(r)
    }

    /// Larik di tempat bertag `slot` ditambah isi lokal `k` di penyangganya sendiri, kalau jenis isinya (dibaca dari
    /// kata-tag saat jalan) sama atau campur; selain itu `lambat` yang mengerjakan.
    fn tumbuh_slot(&mut self, slot: &str, k: &Expr, elemen: bool, lambat: impl FnOnce(&mut Self) -> Result<(), String>) -> Result<(), String> {
        let Expr::Ident(nk, _) = k else { return Err("nilai tumbuh bukan lokal".into()) };
        let (kp, kt) = self.lookup_local(nk).ok_or("nilai tumbuh hilang")?;
        let isi = match &kt { t if elemen => ka::luruh(t), JrgType::Array(e, _) | JrgType::Slice(e) => ka::luruh(e),
            t => return Err(format!("nilai tumbuh ternyata `{}`", t.display_name())) };
        let mut jenis = Vec::new();
        if isi != JrgType::Any && ka::terlukis(&JrgType::Slice(Box::new(isi.clone()))) { jenis.push(isi); }
        jenis.push(JrgType::Any);
        let kata = self.fresh("tmk.");
        self.emit(format!("{} = load i32, ptr {}", kata, slot));
        let akhir = self.fresh_label("tmb.akhir.");
        for e in jenis {
            let larik = JrgType::Slice(Box::new(e.clone()));
            let Some(w) = self.kata_kotak(&larik) else { continue };
            let (cepat, lain, c) = (self.fresh_label("tmb.cepat."), self.fresh_label("tmb.lain."), self.fresh("tmc."));
            self.emit(format!("{} = icmp eq i32 {}, {}", c, kata, w));
            self.terminate(format!("br i1 {}, label %{}, label %{}", c, cepat, lain));
            self.start_block(cepat.clone());
            let v = self.load_place(&kp, &kt);
            let (rp, rn) = if elemen {
                let x = self.coerce(&v, &e);
                (self.spill_to_place(&x), "1".to_string())
            } else {
                let x = self.coerce(&v, &larik);
                self.bagian_koleksi_pub(&x, &e)
            };
            let p = self.fresh("tmp.");
            self.emit(format!("{} = getelementptr %JrgAny, ptr {}, i32 0, i32 1", p, slot));
            self.ensure_extern("declare void @jrg_slice_tumbuh_umum(ptr, ptr, i64, i64, i64)", "jrg_slice_tumbuh_umum");
            self.emit(format!("call void @jrg_slice_tumbuh_umum(ptr {}, ptr {}, i64 {}, i64 {}, i64 {})",
                p, rp, rn, self.types.sizeof(&e), self.types.alignof(&e).max(1)));
            self.terminate(format!("br label %{}", akhir));
            self.start_block(lain.clone());
        }
        let lama = std::mem::replace(&mut self.tumbuh_lambat, true);
        let r = lambat(self);
        self.tumbuh_lambat = lama;
        r?;
        if !self.is_terminated() { self.terminate(format!("br label %{}", akhir)); }
        self.start_block(akhir.clone());
        Ok(())
    }

    /// `x = arr::pop(x)[0]` atas lokal atau `var` modul bertag: larik cukup dipendekkan, jenis lain lewat jalur biasa.
    pub(crate) fn coba_pop_bertag(&mut self, a: &AssignStmt) -> Result<bool, String> {
        if self.tumbuh_lambat || self.unit_alias("arr").is_some() { return Ok(false); }
        let ([t @ Expr::Ident(..)], AssignOp::Eq, [Expr::Index { obj, idx, .. }]) = (a.targets.as_slice(), &a.op, a.values.as_slice())
            else { return Ok(false) };
        let (Expr::Literal(LitKind::Int(0, _), _), Expr::Call { func, args, .. }) = (&**idx, &**obj) else { return Ok(false) };
        if !matches!(&**func, Expr::PathExpr { segments, .. } if segments.len() == 2 && segments[0] == "arr" && segments[1] == "pop")
            || args.len() != 1 || !jalur_sama(&args[0], t) || self.tipe_jalur(t) != Some(JrgType::Any) { return Ok(false); }
        let (slot, _) = self.tempat_tugas(t, &a.op)?;
        let x = self.load_place(&slot, &JrgType::Any);
        let tag = self.tag_any(&x);
        let (larik, lain, akhir, c) = (self.fresh_label("popt.larik."), self.fresh_label("popt.lain."), self.fresh_label("popt.akhir."), self.fresh("popt."));
        self.emit(format!("{} = icmp eq i32 {}, {}", c, tag.text, ka::TAG_SLICE));
        self.terminate(format!("br i1 {}, label %{}, label %{}", c, larik, lain));
        self.start_block(larik.clone());
        let (p, n, isi, kurang, baru) = (self.fresh("popt."), self.fresh("popt."), self.fresh("popt."), self.fresh("popt."), self.fresh("popt."));
        self.emit(format!("{} = getelementptr %JrgAny, ptr {}, i32 0, i32 1, i32 1", p, slot));
        self.emit(format!("{} = load i64, ptr {}", n, p));
        self.emit(format!("{} = icmp sgt i64 {}, 0", isi, n));
        self.emit(format!("{} = sub i64 {}, 1", kurang, n));
        self.emit(format!("{} = select i1 {}, i64 {}, i64 0", baru, isi, kurang));
        self.emit(format!("store i64 {}, ptr {}", baru, p));
        self.terminate(format!("br label %{}", akhir));
        self.start_block(lain.clone());
        let lama = std::mem::replace(&mut self.tumbuh_lambat, true);
        let r = self.codegen_assign(a);
        self.tumbuh_lambat = lama;
        r?;
        if !self.is_terminated() { self.terminate(format!("br label %{}", akhir)); }
        self.start_block(akhir.clone());
        Ok(true)
    }
}
