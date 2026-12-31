// src/llvm/codegen_fn_bertag.rs — memanggil fungsi yang tersimpan di dalam nilai bertag (field `_`, larik campur,
// parameter tanpa anotasi): tanda tangan aslinya dipilih dari kata-tag saat jalan.

use crate::lexer::Span;
use crate::parser::Expr;
use super::codegen::{Codegen, Val};
use super::codegen_any::TAG_BURAM;
use super::codegen_desk::DeskFn;
use super::types::JrgType;

/// Situs pemanggilan ber-`n` argumen: adaptor ke `fn(any × n) -> any` per tipe fungsi yang pernah dikotakkan.
#[derive(Clone, Debug)]
pub(crate) struct FnBertag {
    n: usize,
    /// Berapa tipe buram yang sudah ditimbang, dan adaptor tiap nomor yang aritasnya cocok.
    terpancar: usize,
    ada: Vec<(usize, String)>,
    gagal: bool,
}

fn umum(n: usize) -> JrgType { JrgType::Fn(vec![JrgType::Any; n], Box::new(JrgType::Any)) }

impl Codegen {
    /// Nilai bertag yang dipanggil dengan `n` argumen, sebagai `fn(any × n) -> any`. Tanda tangan lain lewat adaptornya:
    /// muatan kotak fungsi adalah penunjuk ke `%JrgFn`, persis lingkungan yang dibaca adaptor, jadi tanpa alokasi (#1670).
    pub(crate) fn buka_fungsi_bertag(&mut self, v: &Val, n: usize) -> Val {
        let ft = umum(n);
        let kata = self.kata_buram(&ft);
        self.pakai_buram = true;
        self.pakai_desk = true;
        self.ensure_extern("declare void @jrg_panic(ptr, i64) cold nounwind noreturn", "jrg_panic");
        if !self.fn_bertag.iter().any(|f| f.n == n) {
            self.fn_bertag.push(FnBertag { n, terpancar: 0, ada: Vec::new(), gagal: false });
        }
        let (w, p) = self.bagian_buram(v);
        let slot = self.alloca_typed("fnbt.", &ft);
        let sama = self.fresh("fnbt.");
        self.emit(format!("{} = icmp eq i32 {}, {}", sama, w, kata));
        let (langsung, lain, akhir) = (self.fresh_label("fnbt.sama."), self.fresh_label("fnbt.lain."), self.fresh_label("fnbt.end."));
        self.terminate(format!("br i1 {}, label %{}, label %{}", sama, langsung, lain));
        self.start_block(langsung);
        let f = self.fresh("fnbt.");
        self.emit(format!("{} = load %JrgFn, ptr {}", f, p));
        self.emit(format!("store %JrgFn {}, ptr {}", f, slot));
        self.terminate(format!("br label %{}", akhir));
        self.start_block(lain);
        let (k, a, b) = (self.fresh("fnbt."), self.fresh("fnbt."), self.fresh("fnbt."));
        self.emit(format!("{} = call ptr @md.fn.{}(%JrgAny {})", k, n, v.text));
        self.emit(format!("{} = insertvalue %JrgFn undef, ptr {}, 0", a, k));
        self.emit(format!("{} = insertvalue %JrgFn {}, ptr {}, 1", b, a, p));
        self.emit(format!("store %JrgFn {}, ptr {}", b, slot));
        self.terminate(format!("br label %{}", akhir));
        self.start_block(akhir);
        self.load_place(&slot, &ft)
    }

    /// `(p.f)(x)`, `l[0](x)` atas nilai bertag: argumennya dievaluasi dulu, baru isinya diperiksa, seperti acuan.
    pub(crate) fn panggil_fungsi_bertag(&mut self, f: &Val, args: &[Expr], span: Span) -> Result<Val, String> {
        let mut isi = Vec::with_capacity(args.len());
        for a in args {
            let v = self.codegen_expr(a, None)?;
            let v = self.coerce(&v, &JrgType::Any);
            isi.push(self.ambil_milik(a, v)?);
        }
        let lama = self.masuk_span(span);
        let f = self.buka_fungsi_bertag(f, args.len());
        let (kode, env, r) = (self.fresh("fnk."), self.fresh("fne."), self.fresh("fnr."));
        self.emit(format!("{} = extractvalue %JrgFn {}, 0", kode, f.text));
        self.emit(format!("{} = extractvalue %JrgFn {}, 1", env, f.text));
        self.jaga_fn_nil(&kode);
        let pakai: Vec<String> = std::iter::once(format!("ptr {}", env))
            .chain(isi.iter().map(|v| format!("%JrgAny {}", v.text))).collect();
        self.emit(format!("{} = call %JrgAny {}({})", r, kode, pakai.join(", ")));
        self.pulih_span(lama);
        Ok(Val { text: r, ty: JrgType::Any })
    }

    pub(crate) fn ada_fn_bertag_tertunda(&self) -> bool {
        self.fn_bertag.iter().any(|f| !f.gagal || f.terpancar < self.tipe_buram.len())
    }

    /// Satu langkah pekerjaan: fungsi gagalnya, atau adaptor untuk satu tipe buram lagi.
    pub(crate) fn pancarkan_fn_bertag(&mut self) {
        let Some(k) = self.fn_bertag.iter().position(|f| !f.gagal || f.terpancar < self.tipe_buram.len()) else { return };
        let n = self.fn_bertag[k].n;
        if !self.fn_bertag[k].gagal {
            self.fn_bertag[k].gagal = true;
            self.mulai_fungsi_kosong(JrgType::Any);
            let kotak = Val { text: "%k".to_string(), ty: JrgType::Any };
            let lama = std::mem::replace(&mut self.warisi_situs, true);
            self.panik_tipe_any(&kotak, crate::interpreter::pesan_bukan_fungsi);
            self.warisi_situs = lama;
            let badan = self.take_function_body();
            self.tambah_definisi(format!("define internal void @md.fn.{}.gagal(%JrgAny %k) cold {{\n{}}}\n", n, badan));
            self.selesai_fungsi_kosong();
            return;
        }
        let no = self.fn_bertag[k].terpancar;
        self.fn_bertag[k].terpancar += 1;
        let (t, ke) = (self.tipe_buram[no].clone(), umum(n));
        if t == ke || !matches!(&t, JrgType::Fn(ps, _) if ps.len() == n) { return; }
        let nama = self.nama_adaptor(&t, &ke);
        self.adaptor_longgar.insert(nama.clone());
        self.fn_bertag[k].ada.push((no, nama));
    }

    /// `@md.fn.N(kotak)`: alamat adaptor menurut kata-tag. Fungsi beraritas lain gagal dengan kalimat acuan milik fungsi
    /// di balik nilainya (tabel deskriptor), dan yang bukan fungsi lewat `@md.fn.N.gagal`.
    pub(crate) fn definisi_fn_bertag(&mut self, desk: &[DeskFn]) -> String {
        let mut out = String::new();
        for f in self.fn_bertag.clone() {
            let n = f.n;
            let (mut kasus, mut badan) = (String::new(), String::new());
            for (no, t) in self.tipe_buram.iter().enumerate() {
                let JrgType::Fn(ps, _) = t else { continue };
                if ps.len() == n && !f.ada.iter().any(|(m, _)| *m == no) { continue; }
                let tujuan = f.ada.iter().find(|(m, _)| *m == no).map(|(_, a)| a);
                kasus.push_str(&format!(" i32 {}, label %{}", TAG_BURAM | ((no as i32 + 1) << 8),
                    if tujuan.is_some() { format!("b{}", no) } else { "aritas".to_string() }));
                if let Some(a) = tujuan {
                    badan.push_str(&format!("b{}:\n  ret ptr @{}\n", no, super::mangle::llvm_quoted_ident(a)));
                }
            }
            let mut baris: Vec<String> = desk.iter().map(|d| { let p = d.pesan_aritas(n); self.teks_konstan(&p) }).collect();
            baris.push(self.teks_konstan(&format!("fungsi di dalam nilai bertag ini dipanggil dengan {} argumen, padahal jumlah \
                parameternya lain", n)));
            out.push_str(&format!("@.mdfn.{} = private constant [{} x %JrgStr] [{}]\n", n, baris.len(), baris.join(", ")));
            out.push_str(&format!("define internal ptr @md.fn.{n}(%JrgAny %k) cold {{\nentry:\n  %w = extractvalue %JrgAny %k, 0\n  \
                switch i32 %w, label %lain [{kasus} ]\n{badan}aritas:\n  %p0 = extractvalue %JrgAny %k, 1, 0\n  \
                %p = inttoptr i64 %p0 to ptr\n  %f = load %JrgFn, ptr %p\n  %c = extractvalue %JrgFn %f, 0\n  \
                %e = extractvalue %JrgFn %f, 1\n  %i = call i32 @jrg_desk_id(ptr %c, ptr %e)\n  %asing = icmp slt i32 %i, 0\n  \
                %j = select i1 %asing, i32 {asing}, i32 %i\n  %q = getelementptr %JrgStr, ptr @.mdfn.{n}, i32 %j\n  \
                %m = load %JrgStr, ptr %q\n  %mp = extractvalue %JrgStr %m, 0\n  %ml = extractvalue %JrgStr %m, 1\n  \
                call void @jrg_panic(ptr %mp, i64 %ml)\n  unreachable\nlain:\n  call void @md.fn.{n}.gagal(%JrgAny %k)\n  \
                unreachable\n}}\n", n = n, kasus = kasus, badan = badan, asing = desk.len()));
        }
        out
    }
}
