// Lokal yang berganti jenis ditandai `infer_bentrok.rs` dari bentuk AST-nya. Yang jenis nilainya baru diketahui saat
// diturunkan dicatat di sini, lalu seluruh program diturunkan ulang dengan tempat yang sudah bertag (#1692).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use crate::lexer::Span;
use crate::parser::{Expr, LitKind};

use super::codegen::Codegen;
use super::codegen_any::{ganti_jenis_bebas, luruh, satukan_jenis};
use super::types::JrgType;

/// Tiap tempat cuma bisa naik sekali atau dua kali sebelum `Any`, jadi ini cuma pagar.
const PUTARAN_MAKS: usize = 12;

#[derive(Clone)]
enum Instans { Opsi(JrgType), Hasil(JrgType, JrgType), Struktur(String, Vec<JrgType>), Enum(String, Vec<JrgType>) }

struct Catatan { berkas: u32, lo: u32, jenis: JrgType }

thread_local! {
    static LOKAL: RefCell<HashMap<String, Vec<Catatan>>> = RefCell::new(HashMap::new());
    static MODUL: RefCell<HashMap<String, JrgType>> = RefCell::new(HashMap::new());
    /// Akumulator `reduce`/`fold`, dikenali dari letak panggilannya (#1693).
    static SITUS: RefCell<HashMap<(u32, u32, u32), JrgType>> = RefCell::new(HashMap::new());
    /// Hasil fungsi tanpa anotasi, menurut nama simbolnya (#1767).
    static HASIL: RefCell<HashMap<String, JrgType>> = RefCell::new(HashMap::new());
    /// Instans generik putaran lalu, didaftarkan di awal putaran ini (#1725).
    static INSTANS: RefCell<Vec<Instans>> = const { RefCell::new(Vec::new()) };
    static BARU: Cell<bool> = const { Cell::new(false) };
}

/// Jalankan penurunan sampai tidak ada tempat baru yang ketahuan berganti jenis.
pub(crate) fn dengan_ulang(mut turunkan: impl FnMut() -> Result<String, Vec<String>>) -> Result<String, Vec<String>> {
    LOKAL.with(|t| t.borrow_mut().clear());
    MODUL.with(|t| t.borrow_mut().clear());
    SITUS.with(|t| t.borrow_mut().clear());
    HASIL.with(|t| t.borrow_mut().clear());
    INSTANS.with(|t| t.borrow_mut().clear());
    let mut simpanan: Option<Result<String, Vec<String>>> = None;
    for _ in 0..PUTARAN_MAKS {
        BARU.with(|b| b.set(false));
        let kini = turunkan();
        if let (Err(e), true) = (&kini, std::env::var_os("JRGC_LOG_ULANG").is_some()) { eprintln!("jrgc ulang: {}", e.join("\njrgc ulang: ")); }
        // Yang jadi menang atas yang ditolak; dua-duanya ditolak: yang galatnya lebih sedikit, lalu yang pertama.
        simpanan = Some(match (simpanan.take(), kini) {
            (_, Ok(ir)) => Ok(ir),
            (Some(Ok(ir)), Err(_)) => Ok(ir),
            (Some(Err(lama)), Err(baru)) => Err(if baru.len() < lama.len() { baru } else { lama }),
            (None, Err(e)) => Err(e),
        });
        if !BARU.with(|b| b.get()) { break; }
    }
    simpanan.expect("sedikitnya satu putaran")
}

fn naikkan(lama: &JrgType, baru: &JrgType) -> JrgType {
    let t = satukan_jenis(lama, baru);
    if t == *lama { JrgType::Any } else { t }
}

fn catat_lokal(nama: &str, span: Span, jenis: JrgType) {
    LOKAL.with(|t| {
        let mut t = t.borrow_mut();
        let daftar = t.entry(nama.to_string()).or_default();
        match daftar.iter_mut().find(|c| c.berkas == span.file_id && c.lo == span.lo.0) {
            Some(c) if c.jenis == JrgType::Any => return,
            Some(c) => c.jenis = naikkan(&c.jenis, &jenis),
            None => daftar.push(Catatan { berkas: span.file_id, lo: span.lo.0, jenis }),
        }
        BARU.with(|b| b.set(true));
    });
}

fn catat_kunci<K: std::hash::Hash + Eq>(t: &mut HashMap<K, JrgType>, kunci: K, jenis: JrgType) {
    let baru = match t.get(&kunci) {
        Some(JrgType::Any) => return,
        Some(lama) => naikkan(lama, &jenis),
        None => jenis,
    };
    t.insert(kunci, baru);
    BARU.with(|b| b.set(true));
}

fn catat_modul(nama: &str, jenis: JrgType) { MODUL.with(|t| catat_kunci(&mut t.borrow_mut(), nama.to_string(), jenis)); }

pub(crate) fn jenis_hasil(simbol: &str) -> Option<JrgType> { HASIL.with(|t| t.borrow().get(simbol).cloned()) }

pub(crate) fn jenis_situs(s: Span) -> Option<JrgType> {
    SITUS.with(|t| t.borrow().get(&(s.file_id, s.lo.0, s.hi.0)).cloned())
}

/// Jenis hasil `if`/ternary/`match` yang di putaran lalu ketahuan lain dari petunjuk tempatnya (#1728).
pub(crate) fn jenis_ekspr_cabang(e: &Expr) -> Option<JrgType> {
    match e {
        Expr::Ternary { span, .. } | Expr::Match { span, .. } => jenis_situs(*span),
        Expr::If(s) => jenis_situs(s.span),
        _ => None,
    }
}

/// Nama yang penugasannya berada di dalam blok ini (juga lewat closure di dalamnya) beserta jenis tempatnya.
pub(crate) fn di_blok(blok: Span) -> Vec<(String, JrgType)> {
    LOKAL.with(|t| {
        let mut hasil: Vec<(String, JrgType)> = t.borrow().iter().filter_map(|(n, daftar)| {
            daftar.iter().filter(|c| c.berkas == blok.file_id && c.lo >= blok.lo.0 && c.lo < blok.hi.0)
                .map(|c| c.jenis.clone()).reduce(|a, b| if a == b { a } else { satukan_jenis(&a, &b) })
                .map(|j| (n.clone(), j))
        }).collect();
        hasil.sort_by(|a, b| a.0.cmp(&b.0));
        hasil
    })
}

pub(crate) fn tercatat(nama: &str) -> bool { LOKAL.with(|t| t.borrow().contains_key(nama)) }

pub(crate) fn jenis_modul(nama: &str) -> Option<JrgType> { MODUL.with(|t| t.borrow().get(nama).cloned()) }

/// Apakah menyimpan `baru` di tempat bertipe `lama` mengganti jenis nilainya (atau baru bisa diputuskan saat jalan)?
pub(crate) fn berganti(lama: &JrgType, baru: &JrgType) -> bool {
    use JrgType as T;
    match (lama, baru) {
        _ if lama == baru => false,
        (T::Fn(..), T::Fn(..)) => satukan_jenis(lama, baru) != *lama,
        (T::Any, _) | (_, T::Array(_, 0)) => false,
        (_, T::Any) => true,
        // Panjang larik bagian dari tempatnya, bukan dari jenisnya: `[1, 2]` yang menerima `[x]` jadi larik yang bisa tumbuh (#1723).
        (T::Array(_, n), T::Array(_, m)) if n != m => true,
        (T::Array(a, _), T::Array(b, _)) if matches!((&**a, &**b), (T::Array(..), T::Array(..))) => berganti(a, b),
        (T::Array(..), T::Slice(_)) => true,
        (T::Array(a, _) | T::Slice(a), T::Array(b, _) | T::Slice(b)) => berganti(&luruh(a), &luruh(b)),
        (T::Dict(a), T::Dict(b)) => **b != T::Nil && berganti(a, b),
        (T::Tuple(a), T::Tuple(b)) if a.len() == b.len() => a.iter().zip(b).any(|(a, b)| berganti(a, b)),
        _ => ganti_jenis_bebas(lama, baru),
    }
}

/// Nilai yang dibaca dari dalam wadah: jenisnya milik wadahnya, bukan milik tempat yang menerimanya.
pub(crate) fn dibaca(e: &Expr) -> bool { matches!(e, Expr::Index { .. } | Expr::Field { .. }) }

/// Tipe akar sesudah tempat di ujung `jalur` menerima `baru`. `None` kalau jalurnya lewat field struct: jenisnya milik
/// deklarasinya.
fn akar_baru(akar: &JrgType, jalur: &[&Expr], baru: &JrgType) -> Option<JrgType> {
    use JrgType as T;
    let Some((langkah, sisa)) = jalur.split_first() else { return Some(naikkan(akar, baru)) };
    Some(match (akar, langkah) {
        (T::Any, _) => return None,
        (T::Struct(_), _) => return None,
        (T::Array(e, _) | T::Slice(e), Expr::Index { .. }) => T::Slice(Box::new(akar_baru(&luruh(e), sisa, baru)?)),
        (T::Dict(v), _) => T::Dict(Box::new(akar_baru(v, sisa, baru)?)),
        (T::DictCampur(_), _) => T::Dict(Box::new(T::Any)),
        (T::Tuple(ts), _) => {
            let ke = match langkah {
                Expr::Field { field, .. } => field.parse::<usize>().ok(),
                Expr::Index { idx, .. } => match &**idx { Expr::Literal(LitKind::Int(n, _), _) => usize::try_from(*n).ok(), _ => None },
                _ => None,
            };
            match ke {
                Some(k) if k < ts.len() => {
                    let mut ts = ts.clone();
                    ts[k] = akar_baru(&ts[k], sisa, baru)?;
                    T::Tuple(ts)
                }
                _ => T::Any,
            }
        }
        _ => T::Any,
    })
}

impl Codegen {
    /// Badan lapis dipakai bersama semua pemanggilnya, jadi satu pemanggil tidak boleh membuat lokalnya bertag bagi semua.
    fn di_lapis(&self, s: Span) -> bool {
        self.unit_lapis.and_then(|u| self.unit_berkas.get(u)).is_some_and(|b| *b == s.file_id)
    }

    /// Catat kalau sasaran `t` (bertipe `lama`) menerima nilai berjenis lain.
    pub(crate) fn catat_bila_ganti(&mut self, t: &Expr, span: Span, lama: &JrgType, baru: &JrgType) {
        if !self.mode_duga && (berganti(lama, baru) || self.instans_melebar(lama, baru)) { self.catat_ganti(t, span, baru); }
    }

    /// Akumulator `reduce`/`fold` di `s` (bertipe `lama`) menerima hasil closure berjenis lain.
    pub(crate) fn catat_situs(&mut self, s: Span, lama: &JrgType, baru: &JrgType) {
        if self.mode_duga || self.di_lapis(s) || !(berganti(lama, baru) || self.instans_melebar(lama, baru)) { return; }
        SITUS.with(|t| catat_kunci(&mut t.borrow_mut(), (s.file_id, s.lo.0, s.hi.0), naikkan(lama, baru)));
    }

    /// Nilai yang dikembalikan fungsi tanpa anotasi berjenis lain dari dugaan hasilnya: penyimpul cuma melihat `return` lain
    /// yang terbaca (`return t` dari pola `match` tidak). Hasilnya dilebarkan di putaran berikut (#1767).
    pub(crate) fn catat_hasil(&mut self, lama: &JrgType, baru: &JrgType) {
        let Some(simbol) = self.hasil_diduga.clone().filter(|_| !self.mode_duga) else { return };
        let t = if *baru == JrgType::Unit && !matches!(lama, JrgType::Unit | JrgType::Any) { JrgType::Any }
            else if !(berganti(lama, baru) || self.instans_melebar(lama, baru) || super::generik::beda_instans(lama, baru)) { return }
            else { match self.satukan_tempat(lama, baru) { t if t == *lama => JrgType::Any, t => t } };
        HASIL.with(|m| catat_kunci(&mut m.borrow_mut(), simbol, t));
    }

    /// Cabang `if`/ternary/`match` di `s` berjenis lain dari tempat hasilnya: di putaran berikut tempat itu memuat keduanya.
    /// Dulu ditolak, dan `f32` di tempat berpetunjuk `float` dilebarkan diam-diam (#1728).
    pub(crate) fn catat_cabang(&mut self, s: Span, tempat: &JrgType, v: &JrgType) {
        // Rentang kosong: cabang buatan penurun, bukan yang ditulis pemakai.
        if s.lo == s.hi || matches!(tempat, JrgType::Unit | JrgType::Never) || matches!(v, JrgType::Unit | JrgType::Never) { return; }
        self.catat_situs(s, tempat, v);
    }

    /// `Option<int>` menerima `Option<any>` (`v = arr::get([0.5, 2], 0)`): isinya baru diketahui saat jalan, jadi tempatnya bertag.
    /// Dulu isinya dipaksa ke `int` dan program berhenti (#1723).
    fn instans_melebar(&self, lama: &JrgType, baru: &JrgType) -> bool {
        use JrgType as T;
        let muatan = |n: &str| -> Vec<JrgType> {
            self.types.enums.get(n).map(|e| e.variants.iter().flat_map(|v| v.payload.field_types()).collect()).unwrap_or_default()
        };
        match (lama, baru) {
            (T::Enum(a), T::Enum(b)) if a != b && super::generik::dasar(a) == super::generik::dasar(b) =>
                muatan(a).iter().zip(&muatan(b)).any(|(x, y)| *x != T::Any && *y == T::Any),
            (T::Array(a, _) | T::Slice(a), T::Array(b, _) | T::Slice(b)) => self.instans_melebar(a, b),
            _ => false,
        }
    }

    /// Penugasan yang ditolak saat diturunkan: tempatnya dicoba bertag di putaran berikutnya.
    pub(crate) fn catat_ditolak(&mut self, sasaran: &[Expr], span: Span) {
        // Selama menebak hasil fungsi tandanya tidak disentuh: dulu penurunan sungguhannya mengira sudah dicatat (#1740).
        if self.mode_duga || BARU.with(|b| b.get()) { return; }
        for t in sasaran { self.catat_ganti(t, span, &JrgType::Any); }
    }

    fn catat_ganti(&mut self, t: &Expr, span: Span, baru: &JrgType) {
        if self.di_lapis(span) { return; }
        let (mut jalur, mut kini) = (Vec::new(), t);
        while let Expr::Index { obj, .. } | Expr::Field { obj, .. } = kini { jalur.push(kini); kini = obj; }
        let Expr::Ident(nama, _) = kini else { return };
        if nama == "_" || nama == "self" { return; }
        jalur.reverse();
        if let Some((ptr, ty)) = self.lookup_local(nama) {
            if self.slot_beranotasi.contains(&ptr) { return; }
            let Some(t) = akar_baru(&ty, &jalur, baru) else { return };
            match self.slot_lipat.get(&ptr) {
                Some(s) => SITUS.with(|m| catat_kunci(&mut m.borrow_mut(), (s.file_id, s.lo.0, s.hi.0), t)),
                None => catat_lokal(nama, span, t),
            }
        } else if let Some((_, ty)) = self.var_global.get(&self.k(nama)).cloned() {
            if let Some(t) = akar_baru(&ty, &jalur, baru) { catat_modul(&self.k(nama), t); }
        }
    }

    pub(crate) fn tanam_instans(&mut self) {
        for i in INSTANS.with(|t| t.borrow().clone()) {
            match i {
                Instans::Opsi(t) => { self.instantiate_option(&t); }
                Instans::Hasil(t, e) => { self.instantiate_result(&t, &e); }
                Instans::Struktur(d, a) => { let _ = self.instantiate_struct(&d, &a); }
                Instans::Enum(d, a) => { let _ = self.instantiate_enum(&d, &a); }
            }
        }
        self.perbesar_enum_layouts();
        super::types::ambil_hilang();
    }

    /// Ukuran sebuah instans sempat ditanyakan sebelum ia terdaftar (`fold([], |a, x| a + [Some(x)])`): IR putaran ini memuat
    /// ukuran karangan, jadi program diturunkan ulang dengan semua instansnya sudah dikenal. Dulu isinya salah diam-diam (#1725).
    pub(crate) fn catat_instans(&self) {
        let basi = |n: &String| self.types.enums.contains_key(n) && self.types.sizeof(&JrgType::Enum(n.clone())) != 4
            || self.types.structs.contains_key(n) && self.types.sizeof(&JrgType::Struct(n.clone())) != 0;
        if !super::types::ambil_hilang().iter().any(basi) { return; }
        let mut semua: Vec<(&String, Instans)> = self.option_args.iter().map(|(n, t)| (n, Instans::Opsi(t.clone())))
            .chain(self.result_args.iter().map(|(n, (t, e))| (n, Instans::Hasil(t.clone(), e.clone()))))
            .chain(self.struct_instans.iter().map(|(n, (d, a))| (n, Instans::Struktur(d.clone(), a.clone()))))
            .chain(self.enum_instans.iter().map(|(n, (d, a))| (n, Instans::Enum(d.clone(), a.clone())))).collect();
        semua.sort_by(|a, b| a.0.cmp(b.0));
        INSTANS.with(|t| *t.borrow_mut() = semua.into_iter().map(|(_, i)| i).collect());
        BARU.with(|b| b.set(true));
    }

    /// Petunjuk tipe untuk `r` di `t = t + r`: jenis tempatnya, kecuali `r` literal larik yang isinya jenis lain dan tempatnya
    /// boleh berganti. Dulu isinya dipaksa ke jenis tempatnya sebelum pergantiannya sempat dicatat (#1721).
    pub(crate) fn petunjuk_tambah(&mut self, t: &Expr, ty: &JrgType, r: &Expr) -> Option<JrgType> {
        if !matches!(r, Expr::Array { .. }) { return Some(ty.clone()); }
        if self.mode_duga || !self.boleh_ganti(t) { return Some(ty.clone()); }
        if self.petunjuk_lain_jenis(&crate::parser::BinaryOp::Add, r, ty) { return None; }
        self.petunjuk_lunak = true;
        Some(ty.clone())
    }

    /// Petunjuk untuk elemen tunggal yang didorong ke `t`: `t[1]` dan `p.x` dibaca apa adanya, pergantiannya dicatat sesudahnya.
    pub(crate) fn petunjuk_dorong(&self, t: &Expr, elem: &JrgType, e: &Expr) -> Option<JrgType> {
        (self.mode_duga || !dibaca(e) || !self.boleh_ganti(t)).then(|| elem.clone())
    }

    pub(crate) fn boleh_ganti(&self, t: &Expr) -> bool {
        let (mut jalur, mut kini) = (Vec::new(), t);
        while let Expr::Index { obj, .. } | Expr::Field { obj, .. } = kini { jalur.push(kini); kini = obj; }
        let Expr::Ident(nama, _) = kini else { return false };
        if nama == "_" || nama == "self" { return false; }
        jalur.reverse();
        match self.lookup_local(nama) {
            Some((ptr, ty)) => !self.slot_beranotasi.contains(&ptr) && akar_baru(&ty, &jalur, &JrgType::Any).is_some(),
            None => self.var_global.get(&self.k(nama)).is_some_and(|(_, ty)| akar_baru(ty, &jalur, &JrgType::Any).is_some()),
        }
    }

    /// Nama dari pola, `for` atau `:=` yang ketahuan berganti jenis: badannya memakai lokal baru yang bertag.
    pub(crate) fn naikkan_ganti(&mut self, nama: &str) {
        if !tercatat(nama) { return; }
        let Some((slot, ty)) = self.lookup_local(nama) else { return };
        let pas = self.lokal_tumbuh.get(nama).is_some_and(|t| *t == JrgType::Any || satukan_jenis(&ty, t) == *t);
        if pas { self.param_jadi_lokal(nama, &slot, &ty); }
    }
}
