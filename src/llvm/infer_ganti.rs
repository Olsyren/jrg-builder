// src/llvm/infer_ganti.rs — yang dibutuhkan penentu lokal berganti jenis: tipe sebuah konstruktor sebelum diturunkan,
// dan parameter mana yang boleh ikut berganti (`fn f(x) { x = Q {} .. }`, #1655).

use crate::parser::{EnumVariantKind, Expr, FnBody, FnDecl, FnParam, TypeExpr};
use super::codegen::Codegen;
use super::infer::{pola_nama, Lokal};
use super::sema::TypeSubst;
use super::types::JrgType;

/// Kunci di `Lokal` untuk parameter yang boleh berganti jenis.
pub(crate) const AWALAN_PARAM: &str = "$param_ganti:";

impl Codegen {
    /// Enum milik program, struct generik, dan closure: tipe yang tidak dijawab `tipe_ekspresi`. Cuma untuk membandingkan
    /// jenis: instans generiknya belum tentu sudah dibuat.
    pub(crate) fn tipe_konstruktor(&self, e: &Expr, lokal: &Lokal, subst: &TypeSubst) -> Option<JrgType> {
        let kunci = |n: &str| [n.to_string(), self.k(n)].into_iter().find(|n| self.tables.enums.contains_key(n));
        let tunggal = |v: &str, unit: bool| {
            if lokal.contains_key(v) { return None; }
            let mut p = self.enum_punya_varian(v, unit);
            if p.len() == 1 { p.pop() } else { None }
        };
        // `E::V`, `modul::E::V`, dan `modul::V` (#1772).
        let jalur = |s: &[String]| match s {
            [m, e, _] if self.unit_alias(m).is_some() => kunci(e),
            [e, v] => match self.enum_beralias(e, v) { c if c.len() == 1 => c.into_iter().next(), _ => kunci(e) },
            _ => None,
        };
        let (en, varian, isi): (String, &str, Vec<&Expr>) = match e {
            // `(0, [])`: larik kosong di dalam tuple ditulis dengan jenis isi yang belum tentu (`satukan_jenis`).
            Expr::Tuple { elems, .. } if !elems.is_empty() =>
                return elems.iter().map(|x| self.tipe_atau_kosong(x, lokal, subst)).collect::<Option<Vec<_>>>().map(JrgType::Tuple),
            Expr::Closure { params, .. } => return Some(JrgType::Fn(vec![JrgType::Any; params.len()], Box::new(JrgType::Any))),
            Expr::PathExpr { segments, .. } if segments.len() > 1 => (jalur(segments)?, segments.last()?, Vec::new()),
            // `o = o.unwrap_or(3)`: isinya. Method Option/Result lain dijawab `tipe_ekspresi`.
            Expr::Method { obj, method, args, .. } if matches!(method.as_str(), "unwrap" | "unwrap_or" | "unwrap_or_else" | "expect") => {
                let Some(JrgType::Enum(n)) = self.tipe_ekspresi(obj, lokal, subst, "").or_else(|| self.tipe_konstruktor(obj, lokal, subst))
                    else { return None };
                if !n.starts_with("Option$") && !n.starts_with("Result$") { return None; }
                let l = self.types.enums.get(&n)?;
                let isi = l.variant("Some").or_else(|| l.variant("Ok"))?.payload.field_types().first().cloned()?;
                let ganti = args.first().filter(|_| method == "unwrap_or").and_then(|d| self.dengan_cadangan(&isi, d, lokal, subst, ""));
                return Some(ganti.unwrap_or(isi));
            }
            Expr::Call { func, args, .. } if !args.is_empty() && self.bawaan_rentang(func, lokal) =>
                return Some(JrgType::Slice(Box::new(JrgType::int_bawaan()))),
            Expr::Ident(v, _) => (tunggal(v, true)?, v, Vec::new()),
            Expr::Call { func, args, .. } => match &**func {
                Expr::PathExpr { segments, .. } if segments.len() > 1 => (jalur(segments)?, segments.last()?, args.iter().collect()),
                Expr::Ident(v, _) => (tunggal(v, false)?, v, args.iter().collect()),
                _ => return None,
            },
            Expr::Struct { ty: TypeExpr::Named(nt), fields, .. } => {
                let nilai = |f: &str| fields.iter().find(|x| x.name == f).map(|x| &x.value);
                if let Some(en) = nt.package.as_deref().and_then(kunci) {
                    let v = self.tables.enums.get(&en)?.variants.iter().find(|v| v.name == nt.name)?;
                    let EnumVariantKind::Struct(fs) = &v.kind else { return None };
                    let isi = fs.iter().map(|f| nilai(&f.name)).collect::<Option<Vec<_>>>()?;
                    (en, &nt.name, isi)
                } else {
                    let n = [nt.name.clone(), self.k(&nt.name)].into_iter().find(|n| self.param_struct(n).is_some())?;
                    let pasang: Vec<(TypeExpr, &Expr)> = self.tables.field_rata(&n).into_iter()
                        .filter_map(|(_, f)| nilai(&f.name).map(|v| (f.ty, v))).collect();
                    let params = self.param_struct(&n)?;
                    let args = self.argumen_dibuka(&n, &params, self.ikat_dari(&params, &pasang, lokal, subst)?);
                    return Some(JrgType::Struct(super::generik::nama_instans(&n, &args)));
                }
            }
            _ => return None,
        };
        let v = self.tables.enums.get(&en)?.variants.iter().find(|v| v.name == varian)?;
        let Some(params) = self.param_enum(&en).filter(|p| !p.is_empty()) else { return Some(JrgType::Enum(en)) };
        let tys: Vec<TypeExpr> = match &v.kind {
            EnumVariantKind::Unit => Vec::new(),
            EnumVariantKind::Tuple(t) => t.clone(),
            EnumVariantKind::Struct(fs) => fs.iter().map(|f| f.ty.clone()).collect(),
        };
        let args = self.ikat_dari(&params, &tys.into_iter().zip(isi).collect::<Vec<_>>(), lokal, subst)?;
        Some(JrgType::Enum(super::generik::nama_instans(&en, &args)))
    }

    fn bawaan_rentang(&self, func: &Expr, lokal: &Lokal) -> bool {
        match func {
            Expr::PathExpr { segments, .. } => segments.len() == 2 && segments[0].is_empty()
                && matches!(segments[1].as_str(), "range" | "range_inclusive"),
            Expr::Ident(n, _) => matches!(n.as_str(), "range" | "range_inclusive") && !lokal.contains_key(n)
                && !self.tables.functions.contains_key(&self.k(n)),
            _ => false,
        }
    }

    /// Argumen tipe dari pasangan (tipe tertulis, nilainya); `None` kalau ada yang tidak terikat.
    fn ikat_dari(&self, params: &[String], pasang: &[(TypeExpr, &Expr)], lokal: &Lokal, subst: &TypeSubst) -> Option<Vec<JrgType>> {
        let mut ikat = TypeSubst::new();
        for (te, e) in pasang {
            if let Some(t) = self.tipe_ekspresi(e, lokal, subst, "").or_else(|| self.tipe_konstruktor(e, lokal, subst)) {
                self.satukan(te, &t, params, &mut ikat);
            }
        }
        params.iter().map(|p| ikat.get(p).map(super::generik::argumen_simpulan)).collect()
    }

    /// Parameter tanpa anotasi, atau beranotasi struct/enum (anotasi tidak ditegakkan mesin lain), yang ditugasi di badannya.
    pub(crate) fn param_boleh_ganti(&self, decl: &FnDecl, dikenal: &Lokal) -> Vec<String> {
        let calon = decl.params.iter().filter_map(|p| pola_nama(&p.pattern).filter(|n| Self::param_bebas(p, dikenal.get(n)))).collect();
        param_ditulis(calon, &decl.body)
    }

    /// Tipe simpulan `tipe_konstruktor` yang boleh dipakai sebagai tipe tempat: instans generiknya sudah dibuat, dan bukan
    /// fungsi (parameternya cuma perkiraan).
    pub(crate) fn sudah_ada(&self, t: &JrgType) -> bool {
        match t {
            JrgType::Fn(..) => false,
            JrgType::Enum(n) => self.types.enums.contains_key(n),
            JrgType::Struct(n) => self.types.structs.contains_key(n),
            JrgType::Array(e, _) | JrgType::Slice(e) | JrgType::Dict(e) => self.sudah_ada(e),
            JrgType::Tuple(ts) => ts.iter().all(|t| self.sudah_ada(t)),
            _ => true,
        }
    }

    /// Tipe `e`, dengan `[]` telanjang terbaca seperti yang diturunkan: larik nol elemen.
    pub(crate) fn tipe_atau_kosong(&self, e: &Expr, lokal: &Lokal, subst: &TypeSubst) -> Option<JrgType> {
        if matches!(e, Expr::Array { elems, .. } if elems.is_empty()) { return Some(JrgType::Array(Box::new(JrgType::int_bawaan()), 0)); }
        self.tipe_ekspresi(e, lokal, subst, "").or_else(|| self.tipe_konstruktor(e, lokal, subst))
    }

    /// `subst` ditambah tipe default parameter yang tidak diberi argumen (`arity` ke atas), sebagai `$paramN` biasa.
    pub(crate) fn subst_dgn_default(&self, decl: &FnDecl, subst: &TypeSubst, arity: usize) -> TypeSubst {
        let mut s = subst.clone();
        if decl.params.len() <= arity { return s; }
        let mut lokal = Lokal::new();
        for (i, p) in decl.params.iter().enumerate() {
            let kunci = format!("$param{}", i);
            let bawaan = p.default.as_ref().filter(|_| i >= arity && matches!(p.ty, TypeExpr::Inferred));
            let t = self.tipe_dari_anotasi(&p.ty, &s).or_else(|| s.get(&kunci).cloned()).or_else(|| {
                let t = bawaan.and_then(|d| self.tipe_atau_kosong(d, &lokal, &s))?;
                s.insert(kunci.clone(), t.clone());
                Some(t)
            });
            if let (Some(t), Some(n)) = (t, pola_nama(&p.pattern)) { lokal.insert(n, t); }
        }
        s
    }

    pub(crate) fn param_bebas(p: &FnParam, t: Option<&JrgType>) -> bool {
        matches!(p.ty, TypeExpr::Inferred) || matches!(t, Some(JrgType::Struct(_) | JrgType::Enum(_)))
    }
}

/// Dari `calon`, yang ditulisi badannya (atau ditangkap closure penulis).
pub(crate) fn param_ditulis(calon: Vec<String>, body: &FnBody) -> Vec<String> {
    if !matches!(body, FnBody::Block(_)) { return Vec::new(); }
    let calon: Vec<String> = calon.into_iter().filter(|n| n != "self").collect();
    let dibaca = crate::interpreter::capture::cuma_dibaca(body, &calon.iter().map(String::as_str).collect::<Vec<_>>());
    calon.iter().zip(dibaca).filter(|(_, d)| !d).map(|(n, _)| n.clone()).collect()
}
