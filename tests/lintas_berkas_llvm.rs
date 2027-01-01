// Fitur bahasa yang menyeberang berkas, LLVM lawan VM: method warisan, default trait, `fn` bersarang, konstanta, varian (#1775, #1776).
// Berkas utamanya mendeklarasikan nama yang SAMA dengan isi lain, jadi nama yang dicari di berkas yang salah langsung terlihat.

const M: &str = r##"package m
import "n"
enum Mode { Siang, Malam, Isi(int), Rekam { a: int, b: string } }
const TETAP = 7
let LARIK = [1, 2, 3]
var HITUNG = 0
fn bantu() { return "modul" }
fn lipat(x) { return x * TETAP }
pub struct Titik { pub x: int, pub y: int = lipat(2), pub nama: string = bantu(), pub mode: Mode = Siang }
impl Titik {
 fn baru(x) { return Titik { x: x } }
 fn polos(self) { return bantu() + str(self.x) }
 fn pakai(self, f) { return f(self.x) + bantu() }
 fn mode_(self) { return match self.x { 1 => Siang, 2 => Isi(self.x), _ => Malam } }
 fn sebut(self) { return match self.mode_() { Siang => "siang", Malam => "malam", Isi(n) => "isi" + str(n), _ => "?" } }
 fn naik(self) { HITUNG += 1
return HITUNG }
 fn bawaan(self, k = lipat(3), s = bantu()) { return str(k) + s }
 fn tutup(self) { return |k| str(k + TETAP) + bantu() + str(self.x) }
 fn sarang(self) { fn dalam(k) { return lipat(k) }
return dalam(self.x) }
 fn kumpul(self, xs...) { return bantu() + str(len(xs)) + str(LARIK) }
 fn tunda(self) { defer wok("tunda", bantu())
return lipat(1) }
 fn peta(self) { return LARIK.map(|v| lipat(v) + self.x) }
 fn buat(self) { return Titik { x: self.x + 1, nama: self.nama } }
 fn rantai(self) { return self.buat().buat().polos() }
 fn add(self, o) { return Titik { x: self.x + o.x + TETAP } }
 fn eq(self, o) { return self.x == o.x && bantu() == "modul" }
 fn cmp(self, o) { return lipat(self.x) - lipat(o.x) }
 fn to_string(self) -> string { return "<" + bantu() + str(self.x) + ">" }
}
pub trait Sapa { fn sapa(self) { return bantu() + self.isi() + str(TETAP) }
 fn isi(self)
 fn ganda(self) { return self.sapa() + self.sapa() }
 fn cocok(self, m) { return match m { Siang => "siang", Isi(n) => "isi" + str(lipat(n)), Rekam { a, b } => b + str(a), _ => "lain" } }
 fn lagi(self, k = lipat(4)) { HITUNG += k
return HITUNG } }
pub fn siang() { return Siang }
pub fn isi(n) { return Isi(n) }
pub fn rekam() { return Rekam { a: 1, b: bantu() } }
pub fn urus(f, v) { return bantu() + str(f(v)) }
pub fn hitung() { return HITUNG }
pub fn mana(t) { return t.polos() + t.sebut() }
pub fn setor(k = TETAP, t = Titik { x: lipat(1) }) { return str(k) + t.polos() }
pub fn n_(x) { return n::dari(x) + bantu() }
pub fn kotak(v) { return Kotak { isi: v } }
pub struct Kotak<T> { pub isi: T }
impl Kotak { fn ambil(self) { return self.isi }
 fn lihat(self) { return bantu() + str(self.isi) } }
"##;
const N: &str = r##"package n
enum Mode { Malam, Siang(string) }
const TETAP = 1000
fn bantu() { return "cucu" }
fn lipat(x) { return x - TETAP }
pub fn dari(x) { return bantu() + str(lipat(x)) }
pub trait Jejak { fn jejak(self) { return bantu() + str(self.x) + match self.x { 1 => str(Malam), _ => str(Siang("s")) } } }
pub struct Akar { pub x: int }
impl Akar { fn akar(self) { return bantu() + str(lipat(self.x)) } }
"##;
const UMPAN: &str = r##"enum Mode { Rusak, Malam(int), Siang, Isi }
const TETAP = 99
let LARIK = ["umpan"]
var HITUNG = 5000
fn bantu() { return "UMPAN" }
fn lipat(x) { return "UMPAN" + str(x) }
"##;
const WAJAR: &str = "fn bantu() { return \"utama\" }\nconst TETAP = 99\nlet LARIK = [9]\nvar HITUNG = 1\nenum Mode { Siang }\n";
const TIPE: &str = r##"struct Anak: Titik { z: int }
struct Cucu: Anak { w: int }
impl Cucu { fn sebut(self) { return "cucu" + bantu() } }
struct Orang { x: int }
impl m::Sapa for Orang { fn isi(self) { return bantu() + str(self.x) } }
impl n::Jejak for Orang {}
struct Lain { x: int }
impl m::Sapa for Lain { fn isi(self) { return "L" }
 fn sapa(self) { return "sendiri" + bantu() } }
struct Turun: Orang { q: int }
enum Pilih { Satu, Dua(int) }
impl m::Sapa for Pilih { fn isi(self) { return match self { Satu => "satu", Dua(n) => str(n) } } }
struct Cabang: Akar { k: int }
"##;
/// Nilai `o` dan pemakaiannya: struct modul, anak, dan cucunya.
const STRUKTUR: &[&str] = &[
    r##"m::Titik { x: 1 }"##, r##"m::Titik::baru(2)"##, r##"Anak { x: 1, z: 2 }"##, r##"Cucu { x: 3, z: 2, w: 1 }"##,
];
const PAKAI_STRUKTUR: &[&str] = &[
    r##"o.polos()"##, r##"o.pakai(|k| str(k) + bantu())"##, r##"o.mode_()"##, r##"o.sebut()"##, r##"o.naik() + o.naik()"##, r##"o.bawaan()"##,
    r##"o.bawaan(1)"##, r##"o.bawaan(1, bantu())"##, r##"o.tutup()(5)"##, r##"o.sarang()"##, r##"o.kumpul()"##, r##"o.kumpul(1, "a")"##,
    r##"o.tunda()"##, r##"o.peta()"##, r##"o.buat()"##, r##"o.rantai()"##, r##"o + o"##, r##"o == o"##, r##"o < m::Titik { x: 9 }"##, r##"o"##,
    r##"[o]"##, r##"(o, 1)"##, r##"{"k": o}"##, r##"o.y"##, r##"o.nama"##, r##"o.mode"##, r##"m::mana(o)"##, r##"m::urus(|t| t.polos(), o)"##,
    r##"[o, o].map(|t| t.sebut())"##, r##"m::Titik::polos(o)"##, r##"match o { m::Titik { x, .. } => str(x), _ => "lain" }"##, r##"typeof(o)"##,
    r##"[1, o][1].polos()"##, r##"m::kotak(o).lihat()"##, r##"m::kotak(o).ambil().sebut()"##, r##"«${o} ${o.polos()}»"##,
];
/// Pemakai trait milik modul: pemilik langsung, yang menimpa, turunan, enum.
const BERTRAIT: &[&str] = &[
    r##"Orang { x: 1 }"##, r##"Lain { x: 2 }"##, r##"Turun { x: 3, q: 1 }"##, r##"Pilih::Satu"##, r##"Pilih::Dua(4)"##,
];
const PAKAI_TRAIT: &[&str] = &[
    r##"o.sapa()"##, r##"o.ganda()"##, r##"o.cocok(m::siang())"##, r##"o.cocok(m::isi(2))"##, r##"o.cocok(m::rekam())"##, r##"o.lagi() - o.lagi()"##,
    r##"o.lagi(1) - m::hitung()"##, r##"[o].map(|t| t.sapa())"##, r##"m::urus(|t| t.ganda(), o)"##, r##"[1, o][1].sapa()"##,
];
const LEPAS: &[&str] = &[
    r##"m::setor()"##, r##"m::setor(1)"##, r##"m::n_(5)"##, r##"n::dari(1)"##, r##"m::hitung()"##, r##"m::kotak(1).lihat()"##,
    r##"m::kotak("a").ambil()"##, r##"m::siang()"##, r##"[m::isi(1), m::siang()]"##, r##"match m::isi(3) { m::Mode::Isi(n) => n, _ => 0 }"##,
    r##"match m::siang() { m::Siang => bantu(), _ => "lain" }"##, r##"m::rekam()"##, r##"Cabang { x: 1, k: 2 }.akar()"##,
    r##"Orang { x: 1 }.jejak()"##, r##"Orang { x: 2 }.jejak()"##, r##"Turun { x: 2, q: 1 }.jejak()"##, r##"m::urus(bantu_, 1)"##,
    r##"[1, 2].map(m::isi)"##, r##"Mode::Siang"##, r##"m::Mode::Siang"##, r##"m::Mode::Siang == m::siang()"##,
    r##"(m::TETAP, TETAP, m::LARIK, LARIK)"##, r##"(HITUNG, m::hitung())"##,
];

const K: &str = r##"package k
import "j"
enum Warna { Merah, Biru(int), Rgb { r: int, g: int } }
enum Ekspr { Angka(int), Tambah(Ekspr, Ekspr), Nol }
const SATU = 11
const DUA = SATU + 1
let PETA = {"a": SATU, "b": DUA}
var JUMLAH = 0
var DAFTAR = []
struct T { pub x: int, pub y: string = tanda() }
struct Simpul { pub isi: int, pub anak: []Simpul = [] }
struct Pegang { pub f: fn(int) -> int = dua_, pub n: int = DUA }
trait Bunyi { fn bunyi(self) { return tanda() + self.kata() } fn kata(self) { return "kata" + str(SATU) } }
impl Bunyi for T { fn kata(self) { return "T" + tanda() } }
impl Bunyi for Warna {}
impl T { fn add(self, o) { return T { x: self.x + o.x } } fn neg(self) { return T { x: -self.x } } fn cmp(self, o) { return self.x - o.x }
 fn to_string(self) -> string { return tanda() + str(self.x) } fn dua(self) { return dua_(self.x) } }
impl Warna { fn nama(self) { return match self { Merah => "merah", Biru(n) => "biru" + str(n), Rgb { r, g } => str(r + g) } } }
fn tanda() { return "k" }
fn dua_(x) { return x * 2 }
fn pasang() { return (SATU, tanda()) }
fn fak(n) { if n < 2 { return 1 }
return n * fak(n - 1) }
fn hitung(e: Ekspr) -> int { return match e { Angka(n) => n, Tambah(a, b) => hitung(a) + hitung(b), Nol => SATU } }
fn pilih<U>(a: U, b: U, c) { if c { return a }
return b }
fn bagi(a, b) { if b == 0 { return Err(tanda() + "nol") }
return Ok(a / b) }
fn rantai(a, b) { let x = bagi(a, b)?
return Ok(x + SATU) }
fn opsi(n) { if n > 0 { return Some(n + SATU) }
return None }
fn bawaan(a, b = dua_(a), c = tanda()) { return str(a) + str(b) + c }
fn kumpul(a, xs...) { return (a, xs, len(xs)) }
fn jumlahkan(s: Simpul) -> int { var t = s.isi
for _, c in s.anak { t += jumlahkan(c) }
return t }
"##;
const J: &str = r##"package j
const SATU = 500
struct T { z: int }
enum Warna { Biru, Merah }
fn tanda() { return "j" }
fn dua_(x) { return x - SATU }
pub fn ambil(x) { return tanda() + str(dua_(x)) + str(Merah) + str(T { z: 1 }) }
pub fn bungkus(f) { return f() + tanda() }
pub struct Kulit { pub k: int }
impl Kulit { fn kulit(self) { return tanda() + str(dua_(self.k)) } }
"##;
/// Tipe dan fungsi yang senama dengan SEMUA milik `k`.
const UMPAN_K: &str = r##"enum Warna { Biru, Merah(string), Rgb }
enum Ekspr { Nol(int), Angka }
const SATU = "U1"
const DUA = "U2"
let PETA = ["umpan"]
var JUMLAH = "umpan"
var DAFTAR = 7
struct T { umpan: int = 0 }
struct Simpul { umpan: int = 0 }
struct Pegang { umpan: int = 0 }
trait Bunyi { fn bunyi(self) { return "UMPAN" } fn kata(self) { return "UMPAN" } }
impl Bunyi for T {}
impl T { fn dua(self) { return "UMPAN" } fn to_string(self) -> string { return "UMPAN" } }
impl Warna { fn nama(self) { return "UMPAN" } }
fn tanda(a...) { return "UMPAN tanda" }
fn dua_(a...) { return "UMPAN dua_" }
fn pasang(a...) { return "UMPAN pasang" }
fn fak(a...) { return "UMPAN fak" }
fn hitung(a...) { return "UMPAN hitung" }
fn pilih(a...) { return "UMPAN pilih" }
fn bagi(a...) { return "UMPAN bagi" }
fn rantai(a...) { return "UMPAN rantai" }
fn opsi(a...) { return "UMPAN opsi" }
fn bawaan(a...) { return "UMPAN bawaan" }
fn kumpul(a...) { return "UMPAN kumpul" }
fn jumlahkan(a...) { return "UMPAN jumlahkan" }
"##;
const BADAN: &[&str] = &[
    r##"wok(SATU, DUA, PETA)"##,
    r##"JUMLAH += DUA
wok(JUMLAH)"##,
    r##"DAFTAR = DAFTAR + [T { x: 1 }]
DAFTAR = DAFTAR + [T { x: 2 }]
wok(DAFTAR, len(DAFTAR))"##,
    r##"let (a, b) = pasang()
wok(a, b)"##,
    r##"a, b := pasang()
wok(a, b)"##,
    r##"wok(fak(5))"##, r##"wok(hitung(Tambah(Angka(1), Tambah(Nol, Angka(3)))))"##, r##"wok(pilih(1, 2, true), pilih("a", "b", false))"##,
    r##"wok(rantai(6, 2), rantai(1, 0))"##, r##"wok(opsi(1) ?? 5, opsi(0) ?? dua_(4))"##, r##"wok(bawaan(3), bawaan(3, 1), bawaan(3, 1, "z"))"##,
    r##"wok(kumpul(1, "a", T { x: 2 }))"##,
    r##"wok(jumlahkan(Simpul { isi: 1, anak: [Simpul { isi: 2 }, Simpul { isi: 3, anak: [Simpul { isi: SATU }] }] }))"##,
    r##"let c = make_chan(T, 2)
spawn { c <- T { x: dua_(3) } }
let v = <-c
wok(v, v.dua())"##,
    r##"let c = make_chan(Warna, 2)
c <- Merah
c <- Biru(2)
wok((<-c).nama(), (<-c).nama())"##,
    r##"let f = Future::new(|| tanda() + str(SATU))
wok(future::await(f))"##,
    r##"let t = Task::spawn(|| T { x: dua_(SATU) })
wok(task::join(t))"##,
    r##"let r = tangkap(|| bagi(1, 0)?)
wok(typeof(r))"##,
    r##"let r = tangkap(|| panik(tanda()))
match r { Ok(_) => wok("ok"), Err(g) => wok(g.pesan) }"##,
    r##"let fs = [|x| dua_(x), |x| x + SATU]
wok(fs.map(|f| f(3)))"##,
    r##"let f = dua_
wok(f(4), [1, 2].map(dua_), [1, 2].map(f))"##,
    r##"fn dalam(x) { fn lagi(y) { return dua_(y) + SATU }
return lagi(x) + dua_(x) }
wok(dalam(2), [1].map(dalam))"##,
    r##"let g = || tanda()
let h = |x| g() + str(dua_(x))
wok(h(2))"##,
    r##"wok(T { x: 1 } + T { x: 2 }, -T { x: 3 }, T { x: 1 } < T { x: 2 }, [T { x: 3 }, T { x: 1 }])"##,
    r##"wok(T { x: 1 }.bunyi(), Merah.bunyi(), Warna::Rgb { r: 1, g: 2 }.nama())"##,
    r##"var p = Pegang { f: |x| dua_(x) + SATU }
wok((p.f)(2), p.n)"##,
    r##"defer wok("tunda", tanda())
wok(dua_(1))"##,
    r##"for i, v in [Merah, Biru(1)] { wok(i, v.nama(), match v { Merah => SATU, _ => DUA }) }"##,
    r##"let Some(x) = opsi(3) else { return }
wok(x)"##,
    r##"if let Some(x) = opsi(4) { wok(x + SATU) }"##,
    r##"wok([T { x: 3 }, T { x: 1 }].sort_by(|a, b| a.x - b.x), arr::sort_by_key([T { x: 3 }, T { x: 1 }], |t| t.x))"##,
    r##"wok({"t": T { x: 1 }, "w": Merah})"##,
    r##"let xs: []T = [T { x: 4 }]
wok(xs[0].dua(), xs)"##,
    r##"var w: Warna = Merah
w = Biru(5)
wok(w, w.nama(), w == Biru(5), w == Merah)"##,
    r##"wok(typeof(T { x: 1 }), typeof(Merah), typeof(tanda), typeof(dua_))"##, r##"wok(j::ambil(3), j::bungkus(tanda), j::Kulit { k: 1 }.kulit())"##,
    r##"wok(1 |> dua_ |> bawaan)"##,
    r##"let d = PETA
wok(d["a"] + d["b"], d.a)"##,
    r##"var i = 0
while i < 3 { i += 1
JUMLAH += dua_(i) }
wok(JUMLAH)"##,
    r##"wok(str::join([tanda(), str(SATU)], "-"), «${tanda()} ${dua_(3)}»)"##,
    r##"wok(assert_eq(dua_(2), 4))
let a = [Some(Merah), None]
wok(a)"##,
    r##"wok(json::stringify({"a": T { x: 1 }, "b": SATU}), json::stringify([Merah]))"##,
];

fn jalan(dir: &std::path::Path, mode: &[&str]) -> (String, String) {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_jrgc")).arg("utama.jrg").args(mode).current_dir(dir)
        .env("JRG_SOPAN", "1").env("JRG_BAHASA", "id").env("JRGC_BATAS_MEMORI", "2048").output().unwrap();
    (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// (nama program, [(berkas, isi)]).
type Program = (String, Vec<(&'static str, String)>);

fn bandingkan(nama: &str, program: Vec<Program>) {
    if std::process::Command::new("clang").arg("--version").output().is_err() { eprintln!("lewati: clang tidak ada"); return; }
    let dir = std::env::temp_dir().join(format!("jrg-lintas-{nama}-{}", std::process::id()));
    let mut masalah = Vec::new();
    for sekaligus in program.chunks(4) { std::thread::scope(|s| {
        let kerja: Vec<_> = sekaligus.iter().map(|(apa, berkas)| {
            let d = dir.join(apa);
            s.spawn(move || {
                std::fs::create_dir_all(&d).unwrap();
                for (b, isi) in berkas { std::fs::write(d.join(b), isi).unwrap(); }
                let (v, gv) = jalan(&d, &["--vm"]);
                let (l, gl) = jalan(&d, &["--emit-llvm", "-O0"]);
                if gv.is_empty() && gl.is_empty() && v == l { return None; }
                let beda = v.lines().zip(l.lines()).find(|(a, b)| a != b);
                Some(format!("{apa}: {beda:?}\n  vm: {}\n  llvm: {}", gv.lines().next().unwrap_or(""), gl.lines().take(5).collect::<Vec<_>>().join(" | ")))
            })
        }).collect();
        masalah.extend(kerja.into_iter().filter_map(|k| k.join().unwrap()));
    }) }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(masalah.is_empty(), "{} program lintas berkas berbeda:\n{}", masalah.len(), masalah.join("\n"));
}

/// Satu fungsi per pemakaian, semuanya dipanggil `main`.
fn utama(umpan: &str, awal: &str, pakai: &[&str]) -> Vec<(&'static str, String)> {
    let mut s = format!("package main\nimport \"m\"\nimport \"n\"\n{umpan}{TIPE}fn bantu_(x) {{ return bantu() + str(x) }}\n");
    for (i, p) in pakai.iter().enumerate() { s += &format!("fn t{i}() {{ {awal}\nwok({i}, {p}) }}\n"); }
    s += "fn main() {\n";
    for i in 0..pakai.len() { s += &format!("t{i}()\n"); }
    vec![("m.jrg", M.to_string()), ("n.jrg", N.to_string()), ("utama.jrg", s + "}\n")]
}

#[test]
fn method_dan_trait_berjalan_di_berkas_pemiliknya() {
    let mut semua: Vec<Program> = Vec::new();
    for (u, umpan) in [("umpan", UMPAN), ("wajar", WAJAR)] {
        for (i, o) in STRUKTUR.iter().enumerate() { semua.push((format!("{u}-struktur{i}"), utama(umpan, &format!("let o = {o}"), PAKAI_STRUKTUR))); }
        for (i, o) in BERTRAIT.iter().enumerate() { semua.push((format!("{u}-trait{i}"), utama(umpan, &format!("let o = {o}"), PAKAI_TRAIT))); }
        semua.push((format!("{u}-lepas"), utama(umpan, "", LEPAS)));
    }
    bandingkan("milik", semua);
}

#[test]
fn badan_modul_tidak_terpengaruh_nama_berkas_utama() {
    let bagian: Vec<Program> = BADAN.chunks(7).enumerate().flat_map(|(k, b)| {
        let mut modul = K.to_string();
        for (i, x) in b.iter().enumerate() { modul += &format!("fn b{i}() {{ {x} }}\n"); }
        modul += "pub fn jalan() {\n";
        for i in 0..b.len() { modul += &format!("b{i}()\n"); }
        modul += "}\n";
        [("umpan", UMPAN_K, "wok(T {}, Biru, tanda(), SATU)"), ("wajar", "", "")].map(|(u, umpan, ekor)| (format!("{u}-{k}"), vec![
            ("j.jrg", J.to_string()), ("k.jrg", modul.clone()),
            ("utama.jrg", format!("package main\nimport \"k\"\n{umpan}fn main() {{ k::jalan()\n{ekor} }}\n"))]))
    }).collect();
    bandingkan("badan", bagian);
}
