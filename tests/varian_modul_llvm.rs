// Varian enum yang ditulis telanjang cuma berarti varian milik berkasnya sendiri (#1770), di tiga mesin.

fn jalan(dir: &std::path::Path, berkas: &str, mode: &[&str]) -> (String, String) {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_jrgc")).arg(berkas).args(mode)
        .current_dir(dir).env("JRG_SOPAN", "1").env("JRG_BAHASA", "id").env("JRGC_BATAS_MEMORI", "2048").output().unwrap();
    (String::from_utf8_lossy(&o.stdout).trim().to_string(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// (nama modul, isinya, berkas utama, keluaran yang benar).
const PROGRAM: &[(&str, &str, &str, &str)] = &[
    ("isi", r#"package isi
enum Warna { Merah, Biru, Campur { a: int, b: int } }
const AWAL = Merah
pub var KINI = Biru
pub fn kini() { return KINI }
pub fn ganti() { KINI = Campur { a: 1, b: 2 } }
pub fn nama(w) { return match w { Merah => "merah", Biru => "biru", Campur { a, b } => "campur " + str(a + b) } }
pub fn awal() { return AWAL }
pub trait Bernama { fn n(self) { return nama(Merah) + "/" + str(self.nilai()) } fn nilai(self) }
pub fn peta(xs) { return xs.map(|x| match x { Merah => 1, Biru => 2, _ => 3 }) }
pub fn sama(w) { return w == Biru }
"#, r#"package main
import "isi"
enum Rasa { Merah, Biru, Asin(int) }
struct S { x: int }
impl isi::Bernama for S { fn nilai(self) { return match Merah { Merah => self.x, _ => 0 } } }
fn nama(r) { return match r { Merah => "pedas", Biru => "dingin", Asin(n) => "asin " + str(n) } }
fn main() { wok(nama(Merah), nama(Asin(2)), isi::nama(isi::awal()))
wok(isi::nama(isi::kini()))
isi::ganti()
wok(isi::nama(isi::kini()), isi::kini())
wok(S { x: 9 }.n())
wok(isi::peta([isi::Warna::Biru, isi::Warna::Merah]), isi::sama(isi::Warna::Biru), isi::sama(isi::awal()))
wok([Merah, Biru].map(|r| match r { Merah => "a", _ => "b" }))
wok(isi::Merah == isi::awal())
let K = 3
wok(K) }
"#,
     "pedas asin 2 merah\nbiru\ncampur 3 Warna::Campur(Campur {a: 1, b: 2})\nmerah/9\n[2, 1] true false\n[a, b]\ntrue\n3"),
    ("gen", r#"package gen
enum Pohon<T> { Kosong, Isi(T, int) }
pub fn buat(x) { return Isi(x, 1) }
pub fn kosong() { return Kosong }
pub fn baca(p) { return match p { Isi(x, n) => str(x) + ":" + str(n), Kosong => "-" } }
pub fn petakan(xs) { return xs.map(Isi2) }
fn Isi2(x) { return Isi(x, 2) }
"#, r#"package main
import "gen"
enum Kotak<T> { Kosong, Isi(T) }
fn baca(k) { return match k { Isi(x) => "utama " + str(x), Kosong => "utama -" } }
fn main() { wok(gen::baca(gen::buat("a")), gen::baca(gen::kosong()), baca(Isi(2.5)), baca(Kosong))
wok([1, 2].map(Isi))
wok(gen::petakan([1, 2]))
for _, p in gen::petakan([5]) { wok(gen::baca(p)) }
let campur = [Isi(1), "x", Kosong]
for _, c in campur { match c { Isi(n) => wok("isi", n), Kosong => wok("kosong"), _ => wok("lain", c) } } }
"#,
     "a:1 - utama 2.5 utama -\n[Kotak::Isi(1), Kotak::Isi(2)]\n[Pohon::Isi((1, 2)), Pohon::Isi((2, 2))]\n5:2\nisi 1\nlain x\nkosong"),
    ("ikat", r#"package ikat
enum W { M, H(int) }
pub fn a() { wok(match 5 { K => "ikat", _ => "lain" }) }
pub fn b() { let L = 7
wok(L) }
pub fn c() { let (x, K) = (2, 3)
wok(x, K) }
pub fn d(v) { match v { K => wok("ikat", K), _ => wok("lain") } }
pub fn e(v) { match v { M => wok("em"), H(n) => wok("ha", n) } }
pub fn f() { e(M)
e(H(3)) }
pub fn g() { let t = [1, "a"]
for _, v in t { match v { K => wok("ikat", K) } } }
pub fn h() { for K in 0..2 { wok(K) }
let f = |K| K + 1
wok(f(2)) }
"#, r#"package main
import "ikat"
enum E { K, L, N(int) }
fn main() { ikat::a()
ikat::b()
ikat::c()
ikat::d(4)
ikat::d("z")
ikat::d(E::K)
ikat::f()
ikat::g()
ikat::h()
match E::K { K => wok("K"), L => wok("L"), N(n) => wok(n) } }
"#,
     "ikat\n7\n2 3\nikat 4\nikat z\nikat E::K\nem\nha 3\nikat 1\nikat a\n0\n1\n3\nK"),
];

#[test]
fn varian_telanjang_milik_berkasnya_sendiri() {
    if std::process::Command::new("clang").arg("--version").output().is_err() { eprintln!("lewati: clang tidak ada"); return; }
    let dir = std::env::temp_dir().join(format!("jrg-varian-modul-{}", std::process::id()));
    let mut masalah = Vec::new();
    for (nama, modul, utama, harap) in PROGRAM {
        let d = dir.join(nama);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(format!("{nama}.jrg")), modul).unwrap();
        std::fs::write(d.join("utama.jrg"), utama).unwrap();
        // Interpreter: #1702 (cabang `bayu-w2`) belum digabung, jadi yang dibandingkan VM dan LLVM.
        for mode in [&["--vm"][..], &["--emit-llvm", "-O0"][..]] {
            let (o, e) = jalan(&d, "utama.jrg", mode);
            if o != *harap { masalah.push(format!("{nama} {mode:?}: {o:?}\n{e}")); }
        }
    }
    // Varian milik modul yang ditulis telanjang di luar modulnya ditolak, tidak mengikat diam-diam.
    std::fs::write(dir.join("a.jrg"), "package a\nenum A { X, Y(int) }\npub fn beri() { return X }\n").unwrap();
    for (badan, sebab) in [("match a::beri() { X => wok(1), _ => wok(2) }", "malah MENGIKAT"), ("let (b, X) = (1, 2)", "malah MENGIKAT"),
                           ("wok(X)", "milik modul `a`"), ("wok(Y(1))", "milik modul `a`"), ("let f = Y", "milik modul `a`")] {
        std::fs::write(dir.join("t.jrg"), format!("package main\nimport \"a\"\nfn main() {{ {badan} }}\n")).unwrap();
        for mode in [&["--vm"][..], &["--emit-llvm", "-O0"][..]] {
            let (_, e) = jalan(&dir, "t.jrg", mode);
            if !e.contains("itu varian `A::") || !e.contains(sebab) { masalah.push(format!("{badan} {mode:?}: {e}")); }
        }
    }
    std::fs::write(dir.join("t.jrg"), "package main\nimport \"a\"\nfn main() { let X = 1\nwok(X)\nfor X in 0..2 { wok(X) }\nwok([1].map(|X| X + 1)) }\n").unwrap();
    let (o, e) = jalan(&dir, "t.jrg", &["--emit-llvm", "-O0"]);
    if o != "1\n0\n1\n[2]" { masalah.push(format!("nama baru: {o:?}\n{e}")); }
    // `alias::Varian` sebagai nilai, panggilan, fungsi, dan pola (#1772); alias yang senama enumnya tidak berputar.
    std::fs::write(dir.join("A.jrg"), "package A\nenum A { X, Y(int) }\npub fn beri() { return Y(2) }\n").unwrap();
    std::fs::write(dir.join("t.jrg"), "package main\nimport \"A\"\nfn f(n) { if n > 0 { return A::X }\nreturn A::Y(n) }\nfn main() {\n\
        wok(A::X, A::Y(3), A::beri(), A::A::Y(1), f(1), f(0), A::Y(2) == A::beri())\nlet g = A::Y\nwok(g(4), [1, 2].map(A::Y))\n\
        var t = A::X\nt = A::Y(5)\nmatch t { A::X => wok(0), A::Y(n) => wok(n) } }\n").unwrap();
    for mode in [&["--vm"][..], &["--emit-llvm", "-O0"][..]] {
        let (o, e) = jalan(&dir, "t.jrg", mode);
        if o != "A::X A::Y(3) A::Y(2) A::Y(1) A::X A::Y(0) true\nA::Y(4) [A::Y(1), A::Y(2)]\n5" { masalah.push(format!("alias {mode:?}: {o:?}\n{e}")); }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(masalah.is_empty(), "{} masalah varian telanjang:\n{}", masalah.len(), masalah.join("\n"));
}
