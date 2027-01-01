// src/llvm/codegen_pola_bertag.rs — pola struct (`P { a }`, `E::V { z }`) atas nilai bertag: tipe polanya diuji dari
// kata-tag, lalu field-nya diikat bertipe. Struct generik dan struct lebih diuji lewat namanya, field-nya bertag (#1657).

use crate::parser::{EnumVariantKind, FieldPat, NamedType, Pattern, TypeExpr};
use super::codegen::Codegen;
use super::codegen_any::TAG_BURAM;
use super::types::JrgType;

/// Yang diuji sebuah pola ber-`{ }`: satu tipe, atau semua struct bernama itu (instans generik, struct lebih).
pub(crate) enum SasaranPola { Tipe(JrgType), Umum(String) }

fn bernama(n: &str, asal: &NamedType) -> TypeExpr {
    TypeExpr::Named(NamedType { package: None, modul: asal.modul.clone(), name: n.to_string(), args: Vec::new(), span: asal.span })
}

impl Codegen {
    pub(crate) fn sasaran_pola(&self, pty: &TypeExpr) -> Option<SasaranPola> {
        let TypeExpr::Named(nt) = pty else { return None };
        let baca = |n: &str| self.tipe_dari_anotasi(&bernama(n, nt), &self.cur_fn_generics);
        let enum_tunggal = |n: &str| baca(n).filter(|t| matches!(t, JrgType::Enum(_))).map(SasaranPola::Tipe);
        if let Some(p) = &nt.package {
            if let Some(s) = enum_tunggal(p) { return Some(s); }
        }
        let nama = match (nt.name.as_str(), &self.cur_self_ty) { ("Self", Some(s)) => s.clone(), (n, _) => n.to_string() };
        if let Some(n) = [nama.clone(), self.k(&nama)].into_iter().find(|n| self.param_struct(n).is_some()) {
            return Some(SasaranPola::Umum(n));
        }
        if let Some(JrgType::Struct(n)) = baca(&nama) {
            let lebih = self.types.structs.contains_key(&super::codegen_gabung::nama_lebih(&n)) || super::induk::pola_umum(&n);
            return Some(if lebih { SasaranPola::Umum(n) } else { SasaranPola::Tipe(JrgType::Struct(n)) });
        }
        // Varian ber-field yang ditulis telanjang: pemiliknya satu di berkasnya (`cek_ganda`).
        let mut pemilik = self.tables.enums.iter().filter(|(n, e)| self.enum_berkas_ini(n) && e.variants.iter()
            .any(|v| v.name == nt.name && matches!(v.kind, EnumVariantKind::Struct(_)))).map(|(n, _)| n.clone());
        match (pemilik.next(), pemilik.next()) { (Some(e), None) => enum_tunggal(&e), _ => None }
    }

    pub(crate) fn pola_struct_bertag(&mut self, pat: &Pattern, pty: &TypeExpr, fields: &[FieldPat], place: &str,
                                     on_fail: &str) -> Result<(), String> {
        if let TypeExpr::Named(nt) = pty {
            // Varian enum generik: isinya diubah ke `F<any, ..>` saat jalan.
            let struct_ada = self.tables.structs.contains_key(&nt.name) || self.tables.structs.contains_key(&self.k(&nt.name));
            if nt.package.is_some() || !struct_ada {
                if let Some((sasaran, sym)) = self.keluarga_pola(pty, &nt.name) {
                    let t = self.buka_keluarga(&sym, &sasaran, place, on_fail);
                    return self.test_pattern(pat, &t, &sasaran, on_fail);
                }
            }
        }
        match self.sasaran_pola(pty) {
            Some(SasaranPola::Tipe(t)) => {
                if let JrgType::Struct(n) = &t { self.pola_ketik.insert(n.clone()); }
                let p = self.buka_buram_pola(&t, place, on_fail);
                self.test_pattern(pat, &p, &t, on_fail)
            }
            Some(SasaranPola::Umum(n)) => self.pola_struct_umum(&n, fields, place, on_fail),
            None => Err(format!("pola struct `{{ .. }}` tidak cocok dengan tipe `{}`", JrgType::Any.display_name())),
        }
    }

    fn pola_struct_umum(&mut self, n: &str, fields: &[FieldPat], place: &str, on_fail: &str) -> Result<(), String> {
        let mut ada: Vec<String> = self.tables.field_rata(n).into_iter().map(|(_, f)| f.name).collect();
        ada.sort();
        let no = self.pola_nama.iter().position(|x| x == n).unwrap_or_else(|| {
            self.pola_nama.push(n.to_string());
            self.pola_nama.len() - 1
        });
        self.pakai_buram = true;
        let v = self.load_place(place, &JrgType::Any);
        let (kata, cocok) = (self.fresh("ps."), self.fresh("ps."));
        self.emit(format!("{} = extractvalue %JrgAny {}, 0", kata, v.text));
        self.emit(format!("{} = call i1 @md.ps.{}(i32 {})", cocok, no, kata));
        self.branch_or_fail(cocok, on_fail);
        for fp in fields {
            if !ada.contains(&fp.name) {
                let saran = crate::diag::saran_nama_terdekat(&fp.name, ada.iter().map(|x| x.as_str()));
                return Err(crate::interpreter::galat_index::field_pola_tak_ada(n, &fp.name, &ada, saran.as_deref()));
            }
            // Pola membaca field privat juga, seperti pola bertipe.
            let ruang = self.cur_self_ty.replace(n.to_string());
            let x = self.baca_field_bertag(&v, &fp.name);
            self.cur_self_ty = ruang;
            let p = self.spill_to_place(&x);
            self.test_pattern(&fp.pat, &p, &JrgType::Any, on_fail)?;
        }
        Ok(())
    }

    /// `@md.ps.J(kata)`: apakah isi kotaknya struct bernama itu, instans atau bentuk lebihnya termasuk.
    pub(crate) fn definisi_pola_nama(&self) -> String {
        let mut out = String::new();
        for (j, n) in self.pola_nama.iter().enumerate() {
            let kasus: String = self.tipe_buram.iter().enumerate()
                .filter(|(_, t)| matches!(t, JrgType::Struct(s) if super::generik::dasar(s) == n)
                    || self.asal_lebih(t).as_deref() == Some(n.as_str()))
                .map(|(no, _)| format!(" i32 {}, label %ya", TAG_BURAM | ((no as i32 + 1) << 8))).collect();
            out.push_str(&format!("define internal i1 @md.ps.{}(i32 %w) nounwind {{\nentry:\n  switch i32 %w, label %tidak [{} ]\n\
                ya:\n  ret i1 true\ntidak:\n  ret i1 false\n}}\n", j, kasus));
        }
        out
    }
}
