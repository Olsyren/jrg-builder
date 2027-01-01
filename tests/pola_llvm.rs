// Tiap bentuk pola atas tiap jenis nilai, di biner LLVM lawan VM (#1771, #1773, #1774). Daftarnya disilangkan semua, jadi bentuk baru
// cukup ditambah di satu tempat.

const DEKLARASI: &str = r#"package main
enum E { K, L, N(int), T(string), P(int, string), F { a: int, b: float }, D(E2) }
enum E2 { A, B(int) }
struct S { x: int, y: string }
struct Q { s: S, e: E }
fn mk() { return E::F { a: 1, b: 2.5 } }
"#;

const NILAI: &[&str] = &[
    r#"1"#, r#"5"#, r#"-3"#, r#"1.5"#, r#"2.0"#, r#""a""#, r#""bc""#, r#"'a'"#, r#"'z'"#, r#"true"#, r#"false"#, r#"Some(1)"#, r#"Some(7)"#,
    r#"None"#, r#"Ok(1)"#, r#"Err("e")"#, r#"E::K"#, r#"E::N(1)"#, r#"E::T("t")"#, r#"E::P(1, "p")"#, r#"E::D(E2::B(3))"#, r#"mk()"#,
    r#"S { x: 1, y: "a" }"#, r#"S { x: 2, y: "b" }"#, r#"Q { s: S { x: 1, y: "a" }, e: E::N(4) }"#, r#"(1, "a")"#, r#"(2, "b")"#, r#"(1, (2, "c"))"#,
    r#"(3, (4, "d"))"#, r#"[1, 2, 3]"#, r#"[9]"#, r#"[]"#, r#"[[1], [2, 3]]"#, r#"[[], [4]]"#, r#"Some((1, "a"))"#, r#"[Some(1), None]"#, r#"[None]"#,
    r#"(E::K, 1)"#, r#"(E::N(2), 2)"#, r#"[1, "a", E::K][0]"#, r#"[1, "a", E::K][1]"#, r#"[1, "a", E::N(8)][2]"#, r#"[(1, 2), "a"][0]"#,
    r#"[(1, 2), "a"][1]"#, r#"()"#, r#"nil"#, r#"{"a": 1}"#, r#"2.5"#, r#"[1.5, 2.5]"#, r#"[1, "a"]"#, r#"(1, 2, 3)"#,
];

/// (pola, nama yang diikatnya).
const POLA: &[(&str, &str)] = &[
    (r#"1"#, ""), (r#"1 | 5"#, ""), (r#"1..=3"#, ""), (r#"..0"#, ""), (r#"-3"#, ""), (r#"(n @ 1)"#, "n"), (r#"(n @ 1..=9)"#, "n"),
    (r#"(n @ (1 | 5))"#, "n"), (r#"n"#, "n"), (r#"_"#, ""), (r#"1.5"#, ""), (r#"1.5 | 2.0"#, ""), (r#"2"#, ""), (r#"(n @ 2.0)"#, "n"), (r#""a""#, ""),
    (r#""a" | "bc""#, ""), (r#"(s @ "bc")"#, "s"), (r#"s"#, "s"), (r#"'a'"#, ""), (r#"'a'..='f'"#, ""), (r#"'a' | 'z'"#, ""),
    (r#"(c @ 'a'..='f')"#, "c"), (r#"true"#, ""), (r#"true | false"#, ""), (r#"b"#, "b"), (r#"Some(1)"#, ""), (r#"Some(n)"#, "n"), (r#"None"#, ""),
    (r#"Some(1) | None"#, ""), (r#"Some(1 | 7)"#, ""), (r#"Some(n @ 1..=3)"#, "n"), (r#"(o @ Some(_))"#, "o"), (r#"Some(_)"#, ""),
    (r#"Option::Some(n)"#, "n"), (r#"Option::None"#, ""), (r#"Ok(1)"#, ""), (r#"Ok(v)"#, "v"), (r#"Err(e)"#, "e"), (r#"Ok(v) | Err(v)"#, "v"),
    (r#"Err("e")"#, ""), (r#"(r @ Err(_))"#, "r"), (r#"Result::Ok(v)"#, "v"), (r#"K"#, ""), (r#"E::K"#, ""), (r#"E::K | E::L"#, ""), (r#"N(n)"#, "n"),
    (r#"E::N(n)"#, "n"), (r#"N(1) | K"#, ""), (r#"N(x) | T(x)"#, "x"), (r#"P(a, b)"#, "a, b"), (r#"P(1, s)"#, "s"), (r#"P(_, _)"#, ""),
    (r#"D(E2::B(n))"#, "n"), (r#"D(d)"#, "d"), (r#"D(E2::A | E2::B(3))"#, ""), (r#"(e @ N(_))"#, "e"), (r#"(e @ (N(_) | T(_)))"#, "e"),
    (r#"P(x, _) | N(x)"#, "x"), (r#"F { a, b }"#, "a, b"), (r#"E::F { a, b }"#, "a, b"), (r#"F { a: 1, b }"#, "b"), (r#"F { a: n, .. }"#, "n"),
    (r#"F { a: 1 | 2, .. }"#, ""), (r#"(f @ F { .. })"#, "f"), (r#"F { a: n @ 1..=3, b: _ }"#, "n"), (r#"S { x, y }"#, "x, y"),
    (r#"S { x: 1, y }"#, "y"), (r#"S { x: n, .. }"#, "n"), (r#"S { x: 1 | 2, y: s }"#, "s"), (r#"(s @ S { x: 2, .. })"#, "s"), (r#"S { .. }"#, ""),
    (r#"S { y: "a", x }"#, "x"), (r#"Q { s: S { x, .. }, e: N(n) }"#, "x, n"), (r#"Q { s, e: E::N(4) | E::K }"#, "s"), (r#"Q { e, .. }"#, "e"),
    (r#"(1, s)"#, "s"), (r#"(n, "a")"#, "n"), (r#"(a, b)"#, "a, b"), (r#"(1, _) | (_, "b")"#, ""), (r#"(1 | 2, s)"#, "s"), (r#"(t @ (1, _))"#, "t"),
    (r#"(1, a) | (2, a)"#, "a"), (r#"(a, (b, c))"#, "a, b, c"), (r#"(1, (_, s))"#, "s"), (r#"(a, (2 | 4, _))"#, "a"), (r#"(_, t)"#, "t"),
    (r#"(_, t @ (2, _))"#, "t"), (r#"[]"#, ""), (r#"[a]"#, "a"), (r#"[a, ...]"#, "a"), (r#"[a, ...r]"#, "a, r"), (r#"[..., z]"#, "z"),
    (r#"[a, ..., z]"#, "a, z"), (r#"[1, 2, 3]"#, ""), (r#"[_, 2 | 9, _]"#, ""), (r#"(xs @ [_, ...])"#, "xs"), (r#"[] | [_]"#, ""),
    (r#"[[a], ...]"#, "a"), (r#"[[], x]"#, "x"), (r#"[_, [a, b]]"#, "a, b"), (r#"[x, [_] | [_, _]]"#, "x"), (r#"Some(t)"#, "t"),
    (r#"[Some(n), ...]"#, "n"), (r#"[None]"#, ""), (r#"[_, None]"#, ""), (r#"[Some(1) | None, ...r]"#, "r"), (r#"(K, n)"#, "n"),
    (r#"(N(a), b)"#, "a, b"), (r#"(K | L, _)"#, ""), (r#"(E::N(_) | E::K, n)"#, "n"), (r#"(e, 2)"#, "e"), (r#"1"#, ""), (r#""a""#, ""),
    (r#"1 | "a""#, ""), (r#"K"#, ""), (r#"N(n)"#, "n"), (r#"E::N(8) | 1"#, ""), (r#"(v @ "a")"#, "v"), (r#"(v @ N(_))"#, "v"), (r#"1..=3"#, ""),
    (r#"(a, b)"#, "a, b"), (r#"(1, _) | "a""#, ""), (r#""a""#, ""),
];

fn jalan(dir: &std::path::Path, isi: &str, mode: &[&str]) -> (String, String) {
    std::fs::write(dir.join("t.jrg"), isi).unwrap();
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_jrgc")).arg("t.jrg").args(mode).current_dir(dir)
        .env("JRG_SOPAN", "1").env("JRG_BAHASA", "id").env("JRGC_BATAS_MEMORI", "2048").output().unwrap();
    (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// Jawaban lengan: isi semua nama yang diikat, atau "ya".
fn jawab(nama: &str) -> String { if nama.is_empty() { "\"ya\"".into() } else { format!("str(({nama},))") } }

fn bandingkan(nama: &str, program: &[(String, String)]) {
    if std::process::Command::new("clang").arg("--version").output().is_err() { eprintln!("lewati: clang tidak ada"); return; }
    let dir = std::env::temp_dir().join(format!("jrg-pola-{nama}-{}", std::process::id()));
    let mut masalah = Vec::new();
    for sekaligus in program.chunks(4) { std::thread::scope(|s| {
        let kerja: Vec<_> = sekaligus.iter().enumerate().map(|(i, (apa, isi))| {
            let d = dir.join(i.to_string());
            s.spawn(move || {
                std::fs::create_dir_all(&d).unwrap();
                let (v, gv) = jalan(&d, isi, &["--vm"]);
                let (l, gl) = jalan(&d, isi, &["--emit-llvm", "-O0"]);
                if gv.is_empty() && gl.is_empty() && v == l { return None; }
                let beda = v.lines().zip(l.lines()).find(|(a, b)| a != b);
                Some(format!("{apa}: {beda:?}\n  vm: {}\n  llvm: {}", gv.lines().next().unwrap_or(""), gl.lines().take(4).collect::<Vec<_>>().join(" | ")))
            })
        }).collect();
        masalah.extend(kerja.into_iter().filter_map(|k| k.join().unwrap()));
    }) }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(masalah.is_empty(), "{} program pola berbeda:\n{}", masalah.len(), masalah.join("\n"));
}

/// Nilainya bertag: satu badan `match` per pola, dijalankan atas semua nilai.
#[test]
fn tiap_pola_atas_tiap_nilai_bertag() {
    let program: Vec<(String, String)> = POLA.chunks(POLA.len().div_ceil(4)).enumerate().map(|(k, bagian)| {
        let mut isi = String::from(DEKLARASI);
        for (i, (p, n)) in bagian.iter().enumerate() {
            isi += &format!("fn f{i}(v) {{ return match v {{ {p} => {}, _ => \"lain\" }} }}\n", jawab(n));
        }
        isi += &format!("fn main() {{\nlet semua = [{}]\nfor j, v in semua {{\n", NILAI.join(", "));
        for i in 0..bagian.len() { isi += &format!("wok({i}, j, f{i}(v))\n"); }
        (format!("bagian {k}"), isi + "} }\n")
    }).collect();
    bandingkan("tag", &program);
}

/// Nilainya berjenis pasti: pola berbentuk lain tidak cocok, bukan ditolak saat kompilasi.
#[test]
fn tiap_pola_atas_tiap_nilai_berjenis_pasti() {
    let program: Vec<(String, String)> = NILAI.chunks(NILAI.len().div_ceil(8)).enumerate().map(|(k, bagian)| {
        let mut isi = String::from(DEKLARASI);
        for (j, v) in bagian.iter().enumerate() {
            isi += &format!("fn g{j}() {{\nlet v = {v}\n");
            for (i, (p, n)) in POLA.iter().enumerate() { isi += &format!("wok({i}, match v {{ {p} => {}, _ => \"lain\" }})\n", jawab(n)); }
            isi += "}\n";
        }
        isi += "fn main() {\n";
        for j in 0..bagian.len() { isi += &format!("wok({j})\ng{j}()\n"); }
        (format!("bagian {k}"), isi + "}\n")
    }).collect();
    bandingkan("pasti", &program);
}
