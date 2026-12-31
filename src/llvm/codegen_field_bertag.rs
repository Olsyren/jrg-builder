// src/llvm/codegen_field_bertag.rs — `x.f` dan `x.f = v` atas nilai bertag, langsung dari kotaknya.
// Tiap tipe isi lewat penurun bertipe yang sama, jadi hasil, privasi dan kalimat galatnya satu definisi (#1653, #1654).

use crate::lexer::Span;
use crate::parser::{AssignOp, AssignStmt, Expr, Stmt, VarStmt};
use super::codegen::{Codegen, Val};
use super::codegen_any as ka;
use super::types::JrgType;

/// Satu field yang dibaca atau ditulis atas nilai bertag, dari `ruang` (tipe pemilik method tempat situsnya).
#[derive(Clone, Debug)]
pub(crate) struct FieldBertag {
    field: String,
    tulis: bool,
    ruang: Option<String>,
    /// Tipe buram yang badannya sudah dipancarkan; kepalanya (golongan bawaan) dipancarkan sekali.
    terpancar: usize,
    kepala: bool,
}

/// `FieldBertag::field` untuk `x[i]`: yang dibaca membawa indeksnya di `%v`, yang ditulis membawa pasangan `(i, v)` (#1674).
const LEWAT_INDEKS: &str = "[]";

fn nol() -> Span { Span { lo: crate::lexer::BytePos(0), hi: crate::lexer::BytePos(0), file_id: 0 } }

fn golongan_bawaan() -> Vec<(i32, JrgType)> {
    let mut g = vec![(ka::TAG_NIL, JrgType::Nil), (ka::TAG_UNIT, JrgType::Unit), (ka::TAG_BOOL, JrgType::Bool),
        (ka::TAG_INT, JrgType::int_bawaan()), (ka::TAG_FLOAT, JrgType::pecahan_bawaan()), (ka::TAG_RUNE, JrgType::Rune),
        (ka::TAG_STR, JrgType::Str), (ka::TAG_SLICE, JrgType::Slice(Box::new(JrgType::Any))),
        (ka::TAG_DICT, JrgType::Dict(Box::new(JrgType::Any))), (ka::TAG_F128, JrgType::F128)];
    if crate::interpreter::konversi::f32_sungguhan() { g.push((ka::TAG_F32, JrgType::F32)); }
    g
}

impl Codegen {
    fn nomor_field_bertag(&mut self, field: &str, tulis: bool) -> usize {
        let ruang = self.cur_self_ty.clone();
        let ada = self.field_bertag.iter().position(|f| f.field == field && f.tulis == tulis && f.ruang == ruang);
        self.pakai_buram = true;
        self.ensure_extern("declare i32 @jrg_jembatan_titipan(ptr, i64, ptr, i64, ptr)", "jrg_jembatan_titipan");
        ada.unwrap_or_else(|| {
            self.field_bertag.push(FieldBertag { field: field.to_string(), tulis, ruang, terpancar: 0, kepala: false });
            self.field_bertag.len() - 1
        })
    }

    /// `x.f` dibaca atas nilai bertag `v`.
    pub(crate) fn baca_field_bertag(&mut self, v: &Val, field: &str) -> Val {
        let no = self.nomor_field_bertag(field, false);
        let r = self.fresh("fb.");
        self.emit(format!("{} = call %JrgAny @md.fb.{}(%JrgAny {}, %JrgAny zeroinitializer)", r, no, v.text));
        Val { text: r, ty: JrgType::Any }
    }

    /// Kotak baru: isi `v` dengan field `f` diganti `nilai`. Kotak lamanya tidak disentuh.
    pub(crate) fn tulis_field_bertag(&mut self, v: &Val, field: &str, nilai: &Val) -> Val {
        let no = self.nomor_field_bertag(field, true);
        let r = self.fresh("fbt.");
        self.emit(format!("{} = call %JrgAny @md.fb.{}(%JrgAny {}, %JrgAny {})", r, no, v.text, nilai.text));
        Val { text: r, ty: JrgType::Any }
    }

    /// `x[k]` berkunci teks atas isi buram sebuah kotak: field struct, selain itu galat kalimat acuan (#1674).
    pub(crate) fn baca_indeks_buram(&mut self, x: &Val, kunci: &Val, span: Span) -> Result<Val, String> {
        let k = self.kotak_any(kunci, span)?;
        let no = self.nomor_field_bertag(LEWAT_INDEKS, false);
        let r = self.fresh("ib.");
        self.emit(format!("{} = call %JrgAny @md.fb.{}(%JrgAny {}, %JrgAny {})", r, no, x.text, k.text));
        Ok(Val { text: r, ty: JrgType::Any })
    }

    /// `x[i] = v` atas isi buram sebuah kotak (tuple, struct): kotak barunya.
    pub(crate) fn tulis_indeks_buram(&mut self, x: &Val, i: &Val, v: &Val, span: Span) -> Result<Val, String> {
        let pasangan = JrgType::Tuple(vec![JrgType::Any, JrgType::Any]);
        let p = self.alloca_typed("ibp.", &pasangan);
        for (ke, isi) in [i, v].into_iter().enumerate() {
            let isi = self.kotak_any(isi, span)?;
            let t = self.fresh("ibp.");
            self.emit(format!("{} = getelementptr {}, ptr {}, i32 0, i32 {}", t, pasangan.llvm_ty(), p, ke));
            self.emit(format!("store %JrgAny {}, ptr {}", isi.text, t));
        }
        let isi = self.load_place(&p, &pasangan);
        let k = self.kotak_pinjam(&isi, span)?;
        Ok(self.tulis_field_bertag(x, LEWAT_INDEKS, &k))
    }

    /// Badan `x[..]` untuk isi bertipe `ty`. Tuple: tiap posisi lewat penulis field-nya sendiri.
    fn isi_indeks_bertag(&mut self, f: &FieldBertag, ty: &JrgType, o: Expr) -> Result<Val, String> {
        use crate::interpreter::galat_index as gi;
        let sp = nol();
        let mati = || Val { text: "undef".to_string(), ty: JrgType::Any };
        let arg = Val { text: "%v".to_string(), ty: JrgType::Any };
        let nama = ty.nama_typeof();
        if !f.tulis {
            if !matches!(ty, JrgType::Struct(_)) || Self::nama_handle_pustaka(ty).is_some() {
                self.panik(&if matches!(ty, JrgType::Tuple(_)) { gi::tipe_index_salah("tuple", "string") } else { gi::bukan_wadah(&nama) });
                return Ok(mati());
            }
            let k = self.buka_any(&arg, &JrgType::Str, sp)?;
            let p = self.spill_to_place(&k);
            let k = self.lokal_sementara(p, JrgType::Str, sp);
            let x = self.codegen_index(&o, &k, sp)?;
            return Ok(self.coerce(&x, &JrgType::Any));
        }
        if !matches!(ty, JrgType::Struct(_) | JrgType::Tuple(_)) || Self::nama_handle_pustaka(ty).is_some() {
            self.panik(&gi::tak_bisa_ditulis_lewat_index(&nama));
            return Ok(mati());
        }
        let pasangan = JrgType::Tuple(vec![JrgType::Any, JrgType::Any]);
        let isi = self.buka_any(&arg, &pasangan, sp)?;
        let p = self.spill_to_place(&isi);
        let ((pi, _), (pv, _)) = (self.get_field_place(&p, &pasangan, "0", sp)?, self.get_field_place(&p, &pasangan, "1", sp)?);
        let JrgType::Tuple(ts) = ty else {
            let (i, v) = (self.lokal_sementara(pi, JrgType::Any, sp), self.lokal_sementara(pv, JrgType::Any, sp));
            let Expr::Ident(n, _) = &o else { return Err("wadah sementara bukan lokal".into()) };
            let tempat = self.lookup_local(n).ok_or("wadah sementara hilang")?.0;
            self.codegen_assign(&AssignStmt { bentuk_f32: Default::default(), op: AssignOp::Eq, span: sp, values: vec![v],
                targets: vec![Expr::Index { obj: Box::new(o), idx: Box::new(i), span: sp }] })?;
            if self.is_terminated() { return Ok(mati()); }
            let baru = self.load_place(&tempat, ty);
            return self.kotak_any(&baru, sp);
        };
        let (i, v) = (self.load_place(&pi, &JrgType::Any), self.load_place(&pv, &JrgType::Any));
        let (tag, bulat) = (self.tag_any(&i), self.fresh("ibb."));
        self.emit(format!("{} = icmp eq i32 {}, {}", bulat, tag.text, ka::TAG_INT));
        let (ya, tidak) = (self.fresh_label("ib.ya."), self.fresh_label("ib.salah."));
        self.terminate(format!("br i1 {}, label %{}, label %{}", bulat, ya, tidak));
        self.start_block(tidak);
        self.panik_tipe_any(&i, |n| gi::tipe_index_salah("tuple", n));
        self.start_block(ya);
        let i = self.jenuh_i64(&i);
        let i = self.emit_bounds_check_dyn(&i, &ts.len().to_string(), ("tuple", "elemen"));
        let label: Vec<String> = (0..ts.len()).map(|_| self.fresh_label("ib.ke.")).collect();
        let Some((akhir, awal)) = label.split_last() else { return Ok(mati()) };
        let kasus: String = awal.iter().enumerate().map(|(n, l)| format!(" i64 {}, label %{}", n, l)).collect();
        self.terminate(format!("switch i64 {}, label %{} [{} ]", i.text, akhir, kasus));
        let k = Val { text: "%k".to_string(), ty: JrgType::Any };
        for (n, l) in awal.iter().enumerate() {
            self.start_block(l.clone());
            let r = self.tulis_field_bertag(&k, &n.to_string(), &v);
            self.terminate(format!("ret %JrgAny {}", r.text));
        }
        self.start_block(akhir.clone());
        Ok(self.tulis_field_bertag(&k, &awal.len().to_string(), &v))
    }

    /// `x.i = v` atas tuple di dalam kotak. Nilai berjenis lain membuat semua isinya bertag: satu tipe tambahan per
    /// panjang tuple, bukan satu per gabungan jenis (#1674).
    fn ganti_isi_tuple(&mut self, tempat: &str, ts: &[JrgType], ke: usize) -> Result<Val, String> {
        let sp = nol();
        let ty = JrgType::Tuple(ts.to_vec());
        let v = Val { text: "%v".to_string(), ty: JrgType::Any };
        let (fp, fty) = self.get_field_place(tempat, &ty, &ke.to_string(), sp)?;
        if !matches!(fty, JrgType::Any | JrgType::Array(..)) {
            let lama = self.load_place(&fp, &fty);
            let lama = self.kotak_pinjam(&lama, sp)?;
            let (a, b, c) = (self.fresh("git."), self.fresh("git."), self.fresh("git."));
            self.emit(format!("{} = extractvalue %JrgAny {}, 0", a, lama.text));
            self.emit(format!("{} = extractvalue %JrgAny %v, 0", b));
            self.emit(format!("{} = icmp eq i32 {}, {}", c, a, b));
            let (sama, beda) = (self.fresh_label("git.sama."), self.fresh_label("git.beda."));
            self.terminate(format!("br i1 {}, label %{}, label %{}", c, sama, beda));
            self.start_block(sama);
            let isi = self.coerce(&v, &fty);
            self.simpan_slot(&fp, &fty, &isi);
            let baru = self.load_place(tempat, &ty);
            let k = self.kotak_pinjam(&baru, sp)?;
            if !self.is_terminated() { self.terminate(format!("ret %JrgAny {}", k.text)); }
            self.start_block(beda);
        }
        let baru = JrgType::Tuple(vec![JrgType::Any; ts.len()]);
        let q = self.alloca_typed("git.", &baru);
        for n in 0..ts.len() {
            let isi = if n == ke { v.clone() } else {
                let (p, t) = self.get_field_place(tempat, &ty, &n.to_string(), sp)?;
                let x = self.load_place(&p, &t);
                self.kotak_pinjam(&x, sp)?
            };
            let (p, _) = self.get_field_place(&q, &baru, &n.to_string(), sp)?;
            self.emit(format!("store %JrgAny {}, ptr {}", isi.text, p));
        }
        let x = self.load_place(&q, &baru);
        self.kotak_pinjam(&x, sp)
    }

    pub(crate) fn ada_field_bertag_tertunda(&self) -> bool {
        self.field_bertag.iter().any(|f| !f.kepala || f.terpancar < self.tipe_buram.len())
    }

    /// Satu langkah: golongan bawaan sebuah field, atau badannya untuk satu tipe buram lagi.
    pub(crate) fn pancarkan_field_bertag(&mut self) {
        let Some(j) = self.field_bertag.iter().position(|f| !f.kepala || f.terpancar < self.tipe_buram.len()) else { return };
        let f = self.field_bertag[j].clone();
        if !f.kepala {
            self.field_bertag[j].kepala = true;
            for (tag, ty) in golongan_bawaan() { self.badan_field_bertag(&f, &ty, &format!("md.fb.{}.g{}", j, tag)); }
            return;
        }
        self.field_bertag[j].terpancar += 1;
        let t = self.tipe_buram[f.terpancar].clone();
        self.badan_field_bertag(&f, &t, &format!("md.fb.{}.{}", j, f.terpancar + 1));
    }

    /// `@nama(kotak, nilai)`: isi bertipe `ty` dibuka ke lokal, lalu dibaca atau ditulis seperti lokal bertipe itu.
    /// Yang ditolak penurun bertipe saat kompilasi jadi galat SAAT JALAN, karena tipe isinya baru diketahui di sini.
    fn badan_field_bertag(&mut self, f: &FieldBertag, ty: &JrgType, nama: &str) {
        self.mulai_fungsi_kosong(JrgType::Any);
        self.cur_self_ty = f.ruang.clone();
        let situs = std::mem::replace(&mut self.warisi_situs, true);
        let galat = self.errors.len();
        let hasil = self.isi_field_bertag(f, ty);
        let pesan = match hasil {
            Err(e) => Some(e),
            Ok(_) if self.errors.len() > galat => Some(self.errors[galat].clone()),
            Ok(k) => {
                if !self.is_terminated() { self.terminate(format!("ret %JrgAny {}", k.text)); }
                None
            }
        };
        if let Some(p) = pesan {
            self.errors.truncate(galat);
            if self.is_terminated() { let l = self.fresh_label("fb.mati."); self.start_block(l); }
            self.panik(&super::galat::GalatLlvm::dari_pesan(&p).msg);
        }
        let badan = self.take_function_body();
        self.warisi_situs = situs;
        self.cur_self_ty = None;
        self.selesai_fungsi_kosong();
        self.tambah_definisi(format!("define internal %JrgAny @{}(%JrgAny %k, %JrgAny %v) {{\n{}}}\n", nama, badan));
    }

    fn isi_field_bertag(&mut self, f: &FieldBertag, ty: &JrgType) -> Result<Val, String> {
        let sp = nol();
        let isi = self.buka_any(&Val { text: "%k".to_string(), ty: JrgType::Any }, ty, sp)?;
        let tempat = self.spill_to_place(&isi);
        let o = self.lokal_sementara(tempat.clone(), ty.clone(), sp);
        if f.field == LEWAT_INDEKS { return self.isi_indeks_bertag(f, ty, o); }
        if let (true, JrgType::Tuple(ts), Ok(ke)) = (f.tulis, ty, f.field.parse::<usize>()) {
            if ke < ts.len() { return self.ganti_isi_tuple(&tempat, ts, ke); }
        }
        if !f.tulis {
            let x = self.codegen_field(&o, &f.field, sp)?;
            return Ok(self.coerce(&x, &JrgType::Any));
        }
        // Pegangan pustaka tidak bisa dibelokkan ke sel lain (#1612).
        if let Some(h) = Self::nama_handle_pustaka(ty) {
            self.panik(&crate::interpreter::galat_index::tulis_handle(h, &f.field));
            return Ok(Val { text: "undef".to_string(), ty: JrgType::Any });
        }
        // Nilainya sudah milik sendiri (disalin pemanggil), jadi ditaruh langsung.
        if matches!(ty, JrgType::Struct(_)) && self.asal_lebih(ty).is_none() {
            let (fp, fty) = self.get_field_place(&tempat, ty, &f.field, sp)?;
            let v = self.coerce(&Val { text: "%v".to_string(), ty: JrgType::Any }, &fty);
            self.simpan_slot(&fp, &fty, &v);
            // Field lain dibagi dengan kotak lama: isi kotak buram tidak pernah ditulis di tempat, jadi menyalinnya
            // cuma membuat `x.n += 1` seharga seluruh isi `x` (#1660).
            let baru = self.load_place(&tempat, ty);
            return self.kotak_pinjam(&baru, sp);
        }
        let pv = self.spill_to_place(&Val { text: "%v".to_string(), ty: JrgType::Any });
        let v = self.lokal_sementara(pv, JrgType::Any, sp);
        self.codegen_assign(&AssignStmt { bentuk_f32: Default::default(), op: AssignOp::Eq, span: sp, values: vec![v],
            targets: vec![Expr::Field { obj: Box::new(o), field: f.field.clone(), span: sp }] })?;
        if self.is_terminated() { return Ok(Val { text: "undef".to_string(), ty: JrgType::Any }); }
        let baru = self.load_place(&tempat, ty);
        self.kotak_any(&baru, sp)
    }

    /// `@md.fb.J`: pilih badan menurut kata-tag. Titipan `jrgc` lewat jembatan yang membuatnya, tanpa menautkannya.
    pub(crate) fn definisi_field_bertag(&self) -> String {
        let mut out = String::new();
        for (j, f) in self.field_bertag.iter().enumerate() {
            out.push_str(&format!("define internal %JrgAny @md.fb.{}(%JrgAny %k, %JrgAny %v) {{\nentry:\n  %w0 = extractvalue %JrgAny %k, 0\n  \
                %t = and i32 %w0, 255\n  %b = icmp eq i32 %t, {}\n  %w = select i1 %b, i32 %w0, i32 %t\n  switch i32 %w, label %lain [", j, ka::TAG_BURAM));
            let mut badan = String::new();
            let mut kasus = |kata: i32, nama: String| {
                out.push_str(&format!(" i32 {}, label %b{}", kata, kata));
                badan.push_str(&format!("b{0}:\n  %r{0} = call %JrgAny @{1}(%JrgAny %k, %JrgAny %v)\n  ret %JrgAny %r{0}\n", kata, nama));
            };
            for (tag, _) in golongan_bawaan() { kasus(tag, format!("md.fb.{}.g{}", j, tag)); }
            for no in 0..f.terpancar { kasus(ka::TAG_BURAM | ((no as i32 + 1) << 8), format!("md.fb.{}.{}", j, no + 1)); }
            let pintu = if f.tulis { "::field_tulis" } else { "::field" };
            out.push_str(&format!(" ]\n{}lain:\n  %a = alloca [3 x %JrgAny], align 8\n  %h = alloca %JrgAny, align 8\n  \
                store %JrgAny %k, ptr %a\n  %a1 = getelementptr %JrgAny, ptr %a, i64 1\n  store i32 {}, ptr %a1\n  \
                %n = getelementptr %JrgAny, ptr %a1, i32 0, i32 1\n  store ptr @.fbn.{j}, ptr %n\n  \
                %l = getelementptr %JrgAny, ptr %a1, i32 0, i32 1, i32 1\n  store i64 {}, ptr %l\n  \
                %a2 = getelementptr %JrgAny, ptr %a, i64 2\n  store %JrgAny %v, ptr %a2\n  \
                %c = call i32 @jrg_jembatan_titipan(ptr @.fbp.{j}, i64 {}, ptr %a, i64 {}, ptr %h)\n  \
                %r = load %JrgAny, ptr %h\n  ret %JrgAny %r\n}}\n", badan, ka::TAG_STR, f.field.len(), pintu.len(),
                if f.tulis { 3 } else { 2 }, j = j));
            for (awal, teks) in [("fbn", f.field.as_str()), ("fbp", pintu)] {
                out.push_str(&format!("@.{}.{} = private unnamed_addr constant [{} x i8] c\"{}\", align 1\n",
                    awal, j, teks.len(), super::mangle::llvm_escape(teks.as_bytes())));
            }
        }
        out
    }

    /// Jalur ini membaca lewat nilai bertag, jadi seluruh sisanya bertag juga; tanpa memancarkan apa pun.
    pub(crate) fn jalur_bertag(&self, e: &Expr) -> bool {
        match e {
            Expr::Ident(..) => self.tipe_jalur(e) == Some(JrgType::Any) || self.peek_expr_type(e) == Some(JrgType::Any),
            Expr::Field { obj, .. } | Expr::Index { obj, .. } =>
                self.tipe_jalur(e) == Some(JrgType::Any) || self.tempat_bertag(e) || self.jalur_bertag(obj),
            _ => false,
        }
    }

    /// `T = v` dan `T op= v` dengan `T` di dalam nilai bertag. `None` = bukan urusan jalur ini.
    pub(crate) fn tugas_lewat_bertag(&mut self, a: &AssignStmt) -> Option<Result<(), String>> {
        let ([t @ (Expr::Field { obj, .. } | Expr::Index { obj, .. })], [nilai]) = (a.targets.as_slice(), a.values.as_slice())
            else { return None };
        if Self::nama_akar(obj).is_none() || !self.jalur_bertag(obj) { return None; }
        Some(self.tugas_bertag(t, obj, nilai, a))
    }

    /// `var $n = e` di lingkup kini; jawabannya nama lokal itu.
    pub(crate) fn titip_nilai(&mut self, e: &Expr) -> Result<Expr, String> {
        let nama = format!("$t{}", self.fresh("tbj.").trim_start_matches('%').replace('.', "_"));
        self.codegen_stmt(&Stmt::Var(VarStmt { name: nama.clone(), ty: None, init: Some(Box::new(e.clone())), span: e.span() }))?;
        Ok(Expr::Ident(nama, e.span()))
    }

    /// `xs[0].a, xs[1].a = 7, 8` dengan sasaran di dalam nilai bertag: semua sisi kanan dulu, lalu satu per satu.
    pub(crate) fn banyak_lewat_bertag(&mut self, a: &AssignStmt) -> Option<Result<(), String>> {
        if a.targets.len() < 2 || a.targets.len() != a.values.len() || !matches!(a.op, AssignOp::Eq) { return None; }
        if !a.targets.iter().any(|t| matches!(t, Expr::Field { obj, .. } | Expr::Index { obj, .. }
            if Self::nama_akar(obj).is_some() && self.jalur_bertag(obj))) { return None; }
        self.push_scope();
        let r = (|| {
            let titipan = a.values.iter().map(|v| self.titip_nilai(v)).collect::<Result<Vec<_>, _>>()?;
            for (t, v) in a.targets.iter().zip(titipan) {
                self.codegen_assign(&AssignStmt { bentuk_f32: Default::default(), targets: vec![t.clone()], op: AssignOp::Eq, values: vec![v], span: a.span })?;
            }
            Ok(())
        })();
        self.pop_scope();
        Some(r)
    }

    fn tugas_bertag(&mut self, t: &Expr, obj: &Expr, nilai: &Expr, a: &AssignStmt) -> Result<(), String> {
        let tugas = |t: Expr, v: Expr, span: Span| AssignStmt { bentuk_f32: Default::default(), targets: vec![t],
            op: AssignOp::Eq, values: vec![v], span };
        // `T op= v` adalah `T = T op v`; indeks yang memanggil fungsi dihitung sekali dulu.
        if !matches!(a.op, AssignOp::Eq) {
            self.push_scope();
            let r = (|| {
                // Sisi kanan dihitung sebelum indeks sasarannya, seperti acuan.
                let kanan = if matches!(nilai, Expr::Literal(..) | Expr::Ident(..)) { nilai.clone() } else { self.titip_nilai(nilai)? };
                let t = self.angkat_indeks(t)?;
                let baru = Expr::biner(super::codegen::compound_to_binop(&a.op), Box::new(t.clone()), Box::new(kanan), a.span);
                self.codegen_assign(&tugas(t, baru, a.span))
            })();
            self.pop_scope();
            return r;
        }
        let akar_langsung = match obj {
            Expr::Field { obj: o, .. } | Expr::Index { obj: o, .. } => !self.jalur_bertag(o),
            _ => true,
        };
        if akar_langsung {
            return match t {
                Expr::Field { field, span, .. } => self.tulis_field_titipan(obj, field, nilai, *span),
                Expr::Index { idx, span, .. } => self.tulis_indeks_bertag(obj, idx, nilai, *span),
                _ => unreachable!(),
            };
        }
        // `y.g.f = v` dengan `y` bertag: `s = y.g; s.f = v; y.g = s`, sesudah `v` lalu indeksnya dihitung.
        let sp = t.span();
        let id = self.fresh("tbj.").trim_start_matches('%').replace('.', "_");
        let (nv, ns) = (format!("$v{}", id), format!("$s{}", id));
        let ident = |n: &str| Expr::Ident(n.to_string(), sp);
        let var = |n: &str, e: Expr| Stmt::Var(VarStmt { name: n.to_string(), ty: None, init: Some(Box::new(e)), span: sp });
        self.push_scope();
        let r = (|| {
            self.codegen_stmt(&var(&nv, nilai.clone()))?;
            let t = self.angkat_indeks(t)?;
            let (Expr::Field { obj, .. } | Expr::Index { obj, .. }) = &t else { unreachable!() };
            let ganti = match &t {
                Expr::Field { field, span, .. } => Expr::Field { obj: Box::new(ident(&ns)), field: field.clone(), span: *span },
                Expr::Index { idx, span, .. } => Expr::Index { obj: Box::new(ident(&ns)), idx: idx.clone(), span: *span },
                _ => unreachable!(),
            };
            for s in [var(&ns, (**obj).clone()), Stmt::Assign(tugas(ganti, ident(&nv), a.span)),
                      Stmt::Assign(tugas((**obj).clone(), ident(&ns), a.span))] {
                self.codegen_stmt(&s)?;
            }
            Ok(())
        })();
        self.pop_scope();
        r
    }
}
