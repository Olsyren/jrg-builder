// src/llvm/codegen_math_bertag.rs — `math::` dan nilai cadangan yang jenisnya baru diketahui saat jalan (#1679).

use super::codegen::{Codegen, Val};
use super::codegen_any::{satukan_jenis, TAG_F128, TAG_F32, TAG_FLOAT, TAG_INT, TAG_RUNE, TAG_STR};
use super::codegen_konversi::{Cetak, PENANDA};
use super::types::JrgType;
use crate::interpreter::konversi as k;
use crate::lexer::Span;
use crate::parser::{BinaryOp, Expr, PrimTy, TypeExpr};

/// Jenis sebuah argumen `math::`: pasti saat kompilasi, atau tag (`i32`) yang dibaca saat jalan.
pub(crate) enum JenisAngka { Tetap(JrgType), Saat(String) }

impl Codegen {
    /// Argumen `math::` sebagai `float`. Yang bertag dibuka menurut tagnya; yang bukan bilangan, dan `f128`, gagal saat
    /// jalan dengan kalimat acuan. Dulu cuma tag `float` yang diterima, jadi `math::sqrt(x)` atas `int` bertag ditolak.
    pub(crate) fn angka_ke_f64(&mut self, v: &Val, nama: &str, span: Span) -> Result<(Val, JenisAngka), String> {
        if v.ty != JrgType::Any { return Ok((self.coerce_longgar(v, &JrgType::F64), JenisAngka::Tetap(v.ty.clone()))); }
        let kotak = self.kotak_pinjam(v, span)?;
        let tag = self.tag_any(&kotak);
        let slot = self.alloca_typed("mbt.", &JrgType::F64);
        let mut jenis = vec![(TAG_INT, JrgType::int_bawaan()), (TAG_FLOAT, JrgType::F64)];
        if self.pecahan_lain { jenis.push((TAG_F32, JrgType::F32)); }
        let label: Vec<String> = jenis.iter().map(|_| self.fresh_label("mbt.j.")).collect();
        let (sisa, akhir) = (self.fresh_label("mbt.sisa."), self.fresh_label("mbt.end."));
        let kasus: String = jenis.iter().zip(&label).map(|((t, _), l)| format!(" i32 {}, label %{}", t, l)).collect();
        self.terminate(format!("switch i32 {}, label %{} [{} ]", tag.text, sisa, kasus));
        for ((_, ty), l) in jenis.iter().zip(label) {
            self.start_block(l);
            let x = self.buka_any(&kotak, ty, span)?;
            self.simpan_f64(&x, &slot, &akhir);
        }
        self.start_block(sisa);
        let lebar = self.kotak_lebar(&kotak);
        let (ya, bukan) = (self.fresh_label("mbt.lebar."), self.fresh_label("mbt.bukan."));
        self.terminate(format!("br i1 {}, label %{}, label %{}", lebar, ya, bukan));
        self.start_block(ya);
        let x = self.buka_any(&kotak, &JrgType::I128, span)?;
        self.simpan_f64(&x, &slot, &akhir);
        self.start_block(bukan);
        if self.pecahan_lain {
            let q = self.fresh("mbt.");
            self.emit(format!("{} = icmp eq i32 {}, {}", q, tag.text, TAG_F128));
            let (ya, tidak) = (self.fresh_label("mbt.f128."), self.fresh_label("mbt.tolak."));
            self.terminate(format!("br i1 {}, label %{}, label %{}", q, ya, tidak));
            self.start_block(ya);
            self.panik(&k::pesan_f128_belum(nama));
            self.start_block(tidak);
        }
        let tipe = self.typeof_any(&kotak)?;
        self.panik_sisip(&format!("{}: butuh angka, dapat `{}`", nama, PENANDA), &Cetak::Teks(tipe));
        self.start_block(akhir);
        Ok((self.load_place(&slot, &JrgType::F64), JenisAngka::Saat(tag.text)))
    }

    fn simpan_f64(&mut self, x: &Val, slot: &str, akhir: &str) {
        let d = self.coerce_longgar(x, &JrgType::F64);
        self.emit(format!("store double {}, ptr {}", d.text, slot));
        self.terminate(format!("br label %{}", akhir));
    }

    /// `sempit_m` ketika ada argumen bertag. Program yang tidak menyebut `f32` hasilnya pasti `float`; selain itu jenisnya
    /// diputuskan saat jalan (ada `f32` dan tidak ada `float`) dan hasilnya nilai bertag.
    pub(crate) fn sempit_m_bertag(&mut self, h: Val, arg: &[JenisAngka], span: Span) -> Result<Val, String> {
        let tetap: Vec<&JrgType> = arg.iter().filter_map(|j| match j { JenisAngka::Tetap(t) => Some(t), _ => None }).collect();
        if tetap.len() == arg.len() { return Ok(self.sempit_m(h, &tetap)); }
        if !self.pecahan_lain || tetap.iter().any(|t| **t == JrgType::F64) { return Ok(h); }
        let mut ada = [tetap.iter().any(|t| **t == JrgType::F32).to_string(), "false".to_string()];
        for j in arg {
            let JenisAngka::Saat(t) = j else { continue };
            for (a, kode) in ada.iter_mut().zip([TAG_F32, TAG_FLOAT]) {
                let (c, r) = (self.fresh("mbm."), self.fresh("mbm."));
                self.emit(format!("{} = icmp eq i32 {}, {}", c, t, kode));
                self.emit(format!("{} = or i1 {}, {}", r, a, c));
                *a = r;
            }
        }
        let (bukan, sempit, r) = (self.fresh("mbm."), self.fresh("mbm."), self.fresh("mbm."));
        self.emit(format!("{} = xor i1 {}, true", bukan, ada[1]));
        self.emit(format!("{} = and i1 {}, {}", sempit, ada[0], bukan));
        let kecil = self.coerce_longgar(&h, &JrgType::F32);
        let (a, b) = (self.kotak_any(&kecil, span)?, self.kotak_any(&h, span)?);
        self.emit(format!("{} = select i1 {}, %JrgAny {}, %JrgAny {}", r, sempit, a.text, b.text));
        Ok(Val { text: r, ty: JrgType::Any })
    }

    /// Aturan M atas nilai bertag: `f32` yang terpilih jadi `float` kalau salah satu pesertanya `float` (#1751). Isi kotak
    /// `f32` sudah `double`, jadi cuma tagnya yang diganti.
    pub(crate) fn lebarkan_f32_bertag(&mut self, terpilih: String, peserta: &[&Val]) -> Val {
        if !self.pecahan_lain { return Val { text: terpilih, ty: JrgType::Any }; }
        let mut ada = "false".to_string();
        for p in peserta {
            let (w, c, r) = (self.fresh("lf."), self.fresh("lf."), self.fresh("lf."));
            self.emit(format!("{} = extractvalue %JrgAny {}, 0", w, p.text));
            self.emit(format!("{} = icmp eq i32 {}, {}", c, w, TAG_FLOAT));
            self.emit(format!("{} = or i1 {}, {}", r, ada, c));
            ada = r;
        }
        let (w, c, ganti, baru, r) = (self.fresh("lf."), self.fresh("lf."), self.fresh("lf."), self.fresh("lf."), self.fresh("lf."));
        self.emit(format!("{} = extractvalue %JrgAny {}, 0", w, terpilih));
        self.emit(format!("{} = icmp eq i32 {}, {}", c, w, TAG_F32));
        self.emit(format!("{} = and i1 {}, {}", ganti, c, ada));
        self.emit(format!("{} = select i1 {}, i32 {}, i32 {}", baru, ganti, TAG_FLOAT, w));
        self.emit(format!("{} = insertvalue %JrgAny {}, i32 {}, 0", r, terpilih, baru));
        Val { text: r, ty: JrgType::Any }
    }

    /// `math::clamp` dengan argumen bertag: rumus acuan lewat pembanding umum, jawabannya argumen aslinya.
    pub(crate) fn clamp_bertag(&mut self, v: &Val, lo: &Val, hi: &Val, span: Span) -> Result<Val, String> {
        let c = self.urut_any(&BinaryOp::Gt, lo, hi, span)?;
        let terbalik = self.to_i1(&c);
        self.jaga_batas_clamp(&terbalik, lo, hi, span);
        let c = self.urut_any(&BinaryOp::Lt, v, lo, span)?;
        let bawah = self.to_i1(&c);
        let c = self.urut_any(&BinaryOp::Gt, v, hi, span)?;
        let atas = self.to_i1(&c);
        let (kv, kl, kh) = (self.kotak_any(v, span)?, self.kotak_any(lo, span)?, self.kotak_any(hi, span)?);
        let (r1, r2) = (self.fresh("clr."), self.fresh("clr."));
        self.emit(format!("{} = select i1 {}, %JrgAny {}, %JrgAny {}", r1, atas, kh.text, kv.text));
        self.emit(format!("{} = select i1 {}, %JrgAny {}, %JrgAny {}", r2, bawah, kl.text, r1));
        Ok(self.lebarkan_f32_bertag(r2, &[&kv, &kl, &kh]))
    }

    /// Nilai bertag ke tempat BERANOTASI pecahan (aturan N, #1685): `f32` melebar ke `float`, `float` dibulatkan ke `f32`, bulat
    /// ke `f32` kalau tepat. Tanpa anotasi tetap lewat `coerce` yang menolak: di sana jenis aslinya yang harus bertahan.
    pub(crate) fn isi_anotasi(&mut self, v: Val, te: Option<&TypeExpr>, ke: &JrgType) -> Val {
        let pecahan = matches!(te, Some(TypeExpr::Primitive(PrimTy::F32 | PrimTy::F64))) && matches!(ke, JrgType::F32 | JrgType::F64);
        if v.ty != JrgType::Any || !pecahan || !self.pecahan_lain { return v; }
        let tag = self.tag_any(&v);
        let slot = self.alloca_typed("ian.", ke);
        let akhir = self.fresh_label("ian.end.");
        let asal: &[(i32, JrgType)] = if *ke == JrgType::F64 { &[(TAG_F32, JrgType::F32)] }
            else { &[(TAG_FLOAT, JrgType::F64), (TAG_INT, JrgType::int_bawaan())] };
        for (t, jenis) in asal {
            let (c, ya, lanjut) = (self.fresh("ian."), self.fresh_label("ian.ya."), self.fresh_label("ian.bkn."));
            self.emit(format!("{} = icmp eq i32 {}, {}", c, tag.text, t));
            self.terminate(format!("br i1 {}, label %{}, label %{}", c, ya, lanjut));
            self.start_block(ya);
            let nol = Span { lo: crate::lexer::BytePos(0), hi: crate::lexer::BytePos(0), file_id: 0 };
            let isi = self.buka_any(&v, jenis, nol).unwrap_or_else(|_| Val { text: "undef".into(), ty: jenis.clone() });
            // Bulat lewat `coerce`: yang tidak tepat di `f32` gagal keras.
            let isi = if jenis.is_int() { self.coerce(&isi, ke) } else { self.coerce_longgar(&isi, ke) };
            self.emit(format!("store {} {}, ptr {}", ke.llvm_ty(), isi.text, slot));
            self.terminate(format!("br label %{}", akhir));
            self.start_block(lanjut);
        }
        let isi = self.coerce(&v, ke);
        self.emit(format!("store {} {}, ptr {}", ke.llvm_ty(), isi.text, slot));
        self.terminate(format!("br label %{}", akhir));
        self.start_block(akhir);
        self.load_place(&slot, ke)
    }

    /// Argumen pertama `str::` yang bertag: teks atau rune, selain itu gagal saat jalan dengan kalimat acuan (#1680).
    pub(crate) fn teks_bertag(&mut self, v: &Val, nama: &str, peran: &str, span: Span) -> Result<Val, String> {
        let kotak = self.kotak_pinjam(v, span)?;
        let tag = self.tag_any(&kotak);
        let slot = self.alloca_typed("tbt.", &JrgType::Str);
        let (teks, rune) = (self.fresh_label("tbt.teks."), self.fresh_label("tbt.rune."));
        let (lain, akhir) = (self.fresh_label("tbt.lain."), self.fresh_label("tbt.end."));
        self.terminate(format!("switch i32 {}, label %{} [ i32 {}, label %{} i32 {}, label %{} ]",
            tag.text, lain, TAG_STR, teks, TAG_RUNE, rune));
        for (l, ty) in [(teks, JrgType::Str), (rune, JrgType::Rune)] {
            self.start_block(l);
            let x = self.buka_any(&kotak, &ty, span)?;
            let x = self.teks_atau_rune(&x);
            self.emit(format!("store %JrgStr {}, ptr {}", x.text, slot));
            self.terminate(format!("br label %{}", akhir));
        }
        self.start_block(lain);
        let tipe = self.typeof_any(&kotak)?;
        let pola = crate::interpreter::pesan_arg_harus_teks(nama, peran, PENANDA);
        self.panik_sisip(&pola, &Cetak::Teks(tipe));
        self.start_block(akhir);
        Ok(self.load_place(&slot, &JrgType::Str))
    }

    /// Argumen `math::wrap_*` yang bertag, sebagai 64 bit terbawah: bulat di luar 64 bit dipotong, seperti yang bertipe pasti.
    pub(crate) fn bit64_bertag(&mut self, v: &Val, nama: &str, span: Span) -> Result<String, String> {
        let kotak = self.kotak_pinjam(v, span)?;
        let lebar = self.kotak_lebar(&kotak);
        let slot = self.alloca_typed("w64b.", &JrgType::lebar_mesin());
        let (ya, biasa) = (self.fresh_label("w64b.lebar."), self.fresh_label("w64b.biasa."));
        let akhir = self.fresh_label("w64b.end.");
        self.terminate(format!("br i1 {}, label %{}, label %{}", lebar, ya, biasa));
        self.start_block(ya);
        let x = self.buka_any(&kotak, &JrgType::I128, span)?;
        let r = self.fresh("w64b.");
        self.emit(format!("{} = trunc i128 {} to i64", r, x.text));
        self.emit(format!("store i64 {}, ptr {}", r, slot));
        self.terminate(format!("br label %{}", akhir));
        self.start_block(biasa);
        let x = self.bulat_bertag(&kotak, nama, false, span)?;
        self.emit(format!("store i64 {}, ptr {}", x.text, slot));
        self.terminate(format!("br label %{}", akhir));
        self.start_block(akhir);
        Ok(self.load_place(&slot, &JrgType::lebar_mesin()).text)
    }

    /// Nilai bertag yang wajib bulat: jenis lain gagal saat jalan dengan `pesan(tipe)`, atau kalimat `khusus` tagnya.
    pub(crate) fn wajib_bulat(&mut self, v: &Val, khusus: &[(i32, String)], pesan: impl Fn(&str) -> String) {
        if v.ty != JrgType::Any { return; }
        let lebar = self.kotak_lebar(v);
        let tag = self.tag_any(v);
        let (b, sah) = (self.fresh("wbt."), self.fresh("wbt."));
        self.emit(format!("{} = icmp eq i32 {}, {}", b, tag.text, TAG_INT));
        self.emit(format!("{} = or i1 {}, {}", sah, b, lebar));
        let (ya, salah, umum) = (self.fresh_label("wbt.ya."), self.fresh_label("wbt.salah."), self.fresh_label("wbt.umum."));
        self.terminate(format!("br i1 {}, label %{}, label %{}", sah, ya, salah));
        self.start_block(salah);
        let label: Vec<String> = khusus.iter().map(|_| self.fresh_label("wbt.k.")).collect();
        let kasus: String = khusus.iter().zip(&label).map(|((t, _), l)| format!(" i32 {}, label %{}", t, l)).collect();
        self.terminate(format!("switch i32 {}, label %{} [{} ]", tag.text, umum, kasus));
        for ((_, p), l) in khusus.iter().zip(label) { self.start_block(l); self.panik(p); }
        self.start_block(umum);
        self.panik_tipe_any(v, pesan);
        self.start_block(ya);
    }

    /// Argumen bulat sebuah builtin (jumlah, indeks) yang bertag, sebagai `i64`; jenis lain gagal saat jalan dengan kalimat
    /// acuan yang menyebut `nama`. `jenuh`: bulat di luar 64 bit dijepit ke batasnya (`arr::take(a, 2^64)`), bukan ditolak.
    pub(crate) fn bulat_bertag(&mut self, v: &Val, nama: &str, jenuh: bool, span: Span) -> Result<Val, String> {
        self.bulat_bertag_dgn(v, nama, jenuh, &|t, p| crate::interpreter::pesan_bukan_bulat(nama, t, p), span)
    }

    /// `pesan(tipe, pecahan)` untuk builtin yang kalimatnya lain (`range` menyebut nomor argumennya).
    pub(crate) fn bulat_bertag_dgn(&mut self, v: &Val, nama: &str, jenuh: bool, pesan: &dyn Fn(&str, Option<&str>) -> String,
                                   span: Span) -> Result<Val, String> {
        let kotak = self.kotak_pinjam(v, span)?;
        let lebar = self.kotak_lebar(&kotak);
        let slot = self.alloca_typed("bbt.", &JrgType::lebar_mesin());
        let mut jenis = vec![(TAG_INT, JrgType::int_bawaan()), (TAG_FLOAT, JrgType::F64)];
        if self.pecahan_lain { jenis.push((TAG_F32, JrgType::F32)); }
        let label: Vec<String> = jenis.iter().map(|_| self.fresh_label("bbt.j.")).collect();
        let (besar, biasa) = (self.fresh_label("bbt.besar."), self.fresh_label("bbt.biasa."));
        let (sisa, akhir) = (self.fresh_label("bbt.sisa."), self.fresh_label("bbt.end."));
        self.terminate(format!("br i1 {}, label %{}, label %{}", lebar, besar, biasa));
        self.start_block(besar);
        let x = self.buka_any(&kotak, &JrgType::I128, span)?;
        let x = if jenuh { self.jenuh_i64(&x) } else { self.ke_i64_terperiksa(&x, nama) };
        self.emit(format!("store i64 {}, ptr {}", x.text, slot));
        self.terminate(format!("br label %{}", akhir));
        self.start_block(biasa);
        let tag = self.tag_any(&kotak);
        let kasus: String = jenis.iter().zip(&label).map(|((t, _), l)| format!(" i32 {}, label %{}", t, l)).collect();
        self.terminate(format!("switch i32 {}, label %{} [{} ]", tag.text, sisa, kasus));
        for ((_, ty), l) in jenis.iter().zip(label) {
            self.start_block(l);
            let x = self.buka_any(&kotak, ty, span)?;
            if ty.is_int() {
                self.emit(format!("store i64 {}, ptr {}", x.text, slot));
                self.terminate(format!("br label %{}", akhir));
                continue;
            }
            // Angkanya muncul dua kali di kalimat acuan (`dapat pecahan ..`, `tulis .. as int`), jadi dirangkai di sini.
            let angka = self.num_to_str(&x)?;
            let kalimat = pesan("float", Some(PENANDA));
            let mut utuh: Option<Val> = None;
            for potong in kalimat.split(PENANDA) {
                let potong = self.intern_string(potong);
                utuh = Some(match utuh {
                    None => potong,
                    Some(u) => { let u = self.str_concat(&u, &angka)?; self.str_concat(&u, &potong)? }
                });
            }
            if let Some(u) = utuh { self.panik_teks(&u.text); }
        }
        self.start_block(sisa);
        let tipe = self.typeof_any(&kotak)?;
        self.panik_sisip(&pesan(PENANDA, None), &Cetak::Teks(tipe));
        self.start_block(akhir);
        Ok(self.load_place(&slot, &JrgType::lebar_mesin()))
    }

    /// Nilai cadangan `get_or`/`unwrap_or`/`dict::get_or` dan tipe hasilnya: tipe isinya, atau tipe yang memuat keduanya
    /// kalau cadangannya berjenis lain. Dulu cadangannya dipaksa ke tipe isinya, jadi `[f].get_or(4, 1.5)` menjawab `f32`.
    pub(crate) fn cadangan(&mut self, isi: &JrgType, e: &Expr) -> Result<(Val, JrgType), String> {
        let duga = super::codegen_expr::tipe_bawaan_ekspresi(e).or_else(|| self.peek_expr_type(e));
        let sejenis = duga.is_none_or(|d| tipe_cadangan(isi, &d) == *isi);
        let v = self.codegen_expr(e, sejenis.then_some(isi))?;
        let ke = tipe_cadangan(isi, &v.ty);
        Ok((self.coerce(&v, &ke), ke))
    }
}

/// Tipe hasil sebuah pintu bercadangan: isi `isi`, cadangan `lain`. Dipakai penurun dan penduga.
pub(crate) fn tipe_cadangan(isi: &JrgType, lain: &JrgType) -> JrgType {
    if matches!(lain, JrgType::Never | JrgType::Unit) { return isi.clone(); }
    let polos = isi.tanpa_kotak();
    let t = satukan_jenis(&polos, &lain.tanpa_kotak());
    if t == polos { isi.clone() } else { t }
}
