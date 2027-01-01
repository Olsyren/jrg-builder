// Tabel bersama `tests/llvm_parity.rs` dan `tests/jit_parity.rs`; disisipkan lewat `include!`.

const PARITAS_LLVM: &[(&str, &str)] = &[
    // #1616: tunggu di loop bersih milik fungsi yang dipanggil loop bersih lain tidak boleh diam: lokal pemanggilnya tidak
    // dititipkan. Versi pertama perbaikan itu mati oleh SIGSEGV di sini.
    ("goroutine: loop bersih memanggil fungsi berloop bersih", r#"package main
fn cari(c: chan int, n: int) -> string {
    var t = ""
    for i in 0..n { let x = <-c
        let b = str::repeat("z", 3000) + str(x)
        t = b[2999:] }
    return t
}
pub fn main() {
    let c = make_chan(int, 0)
    spawn { for i in 0..10020 { c <- i } }
    var salah = 0
    var kumpul: []string = []
    for i in 0..20 {
        let a = <-c
        let s = "awal-" + str(a) + "-" + str::repeat("s", 50)
        kumpul = kumpul + ["k" + str(a)]
        let r = cari(c, 500)
        if s != "awal-" + str(a) + "-" + str::repeat("s", 50) { salah += 1 }
        if len(kumpul) != i + 1 || kumpul[i] != "k" + str(a) { salah += 1 }
        if len(r) < 2 { salah += 1 }
    }
    wok("salah", salah, len(kumpul), kumpul[0], kumpul[19])
}
"#),
    // #1618: yang diiterasi, dipanggil method-nya, atau jadi argumen pertama builtin tetap isi awalnya walau badan atau
    // argumen sesudahnya menulis sumbernya, juga lewat ternary, `Some(a)`, `[a, a]`.
    ("pinjaman: loop atas nilai yang sumbernya ditulis badannya", r#"package main
struct K { pub xs: []int, pub d: dict<string, []int> }
fn baru(n: int) -> []int { var a: []int = []
    for i in 0..n { a = a.push(i + 1) }
    return a }
fn pilih(a: [][]int) -> [][]int { return a }
var M: [][]int = [baru(2), baru(2)]
fn tulis_m() { M[1][0] = 77 }
fn u1() { var m = [baru(2), baru(2)]
    for i, r in m { m[1][0] = 9 + i
        wok("1", r, m) } }
fn u2() { var m: [][]int = [baru(2), baru(2)]
    for i, r in m { m[1][0] = 9 + i
        wok("2", r) } }
fn u3() { var d = {"a": baru(2), "b": baru(2)}
    for k, v in d { d["b"][0] = 50
        d["c"] = [1]
        wok("3", k, v) } }
fn u4() { var d = {"a": 1, "b": 2}
    for k, v in d { d["b"] = 50
        d["0"] = 7
        wok("4", k, v) }
    wok(d) }
fn u5() { var d = {"a": 1, "b": "x"}
    for k, v in d { d["b"] = 50
        d["0"] = 7
        wok("5", k, v) } }
fn u6() { var a = baru(2)
    for i, r in (true $ [a, a] : [a]) { a[0] = 9 + i
        wok("6", r) } }
fn u7() { for i, r in [M[1], M[0]] { tulis_m()
        wok("7", r) } }
fn u8() { for i, r in pilih(M) { tulis_m()
        M[1][1] = 5 + i
        wok("8", r) } }
fn u9() { var k = K { xs: baru(2), d: {"a": baru(2)} }
    for i, r in [k, k] { k.xs[0] = 40 + i
        k.d["a"][0] = 41
        wok("9", r.xs, r.d) } }
fn u10() { var k = K { xs: baru(2), d: {"a": baru(2)} }
    for n, v in k.d { k.d["a"][0] = 41
        wok("10", v) }
    for n, v in dict::items(k.d) { k.d["a"][0] = 42
        wok("10b", v) }
    for n, v in dict::values(k.d) { k.d["a"][0] = 43
        wok("10c", v) } }
fn u11() { var a = baru(2)
    let ubah = || { a[0] = 99 }
    for i, r in [a, a] { ubah()
        wok("11", r) } }
fn u12() { var a = baru(2)
    match [a, a] { [x, y] => { a[0] = 9
        wok("12", x, y) } _ => {} }
    match (a, 1) { (x, _) => { a[0] = 8
        wok("12b", x) } }
    match Some(a) { Some(x) => { a[0] = 7
        wok("12c", x) } None => {} }
    if let_ok(a) { wok("ok") } }
fn let_ok(a: []int) -> bool { return a[0] == 7 }
fn u13() { var a = baru(2)
    for i, r in [Some(a), None] { a[0] = 9 + i
        wok("13", r) }
    for i, r in [(a, 1), (a, 2)] { a[0] = 19 + i
        wok("13b", r) } }
fn u14() { var a = baru(2)
    for i, r in [a, a].map(|z| z) { a[0] = 9 + i
        wok("14", r) }
    for i, r in ([[0]] + [a]) { a[0] = 19 + i
        wok("14b", r) }
    for i, r in [a, [5]][0:1] { a[0] = 29 + i
        wok("14c", r) }
    for i, r in arr::concat([[1]], [a]) { a[0] = 39 + i
        wok("14d", r) }
    for i, r in arr::repeat(a, 2) { a[0] = 49 + i
        wok("14e", r) }
    for i, r in [a, a].filter(|z| len(z) > 0) { a[0] = 59 + i
        wok("14f", r) } }
fn main() { u1()
    u2()
    u3()
    u4()
    u5()
    u6()
    u7()
    u8()
    u9()
    u10()
    u11()
    u12()
    u13()
    u14() }
"#),
    ("pinjaman: closure dan argumen menulis penerima yang menumpang", r#"package main
struct K { pub xs: []int }
impl K { pub fn lihat(self, b: int) -> int { return self.xs[0] * 100 + b } }
fn baru(n: int) -> []int { var a: []int = []
    for i in 0..n { a = a.push(i + 1) }
    return a }
fn lihat(a: []int, b: int) -> int { return a[0] * 100 + b }
fn lihat2(a: [][]int, b: int) -> int { return a[0][0] * 100 + b }
fn v1() { var a = baru(3)
    a.each(|v| { a[1] = 50 + v
        wok("1", v) })
    wok(a.map(|v| { a[2] = a[2] + 1
        v }), a) }
fn v2() { var a = baru(2)
    [a, a].each(|r| { a[0] = a[0] + 1
        wok("2", r) })
    wok("2b", [a, a].map(|r| { a[0] = a[0] + 1
        r[0] }))
    wok("2c", [a, a].filter(|r| { a[0] = a[0] + 1
        r[0] % 2 == 0 }))
    wok("2d", [a, a].reduce(|z, r| { a[0] = a[0] + 1
        z + r[0] }, 0)) }
fn v3() { var a = baru(2)
    let ubah = || { a[0] = a[0] + 1
        a[0] }
    wok("3", a, ubah(), a)
    wok("3b", lihat(a, ubah()), lihat2([a], ubah()))
    let t = (a, ubah(), a)
    wok("3c", t)
    let l = [a, [ubah()], a]
    wok("3d", l)
    wok("3e", K { xs: a }.lihat(ubah()), a.len() + ubah(), a == [ubah(), 2], [a] == [[ubah(), 2]])
    let k = K { xs: a }
    wok("3f", (k, ubah()), "x" + str(a) + str(ubah()) + str(a)) }
fn v4() { var a = baru(3)
    for i, v in (true $ a : a) { a[2] = 90 + i
        wok("4", v) }
    for i, v in Some(a).unwrap() { a[2] = 80 + i
        wok("4b", v) }
    for i, v in [a][0] { a[2] = 70 + i
        wok("4c", v) }
    for i, v in (match 1 { 1 => a, _ => [] }) { a[2] = 60 + i
        wok("4d", v) }
    for i, v in Some(a).unwrap_or([]) { a[2] = 50 + i
        wok("4e", v) } }
fn v5() { var x = {"a": [1, "x"], "b": 2}
    for k, v in (true $ x : x) { x["a"] = 3
        x["z"] = 1
        wok("5", k, v) }
    var y = {"a": baru(2), "b": baru(2)}
    for k, v in (true $ y : y) { y["b"][0] = 9
        wok("5b", k, v) }
    for k, v in dict::merge(y, {"c": baru(1)}) { y["b"][0] = 19
        wok("5c", k, v) } }
fn v6() { var a = baru(2)
    let n = 5
    a[ (a.len() - 1) ] = len([a, a]) + n
    wok(a)
    var m = [baru(1), baru(1)]
    m[0] = m[1]
    m[1][0] = 8
    wok(m)
    var o = Some(a)
    a[0] = 33
    wok(o, a)
    if true { let q = [a]
        a[0] = 34
        wok(q) } }
fn v7() { var a = baru(4)
    wok("7", a.sort_by(|x, y| { a[0] = a[0] + 1
        y - x }))
    wok("7b", arr::zip_with(a, a, |x, y| { a[3] = 1
        x + y }), arr::flat_map([a, a], |r| { a[0] = 5
        r }), arr::group_by(a, |x| { a[1] = 7
        str(x) })) }
fn main() { v1()
    v2()
    v3()
    v4()
    v5()
    v6()
    v7() }
"#),
    // #1619: `d["c"] = (d, 1)` menyalin `d` sebelum kunci barunya ada; dulu urutan kuncinya rusak dan `has` salah.
    ("dict: menyimpan dict itu sendiri ke kunci baru", r#"package main
struct K { pub d: dict<string, int>, pub n: int }
fn main() {
    var b = {"a": 1, "b": "t"}
    b["z"] = 2
    b["c"] = (b, 1)
    wok(1, b, dict::keys(b))
    b["d"] = 4
    wok(2, b, dict::keys(b), dict::has(b, "c"), dict::has(b, "z"))
    var c = {"a": 1}
    c["z"] = 2
    c["c"] = len(c)
    wok(3, c, dict::keys(c), dict::has(c, "c"))
    var d = {"a": 1}
    d["z"] = 2
    d["c"] = len(str(d))
    wok(4, d, dict::keys(d), dict::has(d, "c"), dict::has(d, "z"))
    var e = {"a": "x"}
    e["z"] = "2"
    e["c"] = str(e)
    wok(5, e, dict::keys(e), dict::get(e, "c"), e == {"a": "x", "c": str({"a": "x", "z": "2"}), "z": "2"})
}
"#),
    // #1615: argumen dihitung saat `new`, dan tulisan closure ke variabel luar terlihat di luar.
    ("tugas: closure Future/Task menulis variabel luar", r#"package main
struct K { pub n: int }
fn cetak(t: string, v: int) -> int { wok(t); v }
fn tambah(a: int, b: int) -> int { a + b }
pub fn main() {
    let f = Future::new(tambah, cetak("kiri", 1), cetak("kanan", 2))
    wok("sesudah new")
    wok(future::await(f))
    var i = 10
    let g = Future::new(|a| { i = i + a
        i }, i)
    wok(future::await(g), i)
    var xs = [1]
    let h = Task::spawn(|| { xs = xs + [2]
        len(xs) })
    wok(task::join(h), xs)
    var y = 5
    let m = Future::new(move || { y = y + 1
        y })
    y = 50
    wok(future::await(m), y)
    var k = K { n: 1 }
    let q = Future::new(|| { k.n = 7
        k.n })
    wok(future::await(q), k)
    var s = ""
    let hs = [1, 2, 3].map(|z| { let t = Future::new(|| { s = s + str(z)
            z })
        future::await(t) })
    wok(hs, s)
    for j in 0..3 {
        var d = j
        let t = Future::new(|| { d = d * 2
            d })
        wok(future::await(t), d)
    }
}
"#),
    ("tugas: argumen Future/Task dibekukan saat new", r#"package main
var G = 1
pub fn main() {
    let f = Future::new(|a, b| a + b, G * 10, 3)
    G = 5
    wok(future::await(f))
    var a = [1, 2, 3]
    let g = Future::new(|x| x, a[1])
    a[1] = 99
    wok(future::await(g))
    let fs = [|| 1, || 2]
    let h = Task::spawn(fs[1])
    wok(task::join(h))
}
"#),
    // #1593: closure penulis sebagai argumen HOF, dan syarat `while`/`for` yang mengalokasi, di loop yang dipulihkan.
    ("arena: argumen each/map yang menulis tangkapan, syarat loop bersampah", r#"package main
struct K { pub nama: string, pub isi: []string }
fn panjang(s: string) -> int { return len(s + "-" + str(len(s))) }
fn tiap(n: int) {
    let xs = [1, 2, 3]
    var log: []string = []
    var teks = ""
    var jumlah = 0
    var k = K { nama: "", isi: [] }
    var peta = {"a": "0"}
    for i in 0..n {
        let awalan = "p" + str(i)
        var dalam = ""
        xs.each(|x| {
            dalam = dalam + awalan + str(x)
            log = log + [awalan + str(x)]
            if len(log) > 20 { log = log[15:] }
            teks = awalan + "/" + str(x)
            jumlah += len(teks)
            k.nama = "k" + teks
            k.isi = arr::push(k.isi, teks)
            if len(k.isi) > 7 { k.isi = [] }
            peta["q" + str(x)] = teks
        })
        if dalam != awalan + "1" + awalan + "2" + awalan + "3" { wok("SALAH", i, dalam) }
    }
    wok(jumlah, log, teks, k, peta)
}
fn hasil(n: int) {
    let xs = ["b", "a", "c"]
    var terakhir = ""
    var kali = 0
    for i in 0..n {
        let ys = xs.map(|x| { terakhir = x + str(i)
            kali += 1
            terakhir + "!" })
        let zs = ys.filter(|y| { terakhir = terakhir + y[0:1]
            y != "a" + str(i) + "!" })
        if len(zs) != 2 || zs[1] != "c" + str(i) + "!" { wok("SALAH", i, zs) }
        let t = xs.fold("", |a, x| { kali += 1
            terakhir = a + x
            terakhir })
        if t != "bac" { wok("SALAH", t) }
        xs.each(|x| { ys.each(|y| { terakhir = x + y }) })
    }
    wok(terakhir, kali)
}
fn syarat(n: int) {
    var i = 0
    var s = ""
    while len("a" + str(i)) < 99 && i < n {
        i += 1
        if i % 7 == 0 { continue }
        s = "s" + str(i)
        if i == n - 3 { break }
    }
    wok(i, s)
    var j = 0
    'luar: while panjang(str(j)) > 0 {
        for k := 0; len(str(k)) < 2; k += 1 {
            j += 1
            if j % 5 == 0 { continue }
            if j > n { break 'luar }
            s = str(j) + str(k)
        }
    }
    wok(j, s)
    var antre = ["x"]
    while str(len(antre)) != "9" { antre = antre + ["y" + str(len(antre))] }
    wok(antre)
    let i2 = "luar"
    var m = 0
    while i2 + str(m) != "luar4" { let i2 = m
        m = i2 + 1 }
    wok(m)
}
fn cari(n: int) -> string {
    var i = 0
    while "z" + str(i) != "z" + str(n) { i += 1
        let kini = "k" + str(i)
        if i == n - 2 { return kini } }
    return "-"
}
pub fn main() { let n = 5000
    tiap(n); hasil(n); syarat(n); wok(cari(n)) }
"#),
    // #1579, #1580: indeks/kunci yang ditulis sisi kanan, dan larik di dalam dict yang tumbuh di tempat.
    ("kunci ditulis sisi kanan, larik di dict tumbuh", r#"package main
var K = "a"
var I = 0
fn ubah() -> int { K = "b"
 I = 1
 return 9 }
fn awal() { K = "a"
 I = 0 }
fn kunci(x) { wok("kunci", x)
 return x }
fn nilai(x) { wok("nilai", x)
 return x }
struct S { pub peta: dict<string, []int> }
pub fn main() {
    var xs = [[1], [2]]
    xs[I] = xs[I] + [ubah()]
    awal()
    xs[I] = arr::push(xs[I], ubah())
    wok(xs)
    awal()
    xs[I] += [ubah()]
    wok(xs)
    awal()
    var d = {"a": 1}
    d = dict::set(d, K, ubah())
    wok(d)
    d = dict::set(d, kunci("c"), nilai(3))
    for i in 0..3 { d = dict::set(d, "k" + str(i), nilai(i)) }
    wok(d)
    d["a"] += 5
    d.c *= 2
    wok(d)
    awal()
    var h = {"a": [1], "b": [2]}
    h[K] = h[K] + [ubah()]
    wok(h)
    let q = "a"
    let salin = h[q]
    var lain = h["a"]
    for i in 0..5 { h[q] = h[q].push(i) }
    lain = lain.push(70)
    h.b += [8, 9]
    h["b"] = arr::push(h["b"], 10)
    h["a"] = arr::concat(h["a"], [11])
    wok(salin, lain, h)
    let h2 = h
    h["a"] += [12]
    wok(len(h2["a"]), len(h["a"]))
    var s = S { peta: {"x": []} }
    for i in 0..3 { s.peta["x"] = s.peta["x"].push(i) }
    for k, v in s.peta { s.peta[k] = s.peta[k].push(len(v)) }
    wok(s)
    var c = {"n": [1]}
    c["n"] = c["n"].push("teks")
    wok(c)
}
"#),
    // #1577, #1578: daftar pasangan yang bukan literal, dan `x[i]` atas tuple di dalam nilai bertag.
    ("from_pairs dari nilai, indeks tuple bertag", r#"package main
struct T { pub x: int }
fn balik(d) { return dict::from_pairs(dict::items(d)) }
fn ambil(x, i) { return x[i] }
pub fn main() {
    let d = {"a": 1, "b": 2}
    wok(dict::from_pairs(dict::items(d)), balik(d)["b"])
    let p = [("s", T { x: 4 }), ("t", T { x: 5 })]
    let q = dict::from_pairs(p)
    wok(q["t"].x, len(q))
    var r = [["a", "x"]]
    r = r + [["b", "y"], ["a", "z"]]
    wok(dict::from_pairs(r))
    wok(dict::from_pairs(arr::zip(["x", "y"], [1.5, 2.5])))
    wok(dict::from_pairs(dict::items(d).filter(|x| x[1] > 1)))
    let c = [["a", 1], ("b", 2.5), ("c", [1, 2])]
    let e = dict::from_pairs(c)
    wok(e, e["c"][1], e["b"])
    let s = ("k", 7)
    wok(dict::from_pairs([s, ("m", 8)]))
    let m = [5, ("b", 2.5, [1, 2]), "teks", [8, 9]]
    for _, i in [1, 2, 3] { wok(m[i][0], m[i][-1], ambil(m[i], 1)) }
    let k = m[1]
    let v = k[2]
    wok(v, k.0, typeof(k[1]))
}
"#),
    // #1541: penjaga mengenali nama yang dibayangi (jenis lain, parameter, `for`, nilai fungsi), dan `?` di fungsi yang dipanggil loop.
    ("lokal badan membayangi lokal luar berjenis lain", "package main\nvar SIMPAN: []string = []\nstruct A { pub n: int }\nstruct B { pub s: string }\nimpl A { pub fn m(self) -> int { return self.n } }\nimpl B { pub fn m(self) -> int { tahan(self.s)\n return 1 } }\nfn tahan(s: string) { let f = |x: string| { SIMPAN = SIMPAN + [x] }\n f(s) }\npub fn main() {\n    let x = A { n: 1 }\n    var t = x.m()\n    for i in 0..400 { let x = B { s: \"teks\" + str(i) }\n        t += x.m() }\n    wok(t, len(SIMPAN), SIMPAN[0], SIMPAN[1], SIMPAN[399])\n}\n"),
    ("parameter senama dengan lokal beranotasi di loop", "package main\nvar SIMPAN: []string = []\nstruct A { pub n: int }\nstruct B { pub s: string }\nimpl A { pub fn m(self) -> int { return self.n } }\nimpl B { pub fn m(self) -> int { tahan(self.s)\n return 1 } }\nfn tahan(s: string) { let f = |x: string| { SIMPAN = SIMPAN + [x] }\n f(s) }\nfn g(q: B) -> int { return q.m() }\npub fn main() {\n    var t = 0\n    for i in 0..400 { let q: A = A { n: 1 }\n        t += q.m() + g(B { s: \"teks\" + str(i) }) }\n    wok(t, len(SIMPAN), SIMPAN[0], SIMPAN[1], SIMPAN[399])\n}\n"),
    ("parameter senama dengan var modul berjenis lain", "package main\nvar SIMPAN: []string = []\nstruct A { pub n: int }\nstruct B { pub s: string }\nimpl A { pub fn m(self) -> int { return self.n } }\nimpl B { pub fn m(self) -> int { tahan(self.s)\n return 1 } }\nfn tahan(s: string) { let f = |x: string| { SIMPAN = SIMPAN + [x] }\n f(s) }\nvar q: A = A { n: 1 }\nfn g(q: B) -> int { return q.m() }\npub fn main() {\n    var t = 0\n    for i in 0..400 { t += g(B { s: \"teks\" + str(i) }) }\n    wok(t, len(SIMPAN), SIMPAN[0], SIMPAN[1], SIMPAN[399])\n}\n"),
    ("variabel for membayangi lokal luar berjenis lain", "package main\nvar SIMPAN: []string = []\nstruct A { pub n: int }\nstruct B { pub s: string }\nimpl A { pub fn m(self) -> int { return self.n } }\nimpl B { pub fn m(self) -> int { tahan(self.s)\n return 1 } }\nfn tahan(s: string) { let f = |x: string| { SIMPAN = SIMPAN + [x] }\n f(s) }\npub fn main() {\n    let x = A { n: 1 }\n    var t = x.m()\n    for i in 0..400 { for _, x in [B { s: \"teks\" + str(i) }] { t += x.m() } }\n    wok(t, len(SIMPAN), SIMPAN[0], SIMPAN[1], SIMPAN[399])\n}\n"),
    ("parameter fungsi dan lokal senama dengan fungsi", "package main\nvar SIMPAN: []string = []\nstruct A { pub n: int }\nstruct B { pub s: string }\nimpl A { pub fn m(self) -> int { return self.n } }\nimpl B { pub fn m(self) -> int { tahan(self.s)\n return 1 } }\nfn tahan(s: string) { let f = |x: string| { SIMPAN = SIMPAN + [x] }\n f(s) }\nfn len2(s: string) -> int { tahan(s)\n return 1 }\nfn pakai(len: fn(string) -> int, s: string) -> int { return len(s) }\npub fn main() {\n    var t = 0\n    for i in 0..400 { let len2 = len2(\"a\" + str(i))\n        t += len2 }\n    for i in 0..400 { t += pakai(len2, \"teks\" + str(i)) }\n    wok(t, len(SIMPAN), SIMPAN[0], SIMPAN[1], SIMPAN[399], SIMPAN[400], SIMPAN[799])\n}\n"),
    ("tanya, sebar, larik ulang, Tipe::baru di loop yang dipulihkan", "package main\nstruct P { pub nama: string, pub isi: []string }\nenum G { T(string), Y }\nfn urai(s: string) -> Result<int, string> { if s == \"x\" { return Err(\"galat \" + s) }\n    return Ok(len(s)) }\nfn baris(s: string) -> Result<P, string> { let n = urai(s)?\n    let b: []string = [s + \"-\" + str(n)]\n    return Ok(P { nama: s + \"!\", isi: b.push(\"ekor\" + s) }) }\nfn cari(xs: []string, k: string) -> Option<string> { for _, x in xs { if x == k { return Some(x + \"?\") } }\n    return None }\nfn dua(xs: []string, k: string) -> Option<int> { let v = cari(xs, k)?\n    return Some(len(v)) }\nimpl P { pub fn baru(n: string) -> P { return P { nama: n + \"#\", isi: [n; 3] } }\n    pub fn tambah(self, s: string) -> P { self.isi = self.isi.push(s + self.nama)\n        return self } }\npub fn main() {\n    var simpan: []P = []\n    var galat: []string = []\n    var t = 0\n    for i in 0..3000 {\n        let k = if i % 7 == 0 { \"x\" } else { \"k\" + str(i) }\n        match baris(k) { Ok(p) => { if i % 500 == 1 { simpan = simpan + [p] }\n                t += len(p.isi) }\n            Err(e) => { if i % 700 == 0 { galat = galat + [e + str(i)] } } }\n        match dua([\"a\", k, \"c\"], \"k\" + str(i)) { Some(n) => { t += n }\n            None => { t += 1000 } }\n        let q = P::baru(\"b\" + str(i)).tambah(\"z\")\n        if i % 1000 == 3 { simpan = simpan + [P { nama: \"s\" + str(i), ...q }] }\n    }\n    wok(t, len(simpan), galat)\n    for _, p in simpan { wok(p.nama, p.isi) }\n}\n"),
    // #1537: loop yang menulis `var` modul berpenyangga memboyongnya — langsung, lewat fungsi/rekursi/nilai fungsi, goroutine.
    ("var modul diboyong", "package main\nstruct Simpul { pub nama: string, pub anak: []string, pub peta: dict<int> }\nenum Status { Kosong, Isi(string), Banyak([]string) }\nvar POHON = [Simpul { nama: \"akar\", anak: [\"a\"], peta: {\"x\": 1} }]\nvar ST = Status::Kosong\nvar OPSI: Option<string> = None\nvar CAMPUR = {\"a\": 1, \"b\": \"dua\"}\nvar KUMPUL = [\"k0\", \"k1\", \"k2\"]\nvar ANGKA: []int = []\nvar TUP = (\"a\", 1)\nfn genap(n: int) -> int { if n <= 0 { return 0 }  KUMPUL = arr::push(KUMPUL, \"g\" + str(n)); return ganjil(n - 1) }\nfn ganjil(n: int) -> int { if n <= 0 { return 1 }  ST = Status::Isi(\"st\" + str(n)); return genap(n - 1) }\nfn baca() -> string { return match ST { Status::Kosong => \"kosong\", Status::Isi(s) => s, Status::Banyak(b) => str(b) } }\npub fn main() {\n    let n = 6000\n    var luar = \"luar\"\n    var kotak: []string = []\n    for i in 0..n {\n        let r = genap(i % 5 + 1)\n        if len(KUMPUL) > 40 { KUMPUL = KUMPUL[30:] }\n        if i % 3 == 0 { ST = Status::Banyak([\"q\" + str(i), str::repeat(\"w\", i % 40)]) }\n        OPSI = Some(\"op\" + str(i))\n        CAMPUR[\"a\"] = \"teks\" + str(i)\n        CAMPUR[\"c\" + str(i % 7)] = i\n        ANGKA = arr::push(ANGKA, i)\n        if len(ANGKA) > 5000 { ANGKA = ANGKA[4990:] }\n        TUP = (\"t\" + str(i), r)\n        POHON[0].nama = \"akar\" + str(i)\n        POHON[0].peta[\"k\" + str(i % 9)] = i\n        if i % 500 == 0 {\n            POHON = arr::push(POHON, Simpul { nama: \"s\" + str(i), anak: [\"c\" + str(i)], peta: {\"y\": i} })\n            if len(POHON) > 6 { POHON = [POHON[0], POHON[5]] }\n            luar = LUARKAN(i)\n            kotak = arr::push(kotak, KUMPUL[0])\n            wok(i, baca(), OPSI, CAMPUR, len(ANGKA), TUP, luar, KUMPUL[1:3])\n        }\n    }\n    wok(POHON)\n    wok(kotak)\n    wok(arr::sum(ANGKA), ANGKA[0])\n}\nfn LUARKAN(i: int) -> string { return KUMPUL[len(KUMPUL) - 1] + TUP.0 }\n"),
    ("var modul diboyong di antara goroutine", "package main\nvar LOG = \"awal\"\nvar RIWAYAT = [\"a\"]\nfn tulis(i: int) { LOG = \"log\" + str(i) + str::repeat(\"q\", 300); RIWAYAT[0] = \"r\" + str(i) + str::repeat(\"e\", 20) }\nfn pembaca(c: chan string, n: int) {\n    var simpan = \"\"\n    for i in 0..n {\n        let x = <-c\n        simpan = RIWAYAT[0]\n        let y = LOG\n        time::sleep_ms(0)\n        if len(y) < 4 || y[0:3] != \"log\" { wok(\"RUSAK\", y) }\n        if simpan[0:1] != \"r\" { wok(\"RUSAK s\", simpan) }\n    }\n    wok(\"pembaca\", len(simpan))\n}\npub fn main() {\n    let n = 1500\n    let c: chan string = make_chan(string, 4)\n    tulis(0)\n    spawn { pembaca(c, n / 10) }\n    for i in 0..n {\n        tulis(i)\n        if i % 10 == 0 { c <- LOG }\n    }\n    time::sleep_ms(50)\n    wok(LOG[0:9], RIWAYAT[0][0:6])\n    for i in 0..n * 5 { tulis(i) }\n    wok(LOG[0:9], RIWAYAT[0][0:6])\n}\n"),
    ("var modul diboyong selagi nilai lamanya dipegang", "package main\nvar XS = [\"a0\", \"a1\", \"a2\", \"a3\"]\nvar TEKS = \"mula\"\nfn ubah(i: int, j: int) -> string { XS[(i + 1) % 4] = \"baru\" + str(i) + \"-\" + str(j) + str::repeat(\"z\", 500); TEKS = \"t\" + str(j) + str::repeat(\"u\", 90); return TEKS }\nfn lewat(f: fn(int, int) -> string, i: int, n: int) -> string { var a = \"\"; for j in 0..n { a = f(i, j) } return a }\npub fn main() {\n    let pegang = XS\n    let lama = TEKS\n    for i, s in XS {\n        let sebelum = TEKS\n        for j in 0..3000 { let x = ubah(i, j); if len(x) < 2 { wok(\"rusak\") } }\n        XS = arr::push(XS, \"tambah\" + str(i))\n        wok(i, len(s), s[0:2], sebelum[0:3], len(XS), lewat(ubah, i, 2500)[0:6])\n    }\n    wok(pegang, lama, XS[4:], TEKS[0:6])\n}\n"),
    // #1535: badan lapis `fs::`/`env::` diperiksa Juru Kunci — loop berkas yang dipulihkan, pembawa dari `fs::read`.
    ("loop fs dan env yang dipulihkan", "package main\npub fn main() {\n    let d = fs::temp_dir() + \"/jrg_fsjk_\" + str(env::args().len())\n    fs::mkdir(d)\n    var simpan: []string = []\n    var t = 0\n    for i in 0..400 {\n        let f = fs::join(d, \"b\" + str(i % 7) + \".txt\")\n        fs::write(f, str::repeat(\"x\", 100 + i % 50) + str(i))\n        let isi = fs::read(f)\n        if fs::exists(f) && fs::is_file(f) { t += len(isi) + fs::size(f) }\n        let baris = fs::read_lines(f)\n        t += len(baris)\n        if i % 97 == 0 { simpan = simpan.push(str::substr(isi, len(isi) - 4, 4)) }\n        let h = env::get(\"HOME\")\n        if h.is_some() { t += 1 }\n        t += len(fs::basename(f)) + len(fs::dirname(f)) - len(d)\n    }\n    var n = 0\n    for _, x in fs::ls(d) { n += 1 }\n    for k in 0..7 { fs::delete(fs::join(d, \"b\" + str(k) + \".txt\")) }\n    fs::rmdir(d)\n    wok(str::join(simpan, \",\"), t, n, fs::exists(d))\n}\n"),
    // #1534 (E5a): wilayah pribadi — return hasil putaran (diadopsi), break, break/continue berlabel, cincin goroutine.
    ("wilayah pribadi goroutine bergiliran", "package main\nfn cari(k: int, n: int) -> string {\n    for i in 0..n {\n        let s = str::repeat(\"r\", 200) + str(k * 100000 + i)\n        if fs::exists(\"/tidak/ada/\" + s) { return \"?\" }\n        if i == n - 3 { return s + \"#\" + str(k) }\n    }\n    return \"-\"\n}\nfn kumpul(k: int) -> []string {\n    var a: []string = []\n    for i in 0..300 {\n        let s = \"k\" + str(k) + \"_\" + str(i) + str::repeat(\"z\", 100)\n        if !fs::exists(s) { a = a.push(str::substr(s, 0, 8)) }\n    }\n    return a\n}\npub fn main() {\n    let hasil = make_chan(string, 8)\n    for k in 0..4 {\n        spawn {\n            var simpan: []string = []\n            var t = 0\n            for ulang in 0..30 {\n                let r = cari(k, 200 + ulang)\n                if ulang % 6 == 0 { simpan = simpan.push(r) }\n                var j = 0\n                'luar: for x in 0..50 {\n                    for y in 0..20 {\n                        let s = str::repeat(\"y\", 150) + str(x * y)\n                        if fs::exists(s) { t -= 1000 }\n                        t += len(s) % 7\n                        if y == 15 && x % 4 == 0 { continue 'luar }\n                        if x == 45 { break 'luar }\n                    }\n                    j += 1\n                }\n                for x in 0..40 {\n                    let s = str(x) + str::repeat(\"b\", 300)\n                    if x == 33 { break }\n                    if !fs::exists(s) { t += 1 }\n                }\n                t += j\n            }\n            let a = kumpul(k)\n            var h = \"\"\n            for _, s in simpan { h = h + str::substr(s, 200, 12) + \",\" }\n            hasil <- (str(k) + \":\" + str(t) + \":\" + str(len(a)) + \":\" + a[299] + \":\" + h)\n        }\n    }\n    var semua: []string = []\n    for k in 0..4 { semua = semua.push(<- hasil) }\n    semua = arr::sort(semua)\n    for _, s in semua { wok(s) }\n}\n"),
    ("cincin goroutine lewat channel", "package main\npub fn main() {\n    let a = make_chan(int, 1)\n    let b = make_chan(int, 1)\n    let c = make_chan(int, 1)\n    let selesai = make_chan(int, 3)\n    spawn { var t = 0\n        for i in 0..3000 { let s = str::repeat(\"a\", 400) + str(i)\n            let x = <- a\n            t += len(s) + x\n            b <- (x + 1) }\n        selesai <- t }\n    spawn { var t = 0\n        for i in 0..3000 { let s = str::repeat(\"b\", 400) + str(i)\n            let x = <- b\n            t += len(s) + x\n            c <- (x + 1) }\n        selesai <- t }\n    spawn { var t = 0\n        for i in 0..3000 { let s = str::repeat(\"c\", 400) + str(i)\n            let x = <- c\n            t += len(s) + x\n            if i < 3000 - 1 { a <- (x % 5) } }\n        selesai <- t }\n    a <- 0\n    var t = 0\n    for k in 0..3 { t += <- selesai }\n    wok(t)\n}\n"),
    // #1533: titik di awal chunk dipakai ulang — loop bersarang, pembawa, nilai lama dibaca ulang sesudah luapan.
    ("putaran yang meluap chunk", "package main\nstruct R { pub k: int, pub s: string }\nfn isi(n: int, i: int) -> []string {\n    var a: []string = []\n    for j in 0..n { a = a.push(str::repeat(\"w\", 800) + str(i * 1000 + j)) }\n    return a\n}\npub fn main() {\n    var simpan: []R = []\n    var total = 0\n    for i in 0..40 {\n        for k in 0..3 {\n            let a = isi(600 + (i % 4) * 400 + k * 100, i)\n            total += len(a) + len(a[len(a) - 1])\n        }\n        var b: []string = []\n        for j in 0..(900 + (i % 3) * 700) { b = b.push(str::repeat(\"v\", 700) + str(j)) }\n        total += len(b)\n        if i % 7 == 0 { simpan = simpan.push(R { k: i, s: str::repeat(\"s\", 2000) + str(i) }) }\n        var c = \"\"\n        for j in 0..1500 { c = c + str::repeat(\"c\", 600) + str(j)\n            if len(c) > 900000 { c = str::substr(c, 0, 10) } }\n        total += len(c)\n    }\n    var h = \"\"\n    for _, r in simpan { h = h + str(r.k) + \":\" + str(len(r.s)) + \":\" + str::substr(r.s, 2000, 3) + \";\" }\n    wok(h)\n    wok(total)\n}\n"),
    // #1532: pesan channel bersalinan sendiri — teks, larik diubah penerima, struct, dict diubah pengirim, closure
    // (kirim-asli), select, try_*; loop kirim/terima yang dipulihkan; penyangga channel yang tumbuh.
    ("pesan channel berbagai jenis", "package main\nstruct Q { pub nama: string, pub xs: []int }\nstruct P { pub q: Q, pub t: (string, int) }\npub fn main() {\n    let ct = make_chan(string, 4)\n    let cl = make_chan([]int, 0)\n    let cp = make_chan(P, 2)\n    let cd = make_chan(dict<string, string>, 1)\n    let cf = make_chan(fn(int) -> int, 1)\n    let selesai = make_chan(string, 1)\n    spawn {\n        var simpan: []string = []\n        var total = 0\n        for i in 0..2000 { let m = <- ct\n            if i % 400 == 0 { simpan = simpan.push(m) }\n            total += len(m) }\n        var larik: [][]int = []\n        for i in 0..300 { var a = <- cl\n            a[0] = a[0] + 1000\n            if i % 100 == 0 { larik = larik.push(a) }\n            total += len(a) }\n        for i in 0..300 { let p = <- cp\n            total += len(p.q.nama) + p.q.xs[1] + p.t.1 }\n        let d = <- cd\n        let f = <- cf\n        selesai <- (str::join(simpan, \"|\") + \"#\" + str(total) + \"#\" + str(larik) + \"#\" + d[\"k\"] + \"#\" + str(f(5)))\n    }\n    var asal: []int = [0, 1]\n    for i in 0..2000 { ct <- (str::repeat(\"p\", 30) + str(i)) }\n    for i in 0..300 { asal = [i, i * 2]\n        cl <- asal\n        asal[0] = -1 }\n    for i in 0..300 { cp <- P { q: Q { nama: \"n\" + str(i), xs: [i, i % 7] }, t: (\"t\", i % 3) } }\n    var dd: dict<string, string> = dict::new()\n    dd[\"k\"] = \"nilai\" + str(42)\n    cd <- dd\n    dd[\"k\"] = \"diubah\"\n    let kali = 3\n    cf <- |x| x * kali\n    wok(<- selesai)\n    let cs = make_chan(string, 1)\n    var catat: []string = []\n    for i in 0..50 {\n        select {\n            case cs <- (\"s\" + str(i)): { catat = catat.push(\"kirim\" + str(i)) }\n            case v := <-cs: { catat = catat.push(\"terima\" + v) }\n        }\n    }\n    let ct2 = make_chan(string, 1)\n    var coba: []string = []\n    for i in 0..10 {\n        match ct2.try_send(\"c\" + str(i)) { Ok(_) => { coba = coba.push(\"ok\" + str(i)) }, Err(e) => { coba = coba.push(\"penuh\") } }\n        if i % 3 == 0 { match ct2.try_recv() { Ok(v) => { coba = coba.push(\"dapat\" + v) }, Err(e) => {} } }\n    }\n    wok(len(catat), catat[0], catat[49], str::join(coba, \",\"))\n}\n"),
    ("produsen dan konsumen channel dipulihkan", "package main\nstruct M { pub id: int, pub isi: string, pub xs: []int }\npub fn main() {\n    let c = make_chan(M, 8)\n    let u = make_chan(string, 0)\n    let selesai = make_chan(string, 2)\n    spawn {\n        var simpan: []M = []\n        var t = 0\n        for i in 0..5000 {\n            let m = <- c\n            t += len(m.isi) + m.xs[1]\n            if i % 625 == 0 { simpan = simpan.push(m) }\n        }\n        var s = \"\"\n        for _, m in simpan { s = s + str(m.id) + \":\" + str::substr(m.isi, len(m.isi) - 4, 4) + \";\" }\n        selesai <- (s + \"#\" + str(t))\n    }\n    spawn {\n        var akhir = \"\"\n        var n = 0\n        for i in 0..1250 {\n            let x = <- u\n            n += len(x)\n            if i % 250 == 249 { akhir = akhir + x + \",\" }\n        }\n        selesai <- (akhir + \"#\" + str(n))\n    }\n    for i in 0..5000 {\n        c <- M { id: i, isi: str::repeat(\"z\", 200) + str(i), xs: [i % 5, i % 9] }\n        if i % 4 == 0 { u <- (\"u\" + str(i)) }\n    }\n    var hasil = [<- selesai, <- selesai]\n    hasil = arr::sort(hasil)\n    wok(hasil[0])\n    wok(hasil[1])\n}\n"),
    ("penyangga channel tumbuh di loop yang dipulihkan", "package main\nstruct M { pub id: int, pub isi: string }\npub fn main() {\n    let c = make_chan(M, 64)\n    let t = make_chan(string, 33)\n    let selesai = make_chan(string, 2)\n    spawn {\n        var simpan: []string = []\n        var n = 0\n        for i in 0..5000 {\n            let m = <- c\n            n += len(m.isi) + m.id % 7\n            if i % 1000 == 0 { simpan = simpan.push(m.isi) }\n        }\n        selesai <- (str::join(simpan, \",\") + \"#\" + str(n))\n    }\n    spawn {\n        var n = 0\n        var akhir = \"\"\n        for i in 0..2000 { let s = <- t\n            n += len(s)\n            akhir = s }\n        selesai <- (akhir + \"#\" + str(n))\n    }\n    for i in 0..5000 {\n        c <- M { id: i, isi: \"m\" + str(i) + str::repeat(\"y\", 40) }\n        if i % 5 < 2 { t <- (\"t\" + str(i)) }\n    }\n    var h = [<- selesai, <- selesai]\n    h = arr::sort(h)\n    wok(str::substr(h[0], 0, 120))\n    wok(h[1])\n}\n"),
    // Lantai per korutin: empat korutin dengan loop yang dipulihkan dan titik giliran, pembawa masing-masing utuh.
    ("empat korutin bergiliran dengan pembawa masing-masing", "package main\nfn kerja(id: int, keluar: chan string) {\n    var acc = \"k\" + str(id) + \":\"\n    var t = 0.0\n    for i in 0..1500 {\n        let z = wokwok::zeros(2)\n        t = t + wokwok::sum(z) + 1.0\n        acc = acc + str((i * 3 + id) % 10)\n    }\n    keluar <- (acc + \"#\" + str(t))\n}\npub fn main() {\n    let keluar = make_chan(string, 4)\n    for g in 0..3 { spawn { kerja(g, keluar) } }\n    var saya = \"m:\"\n    var t = 0.0\n    for i in 0..1500 {\n        let z = wokwok::zeros(2)\n        t = t + wokwok::sum(z) + 1.0\n        saya = saya + str(i % 10)\n    }\n    var semua: []string = [saya + \"#\" + str(t)]\n    for g in 0..3 { semua = semua.push(<- keluar) }\n    semua = arr::sort(semua)\n    var cek = 0\n    for _, s in semua { for _, c in s { cek = (cek * 31 + int(c)) % 1000003 } }\n    wok(len(semua), cek, str::substr(semua[0], 0, 12), str::substr(semua[3], len(semua[3]) - 10, 10))\n}\n"),
    // #1531: catatan korutin dilepas dan dipakai ulang — status panik tiap goroutine/Task tetap miliknya sendiri.
    ("puluhan goroutine dan Task dengan galat tertangkap", "package main\nfn kerja(i: int) -> int {\n    if i % 7 == 0 { let a = [1, 2]\n        return a[i] }\n    return i * 2\n}\npub fn main() {\n    let c = make_chan(string, 8)\n    var gagal = 0\n    var jumlah = 0\n    for i in 0..60 {\n        spawn {\n            let r = tangkap(|| kerja(i))\n            match r { Ok(v) => { c <- \"ok\" + str(v % 10) }, Err(g) => { c <- \"err\" + str(g.baris) } }\n        }\n        let m = <- c\n        if str::starts_with(m, \"err\") { gagal += 1 } else { jumlah += len(m) }\n    }\n    var tg = 0\n    for i in 0..40 {\n        let t = Task::spawn(|| kerja(i))\n        let r = tangkap(|| task::join(t))\n        match r { Ok(v) => { tg += v % 3 }, Err(g) => { tg += 1000 } }\n    }\n    let f = Future::new(|x| kerja(x), 14)\n    let rf = tangkap(|| future::await(f))\n    wok(gagal, jumlah, tg)\n    match rf { Ok(v) => wok(\"ok\", v), Err(g) => wok(\"err\", g.baris, str::contains(g.pesan, \"batas\") || str::contains(g.pesan, \"bounds\")) }\n}\n"),
    // #1530: teks hasil jembatan (json atas struct, crypto) di arena, dibawa melewati pemulihan/evakuasi.
    ("crypto dan json lewat jembatan di loop yang dipulihkan", "package main\nstruct R { pub a: int, pub b: string, pub xs: []int }\npub fn main() {\n    var simpan: []string = []\n    var hash = \"\"\n    var total = 0\n    for i in 0..6000 {\n        let j = json::stringify(R { a: i, b: \"x\" + str(i), xs: [i % 3, 7] })\n        total = total + len(j)\n        if i % 2000 == 0 { simpan = simpan.push(j) }\n        let h = crypto::sha256(\"data\" + str(i))\n        if i % 3000 == 0 { hash = hash + str::substr(h, 0, 8) + \";\" }\n        let b = crypto::base64_encode(\"isi\" + str(i))\n        total = total + len(b)\n        let p = json::parse(\"{\\\"k\\\": [\" + str(i) + \", 2]}\")\n        total = total + len(json::stringify(p))\n    }\n    let g = tangkap(|| json::parse(\"{rusak\"))\n    wok(total, len(simpan), simpan[1], simpan[2])\n    wok(hash)\n    match g { Ok(v) => wok(\"ok\", v), Err(e) => wok(\"err\", e.baris, e.pesan) }\n}\n"),
    // #1529: HOF berantai, re::, push atas lokal badan — hasilnya dibawa melewati pemulihan/evakuasi arena.
    ("HOF, re:: dan push lokal di loop yang dipulihkan", "package main\npub fn main() {\n    let xs = range(0, 30)\n    var simpan: []string = []\n    var kumpul: [][]int = []\n    var jumlah = 0\n    var re_hasil = \"\"\n    for i in 0..20000 {\n        let ys = xs.map(|x| x * (i % 7)).filter(|x| x % 2 == 0)\n        jumlah = jumlah + len(ys) + ys.reduce(|a, b| a + b, 0) % 11\n        var a: []int = [i % 3]\n        a = a.push(i % 5)\n        a = a.push(len(ys))\n        if i % 2500 == 0 { kumpul = kumpul.push(a) }\n        if re::test(\"^[0-9]+7$\", str(i)) { jumlah = jumlah + 1 }\n        let ganti = re::replace_all(\"[0-9]\", \"n\" + str(i), \"#\")\n        if i % 4000 == 0 { re_hasil = re_hasil + ganti + \"|\" + str(re::find_all(\"[0-9]+\", \"a1b22c\" + str(i))) + \";\" }\n        let nama = ys.map(|x| \"v\" + str(x))\n        if i % 3000 == 0 { simpan = simpan.push(str::join(nama, \",\")) }\n    }\n    wok(jumlah, len(simpan), simpan[3], len(kumpul), kumpul[7])\n    wok(re_hasil)\n}\n"),
    // #1528: loop yang dipulihkan memanggil jembatan selagi goroutine/Task mengalokasi — memori mereka utuh.
    ("goroutine mengalokasi selagi loop yang dipulihkan memanggil jembatan", "package main\npub fn main() {\n    let hasil = make_chan(string, 10)\n    spawn {\n        var s = \"\"\n        for i in 0..3000 { s = s + \"g\" + str(i % 10) }\n        hasil <- s\n    }\n    var n = 0.0\n    for i in 0..2000 {\n        let z = wokwok::zeros(4)\n        n = n + wokwok::sum(z) + 1.0\n    }\n    let s = <- hasil\n    var cek = 0\n    for _, c in s { cek = (cek * 31 + int(c)) % 1000003 }\n    wok(n, len(s), cek, str::substr(s, 0, 12))\n}\n"),
    ("goroutine dan Task bergantian selagi loop yang dipulihkan memanggil jembatan", "package main\nfn kerja(id: int, keluar: chan string, jeda: chan int) {\n    var s = \"w\" + str(id) + \":\"\n    for i in 0..400 {\n        s = s + str((i * 7 + id) % 10)\n        if i % 50 == 0 { jeda <- i }\n    }\n    keluar <- s\n}\npub fn main() {\n    let keluar = make_chan(string, 8)\n    let jeda = make_chan(int, 1000)\n    for g in 0..4 { spawn { kerja(g, keluar, jeda) } }\n    let t = Task::spawn(|| { var x = \"\"\n        for i in 0..300 { x = x + \"t\" + str(i % 10) }\n        return x })\n    var n = 0.0\n    for i in 0..3000 {\n        let z = wokwok::zeros(3)\n        n = n + wokwok::sum(z) + 1.0\n    }\n    var semua: []string = []\n    for g in 0..4 { semua = semua.push(<- keluar) }\n    semua = arr::sort(semua)\n    var cek = 0\n    for _, s in semua { for _, c in s { cek = (cek * 31 + int(c)) % 1000003 } }\n    let tx = task::join(t)\n    for _, c in tx { cek = (cek * 31 + int(c)) % 1000003 }\n    wok(n, len(semua), cek, str::substr(semua[0], 0, 10), str::substr(tx, 0, 8))\n}\n"),
    // #1527: hasil builtin jembatan mini dibawa variabel luar melewati pemulihan/evakuasi arena.
    ("hasil url/toml/semver/escape_html dibawa melewati pemulihan arena", "package main\npub fn main() {\n    var hosts: []string = []\n    var d: dict<string, string> = dict::new()\n    var gab = \"\"\n    var n = 0\n    for i in 0..6000 {\n        let u = \"https://h\" + str(i % 97) + \".example.com/p/\" + str(i) + \"?q=\" + str::repeat(\"x\", 40)\n        let r = url::parse(u).unwrap_or(dict {})\n        let h = str(r[\"host\"])\n        if i % 1000 == 0 { hosts = hosts.push(h) }\n        if i % 500 == 0 { d[\"k\" + str(i)] = str(r[\"jalur\"]) }\n        let t = toml::parse(\"a = \" + str(i) + \"\\nb = \\\"s\" + str(i) + \"\\\"\").unwrap_or(dict {})\n        n = n + len(str(t[\"b\"]))\n        if i % 3000 == 0 { gab = gab + dok::escape_html(\"<\" + h + \">\") + \";\" }\n        let v = semver::parse(\"1.\" + str(i % 10) + \".3\")\n        if i % 4000 == 0 { gab = gab + str(v) + \"|\" }\n    }\n    let j = dok::json_decode(\"{\\\"x\\\": [1, 2, 3]}\")\n    wok(len(hosts), hosts[0], hosts[5], len(dict::keys(d)), d[\"k5500\"], n)\n    wok(gab)\n    wok(j)\n}\n"),
    // `arr::push`/`concat` atas `var` modul / tangkapan yang ditulis argumen sesudahnya: yang didorong nilai LAMA.
    ("arr::push dan concat menyalin koleksi yang ditulis argumen sesudahnya", "package main\nvar A = [1]\nfn ubah() { A[0] = 55; return [8] }\npub fn main() {\n A = A + ubah()\n wok(A)\n A = arr::push(A, ubah())\n wok(A)\n A = arr::concat(A, ubah())\n wok(A)\n var b = [1, 2]\n let f = || { b[0] = 77; return 3 }\n b = arr::push(b, f())\n wok(b)\n}\n"),
    // #1523: field larik (bertag, teks, bersarang) tumbuh melewati banyak evakuasi; salinan lama dan cabang utuh.
    ("evakuasi larik field berkapasitas", "package main\nstruct Q { pub isi: array, pub nama: []string, pub dalam: [][]int }\nfn h(s: string) -> uint {\n    var x: uint = 1469598103934665603\n    for i, c in s { x = math::wrap_mul(x ^ uint(int(c) + i), 1099511628211) }\n    return x\n}\npub fn main() {\n    var q = Q { isi: [], nama: [], dalam: [[]] }\n    var simpan: []Q = []\n    var cek: uint = 0\n    for i in 0..12000 {\n        if i % 3 == 0 { q.isi += [i] } else if i % 3 == 1 { q.isi += [\"s\" + str(i)] } else { q.isi += [[i, i + 1]] }\n        q.nama = q.nama.push(str::repeat(\"n\", i % 7) + str(i))\n        q.dalam[0] = q.dalam[0].push(i)\n        let sampah = str::repeat(\"z\", 120) + str(i)\n        cek = math::wrap_add(cek, uint(len(sampah)))\n        if i % 5000 == 4999 { simpan = simpan.push(q) }\n        if i % 7000 == 6999 {\n            let lama = q\n            q.nama = q.nama.push(\"cabang\")\n            cek = math::wrap_add(cek, uint(len(lama.nama) * 3 + len(q.nama)))\n        }\n    }\n    var t: uint = 0\n    for _, s in simpan { t = math::wrap_add(t, uint(len(s.isi) + len(s.nama) + len(s.dalam[0])))\n        t = math::wrap_add(t, h(s.nama[len(s.nama) - 1]))\n        t = math::wrap_add(t, h(str(s.isi[len(s.isi) - 1]))) }\n    wok(len(q.isi), len(q.nama), len(q.dalam[0]), q.isi[11999], q.isi[11998], q.nama[11999], cek, t)\n    wok(q.isi[1], q.isi[2], q.dalam[0][5432], h(str::join(q.nama, \",\")))\n}\n"),
    // `X = X.push(..)` atas field/elemen/larik struct lewat jalur `arr::push`: salinan sebelumnya utuh, sasaran beda tidak.
    ("push bentuk method atas field, elemen dan larik struct", "package main\nstruct T { pub a: int, pub s: string }\nstruct B { pub xs: []int, pub ts: []T }\nfn idx() -> int { return 0 }\npub fn main() {\n    var b = B { xs: [], ts: [] }\n    for i in 0..4 { b.xs = b.xs.push(i)\n        b.ts = b.ts.push(T { a: i, s: str(i) }) }\n    b.xs = b.xs.concat([9, 8])\n    wok(b.xs, len(b.ts), b.ts[3].s)\n    var a: [][]int = [[], [1]]\n    let k = 1\n    for i in 0..3 { a[0] = a[0].push(i)\n        a[k] = a[k].push(i * 10) }\n    wok(a)\n    var xs: []T = []\n    for i in 0..3 { xs = xs.push(T { a: i, s: \"t\" + str(i) }) }\n    let salin = xs\n    xs = xs.push(T { a: 99, s: \"z\" })\n    wok(len(salin), len(xs), xs[3].s, salin[2].s)\n    var m: [][]int = [[1], [2]]\n    m[0] = m[1].push(5)\n    wok(m)\n    var q: []string = [\"a\"]\n    q = q.push(\"b\").push(\"c\")\n    wok(q)\n}\n"),
    // #1522: fungsi global yang dibayangi `let` di blok lain tetap diperiksa penjaga arena.
    ("fungsi global terbayang di blok lain sebagai callback", "package main\nvar bocor = \"\"\nfn kotor(s: string) { bocor = s }\nfn jalankan(f: fn(string)) {\n    for i in 0..5 {\n        let s = \"AAAAAAAAAAAAAAAA\" + str(i)\n        f(s)\n    }\n}\nfn main() {\n    if false { let kotor = 1\n        wok(kotor) }\n    jalankan(kotor)\n    let timpa = \"XXXXXXXXXXXXXXXXXXXXXXXX\" + str(999)\n    wok(\"v4_bocor:\", bocor, \"timpa:\", timpa)\n}\n"),
    // AGI-20261215-01 (#1515): closure menulis nama luar yang dibayangi di blok anak / di dalam templat.
    ("closure menulis nama luar terbayang di blok anak", "fn jalankan(f: fn(string)) {\n    for i in 0..5 {\n        let s = \"AAAAAAAAAAAAAAAA\" + str(i)\n        f(s)\n    }\n}\n\nfn main() {\n    var bocor = \"\"\n    let simpan = |s: string| {\n        bocor = s\n        if false { let bocor = \"\" }\n    }\n    jalankan(simpan)\n    let timpa = \"XXXXXXXXXXXXXXXXXXXXXXXX\" + str(999)\n    wok(\"v1_bocor:\", bocor, \"timpa:\", timpa)\n}\n"),
    ("closure menulis nama luar di dalam templat", "fn jalankan(f: fn(string) -> string) {\n    for i in 0..5 {\n        let s = \"AAAAAAAAAAAAAAAA\" + str(i)\n        let _ = f(s)\n    }\n}\n\nfn main() {\n    var bocor = \"\"\n    let simpan = |s: string| -> string {\n        «${ { bocor = s; \"\" } }»\n    }\n    jalankan(simpan)\n    let timpa = \"XXXXXXXXXXXXXXXXXXXXXXXX\" + str(999)\n    wok(\"v2_bocor:\", bocor, \"timpa:\", timpa)\n}\n"),
    // AGI-20261215-06: `let .. else` dengan pengikat berhuruf kapital dan pola `|` (dulu membaca nama luar `99`).
    ("let-else: pengikat kapital dan alternatif",
     "package main\nenum E { A(int), B(int), K }\nfn f(o: Option<int>) -> int { let Some(X) = o else { return -1 }\n return X }\nfn g(e: E) -> int { let x = 99\n let E::A(x) | E::B(x) = e else { return -1 }\n return x }\npub fn main() { let X = 99\n wok(f(Some(42)), X, f(None), g(E::B(7)), g(E::K)) }"),
    // Teks berkapasitas: cabang dari versi lama, potongan, dua pengumpul, evakuasi (sampah > 1 MiB).
    ("teks berkapasitas di bawah tekanan", "package main\nfn h(s: string) -> uint {\n    var x: uint = 1469598103934665603\n    for i, c in s { x = math::wrap_mul(x ^ uint(int(c) + i), 1099511628211) }\n    return x\n}\npub fn main() {\n    var seed: uint = 12345\n    var a = \"a\" + str(1)\n    var b = \"b\" + str(2)\n    var simpan: []string = []\n    var n = 0\n    for i in 0..40000 {\n        seed = math::wrap_add(math::wrap_mul(seed, 6364136223846793005), 1442695040888963407)\n        let r = int((seed >> 33) % 9)\n        if r == 0 { a = a + \"x\" }\n        else if r == 1 { b = b + str(i % 10) }\n        else if r == 2 { a += str::upper(\"q\") }\n        else if r == 3 { let lama = a\n            a = a + \"y\"\n            let cabang = lama + \"Z\"\n            n = n + len(cabang) + int(h(str::substr(cabang, len(cabang) - 3, 3)) % 7) }\n        else if r == 4 { if i % 97 == 0 { simpan = simpan.push(a) } }\n        else if r == 5 { let t = str::repeat(\"g\", 200) + str(i)\n            n = n + len(t) }\n        else if r == 6 { b = b + a[len(a) - 1] }\n        else if r == 7 { let p = str::substr(b, 0, len(b) / 2)\n            b = p + b }\n        else { a = a + \",\" + str(i) }\n        if len(b) > 5000 { b = str::substr(b, 0, 100) }\n    }\n    var tot: uint = 0\n    for _, s in simpan { tot = math::wrap_add(tot, h(s)) }\n    wok(len(a), len(b), n, h(a), h(b), len(simpan), tot)\n    var c = \"\"\n    for j in 0..300 {\n        for k in 0..50 { c = c + str(k % 10) }\n        let tmp = str::repeat(\"w\", 5000)\n        n = n + len(tmp)\n    }\n    wok(len(c), h(c), n)\n}\n"),
    ("sambungan dua operand dengan str(bulat), += dan nama str milik program",
     "package main\nvar g = \"m\"\nfn naik(x: int) -> int { return x + 1 }\npub fn main() {\n var s = \"a\"\n let t = s\n s = s + str(-5)\n s += str(-9223372036854775807 - 1)\n let u = s\n s += str(0)\n s = s + str(naik(1))\n s += str(2.5)\n g += str(3)\n let xs = [10, 20]\n s += str(xs[1] * 2 % 7)\n wok(s, t, u, g, len(s))\n var k = \"z\"\n for i in 0..3 { let lama = k\n k += str(i)\n wok(lama, k) }\n}\n"),
    // `[x; N]` besar: dulu N pasang getelementptr+store dan salinan larik sebagai satu nilai SSA — clang dibunuh.
    ("larik ulang besar terkompilasi dan disalin utuh", "package main\npub fn main() {\n var a = [0; 50000]\n for i in 0..50000 { a[i] = a[i] + i % 13 }\n let b = [7; 300]\n var c = b\n c[299] = 1\n wok(a[49999], len(a), b[299], c[299], c[0], len(c))\n}\n"),
    // Temuan Bayu 2026-12-14: `str(x)` lewat kait `to_string` seperti tiap jalur tampil (dulu `Display` polos di acuan).
    ("str memakai kait to_string, juga bersarang", "package main\nstruct T { pub n: int }\nimpl T {\n pub fn to_string(self) -> string { return \"T\" + str(self.n) }\n}\npub fn main() {\n let t = T { n: 1 }\n wok(t, str(t), fmt::sprint(t), \"x\" + t, [t], str([t, t]), len(str(t)))\n}\n"),
    // Temuan Bayu 2026-12-14: modus seri dijawab nilai terkecil, apa pun urutan datanya.
    ("dok::stat_mode seri tidak bergantung urutan", "package main\npub fn main() {\n wok(dok::stat_mode([1, 2, 2, 3, 3]), dok::stat_mode([3, 3, 2, 2]), dok::stat_mode([5, 1, 5, 1, 9]))\n}\n"),
    // AGI-20261203-08: NUL di pola `re::` dan isi `crypto::` adalah data; LLVM dulu menolaknya lewat penjaga jalur `jrg_os`
    // dengan kalimat kosong.
    ("re:: dan crypto:: atas teks ber-NUL", "package main\npub fn main() {\n wok(re::match_str(\"a\\x00b\", \"a\\x00b\"))\n wok(re::find_all(\"\\x00\", \"x\\x00y\\x00\").len())\n wok(crypto::sha256(\"a\\x00b\"))\n}\n"),
    // AGI-20261203-16: sub-pola literal atas field privat di modul pemiliknya — `--vm`/`--jit` dulu menolaknya sendirian.
    ("pola: sub-pola literal atas field privat di modul pemiliknya", "package main\nstruct Brankas {\n pub label: string,\n pin: int,\n}\nimpl Brankas {\n fn buat() -> Brankas { return Brankas { label: \"utama\", pin: 1337 } }\n}\npub fn main() {\n let b = Brankas::buat()\n wok(match b { Brankas { pin: 1337 } => \"cocok\", _ => \"tidak\" })\n wok(match b { Brankas { pin: 7 } => \"cocok\", _ => \"tidak\" })\n}\n"),
    // AGI-20261203-16, sisi positif: pola atas field privat di method tipenya (dan turunannya), field `pub` dari luar.
    ("pola: field privat dari method sendiri dan turunan", r#"package main
struct Brankas {
    pub label: string,
    pin: int,
}
impl Brankas {
    fn buat() -> Brankas { return Brankas { label: "utama", pin: 1337 } }
    fn cocok(self, n: int) -> bool {
        let Brankas { pin: p } = self
        match self {
            Brankas { pin: 1337 } => p == n,
            _ => false,
        }
    }
}
struct Anak: Brankas { warna: string }
impl Anak {
    fn intip(self) -> int { let Anak { pin: q, .. } = self
        return q }
}
pub fn main() {
    let b = Brankas::buat()
    let Brankas { label: l, .. } = b
    let m = match b { Brankas { label: "utama" } => "pub-ok", _ => "?" }
    wok(l, m, b.cocok(1337))
    wok(Anak::intip(Anak { label: "a", pin: 7, warna: "merah" }))
}
"#),
    // Bulat 128 bit lawan `f128` TEPAT (`f128::urutan_angka`, 2026-12-13): LLVM bertag dulu menolak, `sort`/`max` di C
    // tidak mengenal `i128` buram; `arr::sum`/`product` atas `[]f128` dulu ditolak saat kompilasi.
    ("bulat raksasa lawan f128 dibandingkan tepat", r#"pub fn main() {
    let n: i128 = 100000000000000000000000000000000001
    let m: f128 = 100000000000000000000000000000000000.0
    wok(n > m, n == m, n != m, m < n, m == n, n < (0.1 as f128))
    wok(arr::sort([n, m]), arr::max([m, n]), [n].contains(m))
    let zs: []f128 = [0.1, 0.2, 0.7]
    wok(arr::sum(zs), arr::product(zs), arr::sum([1, zs[0]]), zs.sum())
}"#),
    ("bulat raksasa lawan f128: bertag, tepi 2^127, NaN, urutan campur", r#"pub fn main() {
    let n: i128 = 100000000000000000000000000000000001
    let m: f128 = 100000000000000000000000000000000000.0
    let z: i128 = -100000000000000000000000000000000001
    let mz: f128 = -100000000000000000000000000000000000.0
    let mx: i128 = 170141183460469231731687303715884105727
    let p2: f128 = 170141183460469231731687303715884105728.0
    let k: i128 = -170141183460469231731687303715884105728
    let nan: f128 = 0.0 / 0.0
    wok(z < mz, z == mz, mz > z, mx < p2, mx == p2, p2 > mx, n <= m, m >= n)
    wok(n == nan, n != nan, n < nan, nan >= n)
    var c = [n, "s"]
    var d = [z, mx, "s"]
    wok(c[0] < (0.1 as f128), c[0] > m, c[0] == m, m < c[0], d[0] < mz, d[1] < p2, d[1] == p2, c[0] != nan)
    wok(c[0] + m, c[0] * m)
    wok(arr::sort([n, 1.5, m, 3, k]), arr::min([m, n, 2.5]), arr::max([1.0e40, n]))
    wok(arr::sort([2.0e38, n, k, -2.0e38]))
}"#),
    ("arr::sum dan statistik atas f32", r#"pub fn main() {
    let ys: []f32 = [0.1, 0.2, 0.7]
    wok(arr::sum(ys), arr::product(ys), ys.sum(), arr::sum([0.5, ys[0]]))
    wok(arr::mean(ys), arr::median(ys), arr::std_dev(ys), arr::variance(ys))
}"#),
    // Aturan L argumen METHOD (diukur Yoga 2026-12-12): acuan dulu memberi float yang dilebarkan untuk `p.n(0.1)`.
    ("aturan L argumen method f32 dan f128", r#"struct P { k: int }
impl P {
    fn m(self, x: f32) -> f32 { x * 3.0 }
    fn n(self, x: f128) -> f128 { x * 3.0 }
}
pub fn main() {
    let p = P { k: 1 }
    wok(p.n(0.1), p.m((0.1 + 0.1) * 0.1), p.n(1.0 / 3.0), p.m(0.1))
}"#),
    // P4.5 (2026-12-12): `f128` sungguhan, dulu ditolak parser (P0) — kedua program ini pindah dari tabel penolakan.
    ("f128 di anotasi dihitung 128 bit", "package main\npub fn main() { let c: f128 = 1.0 / 3.0\n wok(c) }"),
    ("f128 sebagai sasaran as dan parameter", "package main\nfn f(x: f128) { wok(x * 3) }\npub fn main() { wok(2 as f128)\n f(0.1) }"),
    ("aturan L ekspresi konstan f32: dihitung per langkah di f32", r#"fn g(x: f32) -> f32 { x }
fn h(x: f128) -> f128 { x }
pub fn main() {
    wok(g((0.1 + 0.1) * 0.1), g(0.1), h(0.1), h(1.0 / 3.0))
    let a: f32 = (0.1 + 0.1) * 0.1
    let b: f32 = 1.0 + 2 / 3
    let t = 0.1
    let c: f32 = (t + 0.1) * 0.1
    wok(a, b, c)
    wok(((0.1 + 0.1) * 0.1) as f32, ((t + 0.1) * 0.1) as f32, -(0.1 * 3.0) as f32)
}"#),
    // #1376: badan loop yang memakai operasi wadah bawaan (`push`, `arr::skip`, `dict::set`, `sort`, `join`, `get_or`,
    // `unwrap_or`) dan konstruktor (`Some`) sekarang memenuhi syarat pemulihan/evakuasi — dulu ditolak analisis.
    ("loop pembawa dengan operasi wadah dan konstruktor", "package main\npub fn main() {\n    var antre: []string = []\n    var peta = dict::new()\n    var tertinggi: Option<string> = None\n    for i in 0..60000 {\n        let k = \"k\" + str(i % 97)\n        antre = antre.push(k + \"!\" + str(i))\n        if len(antre) > 5 { antre = arr::skip(antre, 1) }\n        peta = dict::set(peta, k, str(i) + \"#\")\n        let urut = arr::sort([str(i % 7), str(i % 5), \"m\"])\n        tertinggi = Some(urut.join(\",\"))\n        let lama = peta.get_or(\"k1\", \"-\")\n        if i % 20000 == 0 { wok(i, lama, antre.first(), tertinggi.unwrap_or(\"?\")) }\n    }\n    wok(antre, dict::keys(peta).len(), peta[\"k3\"], tertinggi)\n}\n"),
    // #1375: pembawa berisi dict (kunci teks dibangun tiap putaran), enum berpayload teks/larik, `Option<string>` —
    // dievakuasi seperti teks dan larik (`jrg_evak_dict`, cabang per varian). Tabel ini jalan dengan racun arena.
    ("loop pembawa berisi dict dan enum", "package main\nenum Mode { Diam, Jalan(string), Lompat(int, []string) }\nstruct Dunia { pub skor: dict<int>, pub mode: Mode, pub catatan: Option<string>, pub nama: map[string]string }\nfn langkah(d: Dunia, i: int) -> Dunia {\n    var b = d\n    b.skor = dict::set(b.skor, \"p\" + str(i % 50), i)\n    b.mode = i % 3 == 0 $ Mode::Jalan(\"j\" + str(i)) : (i % 3 == 1 $ Mode::Lompat(i, [\"x\" + str(i), \"y\"]) : Mode::Diam)\n    b.catatan = i % 2 == 0 $ Some(\"c\" + str(i)) : None\n    return b\n}\npub fn main() {\n    var d = Dunia { skor: dict { }, mode: Mode::Diam, catatan: None, nama: {\"a\": \"b\"} }\n    for i in 0..30001 { d = langkah(d, i) }\n    wok(len(dict::keys(d.skor)), d.skor[\"p7\"], d.mode, d.catatan, d.nama)\n}\n"),
    // #1374: loop PEMBAWA — lokal luar berpenyangga ditulis tiap putaran (struct berisi teks dan larik, larik tuple, teks),
    // `break`/`continue` berlabel, `return` dari dalam loop. Sampahnya dievakuasi ±30 kali; tabel ini jalan dengan racun arena.
    ("loop pembawa dievakuasi", "package main\nstruct Catat { pub nama: string, pub isi: []string, pub n: int }\nfn tambah(c: Catat, i: int) -> Catat {\n    var b = c\n    b.nama = \"c\" + str(i % 5) + str::repeat(\"-\", i % 40)\n    if len(b.isi) > 3 { b.isi = b.isi[1:] }\n    b.isi = b.isi + [\"isi-\" + str(i) + str::repeat(\"#\", i % 30)]\n    b.n = b.n + len(b.nama)\n    return b\n}\nfn cari(batas: int) -> string {\n    var t = \"awal\"\n    for i in 0..60000 {\n        t = \"t\" + str(i) + \"-\" + str::repeat(\"x\", i % 70)\n        if i == batas { return t }\n    }\n    return t\n}\npub fn main() {\n    var c = Catat { nama: \"\", isi: [], n: 0 }\n    var label = \"\"\n    var pasang: [](string, int) = []\n    'luar: for j in 0..8 {\n        for i in 0..4000 {\n            c = tambah(c, j * 4000 + i)\n            label = \"L\" + str(i % 13) + str::repeat(\"y\", i % 60)\n            if i % 1000 == 999 { pasang = pasang + [(label, i)] }\n            if j == 7 && i == 2500 { break 'luar }\n            if i % 2 == 0 { continue }\n        }\n    }\n    wok(c.nama, c.isi, c.n, label, len(pasang), pasang[0], pasang[len(pasang) - 1])\n    wok(cari(54321))\n    var akhir = \"\"\n    for k in 0..30000 { akhir = str::repeat(\"z\", k % 90) + str(k) }\n    wok(len(akhir), akhir[0:5])\n}\n"),
    // #1373: `==`/`!=` antara struct berlainan tipe (juga induk lawan turunan, dan struct milik modul) menjawab
    // `false`/`true` seperti acuan — dulu ditolak saat kompilasi (temuan Yoga, `std/mesin/fisika`).
    ("== antara struct berlainan tipe", "package main\nimport \"std/mesin/fisika\"\nimport \"std/mesin/vek\"\nstruct A { pub x: int }\nstruct B: A { }\nstruct G<T> { pub v: T }\npub fn main() {\n let k = fisika::kotak(1.0, 2.0, 3.0, 4.0)\n let l = fisika::Lingkaran { pusat: vek::baru(0.0, 0.0), r: 1.0 }\n wok(k == l, k != l, k == k)\n wok(A { x: 1 } == B { x: 1 }, B { x: 1 } != A { x: 1 })\n wok(G { v: 1 } == G { v: 1 })\n}"),
    // #1372: `dotnet::`/`wasm::` lewat jembatan — dulu ditolak "belum mengimplementasikannya". `jvm::` di tes sendiri
    // (`jvm_lewat_jembatan_seperti_acuan`): JVM butuh ruang alamat di atas batas 2 GiB tabel ini.
    ("dotnet dan wasm lewat jembatan", "package main\npub fn main() {\n wok(typeof(dotnet::tersedia()))\n wok(wasm::muat(\"/tidak/ada/u.wasm\").is_err())\n}"),
    // #1366: `var` modul berisi larik yang ditugasi teks (`A = A + [1] + "x"`, `A += "y"`, dari fungsi lain) jadi
    // bertag seperti lokal, dan elemen yang didorong dari bawaan telanjang (`[len(A)]`) bertipe — dulu dua-duanya ditolak.
    ("var modul larik berganti wujud dan elemen dari bawaan telanjang", "package main\nvar A = [1]\nvar B = [1]\nvar C = [3, 1]\nfn ubah() { B = \"teks\" }\nfn baca() { return [len(C)] }\npub fn main() {\n A = A + [1] + \"x\"\n wok(A, typeof(A))\n A = [1]\n A += \"y\"\n wok(A)\n wok(len(B))\n ubah()\n wok(B, len(B))\n C = C.push(baca())\n C = C.push([len(C)])\n wok(C)\n}"),
    // #1364: nama kedua bawaan (`cetak`, `cetak_`, `cetak_galat`, `teks`, `sleep`) lewat tabel alias VM — dulu LLVM
    // menolak "fungsi tidak ditemukan"; fungsi milik program bernama sama tetap menang.
    ("alias bawaan telanjang", "package main\nfn baca(x) { return \"milikku \" + x }\npub fn main() {\n cetak(\"a\", 1, [2])\n cetak_(\"tanpa baris \")\n cetak(\"lanjut\")\n cetak_galat(\"ke stderr\")\n let t = teks(5, \"x\", 2.5)\n cetak(t, len(t), typeof(teks(1)))\n sleep(0)\n sleep(0.001)\n cetak(baca(\"q\"))\n}"),
    // #1199: bawaan beraritas bebas (`wok`, `eprint`) sebagai nilai mengambil aritas tempat tujuannya, atau satu;
    // `typeof` nilai fungsi di dalam kotak bertag bertanya ke `@jrg_jenis_fn` (dulu selalu `function`).
    ("wok sebagai nilai dan typeof fungsi di dalam kotak", "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\nenum E { A(int) }\nfn g(a) { return a }\npub fn main() {\n arr::each([1, 2], wok)\n let f = wok\n f(P { n: 1 })\n let e: native_fn = wok\n let n = len(env::args())\n let k = 3\n let xs = [n > 99 $ 0 : |a| a + k, n > 99 $ 0 : g, n > 99 $ 0 : E::A, n > 99 $ 0 : wok, e]\n for _, x in xs { wok(typeof(x)) }\n}\n"),
    // #1195: operator awalan `!`/`~` milik pemakai (dulu cuma `-`), `var` modul tanpa nilai awal mendapat nilai nol
    // tipenya, array panjang tetap di dalam tuple `var` boleh ditulis array lain panjang — dulu tiga-tiganya ditolak.
    ("operator awalan milik pemakai, var modul bernilai nol, array di tuple var", "package main\nstruct P { pub n: int }\nimpl P { fn bit_not(self) -> int { return 0 - self.n }\nfn not(self) -> string { return \"bukan\" }\nfn neg(self) -> P { return P { n: self.n * 2 } } }\nvar G: [2]int\nvar H: f64\nvar S: string\npub fn main() {\n let p = P { n: 3 }\n wok(~p, !p, (-p).n)\n G[0] = 4\n wok(G, H, len(S))\n var t = (1, [2, 3])\n var u = t\n u.1 = [0]\n u[-1] = u[-1] + [4, 5]\n wok(t, u)\n var w = ([1], \"x\")\n w.0 = w.0 + [5]\n wok(w)\n}\n"),
    // #1194: pola tuple atas nilai bertag (`match`, `let`, `case let` di `select`) — dulu ditolak saat kompilasi; bentuk
    // lain di instans monomorf (`f(7)` dari `fn f(x)` yang juga menerima tuple) tidak cocok, bukan ditolak.
    ("pola tuple atas nilai bertag", "package main\nfn cek(x) {\n match x {\n  (a, 5) => wok(\"lima\", a),\n  (a, (b, c)) => wok(\"sarang\", a, b, c),\n  (a, b, c) => wok(\"tiga\", a, c),\n  _ => wok(\"lain\", x),\n }\n}\nfn f(x) { match x { (a, 5) => wok(\"f lima\", a), _ => wok(\"f lain\", x) } }\npub fn main() {\n let n = len(env::args())\n let xs = [n > 99 $ 0 : (1, 5), n > 99 $ 0 : (\"x\", (2, \"y\")), n > 99 $ 0 : (1, 2, 3), n > 99 $ 0 : (1, 2), n > 99 $ (1, 1) : 7]\n for _, x in xs { cek(x) }\n f((3, 5))\n f(7)\n let (p, q) = n > 99 $ 0 : (\"u\", 9)\n wok(p, q)\n let ch = Chan::new(1)\n ch <- xs[0]\n select { case let (a, 5) = <-ch: { wok(\"select\", a) } }\n}\n"),
    // #1193: struct menyeberang jembatan membawa field privatnya (`\u{1}privat`) — `dok::render` dulu membacanya dari
    // biner LLVM; kebuntuan menunggu channel di dalam `tangkap` jadi `Err`; `?` atas enum program gagal saat jalan.
    ("dok::render tidak membaca field privat lewat jembatan", "package main\nstruct Induk { rahasia: string, pub a: int }\nstruct Anak : Induk { pub b: int }\nstruct Akun { pub nama: string, sandi: string }\nimpl Akun { fn r(self) { wok(dok::render(\"{{ nama }}-{{ sandi }}\", self)) } }\npub fn main() {\n let a = Akun { nama: \"budi\", sandi: \"rahasia\" }\n a.r()\n wok(dok::render(\"{{ a.sandi }}|{{ a.nama }}\", dict { a: a }))\n wok(dok::render(\"{{ rahasia }}|{{ a }}|{{ b }}\", Anak { rahasia: \"R\", a: 1, b: 2 }))\n}\n"),
    ("kebuntuan channel di dalam tangkap jadi Err", "package main\npub fn main() {\n let ch2 = Chan::new(0)\n let r2 = tangkap(|| { ch2.send(99) })\n wok(r2.is_err())\n wok(ch2.try_recv())\n let ch1 = Chan::new(0)\n let r1 = tangkap(|| { <-ch1 })\n wok(r1.is_err(), ch1.try_send(5))\n}\n"),
    ("? atas enum program gagal saat jalan", "package main\nenum Status { Ok, Err(string) }\nfn f() { let x = Status::Err(\"c\")?\n return 1 }\npub fn main() {\n match tangkap(|| f()) { Result::Ok(v) => wok(\"ok\", v), Result::Err(g) => wok(\"err\", g.pesan) }\n}\n"),
    // #1192: dulu di `BELUM_DIDUKUNG_LLVM` — potongan array di dalam nilai bertag (isi dari lukisan tagnya), larik
    // fungsi bawaan berbeda tipe hasil (hasilnya bertag lewat adaptor), `struct Galat` milik program di samping `tangkap`.
    ("potongan array di dalam nilai bertag", "package main\npub fn main() {\n let v = len(env::args()) > 99 $ 5 : [1, 2, 3]\n wok(v[0:2], v[1:], v[:0], v[-1:])\n let w = len(env::args()) > 99 $ 5 : [\"a\", \"b\", \"c\"]\n wok(w[-2:])\n let x = len(env::args()) > 99 $ 5 : [[1], [2, 3]]\n wok(x[1:], typeof(x[0:1]))\n}\n"),
    ("larik fungsi bawaan berbeda tipe hasil", "package main\npub fn main() {\n let hs = [len, typeof]\n wok(hs[0](\"abc\"), hs[1](\"abc\"))\n}\n"),
    ("struct Galat milik program di samping rekaman tangkap", "package main\nstruct Galat { kode: int }\npub fn main() {\n let r = tangkap(|| { panik(\"x\") })\n match r { Err(g) => wok(g.pesan, g.baris, g.kolom, typeof(g)), Ok(_) => wok(0) }\n wok(Galat { kode: 3 })\n}\n"),
    // AGI-20261119-37 (#1178): `json::` melihat apa yang dilihat kode di luar tipenya; LLVM dulu membocorkan field
    // privat lewat `keys`/`values`/`get`. Di dalam method tipenya sendiri `dict { ...self }` tetap membawa semuanya.
    ("json:: dan sebar ke dict atas struct berfield privat", r#"package main
struct V { pub o: string, s: string }
impl V {
    fn baru() -> V { V { o: "a", s: "rahasia" } }
    fn isi(self) { dict { ...self } }
}
fn bikin() -> V { V { o: "b", s: "dari fungsi" } }
pub fn main() {
    let v = V::baru()
    wok(json::keys(v), json::values(v), json::get(v, "o"), json::has(v, "o"), json::get(v, "zz"))
    wok(v.isi(), bikin().o)
    match bikin() { V { s: x, o: _ } => wok("pola satu berkas:", x) }
    wok(V { o: "c", ...v }.isi())
}
"#),
    // Deteksi kebuntuan (2026-11-18) TIDAK boleh menuduh yang cuma lambat: tidur dan kerja lebih lama dari tenggangnya.
    ("bukan kebuntuan: goroutine tidur lalu mengirim, Future yang lama", r#"package main
pub fn main() {
    let c = make_chan(int)
    spawn { time::sleep(0.5)
        c <- 7 }
    wok(<-c)
    let f = Future::new(|| { time::sleep(0.4)
        return 5 })
    wok(future::await(f))
    let d = make_chan(int, 1)
    spawn { time::sleep(0.3)
        d <- 1 }
    spawn { let x = <-d
        wok("terima", x) }
}
"#),
    // Telaah BELUM_DIDUKUNG_LLVM K4 (2026-11-18): `t[a:b]` berbatas variabel, hasilnya bertag — dulu ditolak saat kompilasi.
    ("potong tuple berbatas variabel, juga negatif, kosong dan campur tipe", r#"package main
pub fn main() {
    let t = (1, "dua", 3.5, true)
    for i in 0..5 { wok(t[i:]) }
    var a = 1
    var b = -1
    wok(t[a:b], t[:a], t[b:], t[a:a], typeof(t[a:b]))
    let u = (7, 8)
    wok(u[a:] == (8,), u[0:a] == (7,))
    wok(len(t[a:b]), len(t[a:a]), len(u[a:]), len(t[b:]))
}
"#),
    // AGI-20261118-11 (#1071): badan loop yang menyimpan ke luar putaran dulu dianggap "bersih", arena dipulihkan dan
    // nilainya tertimpa (SIGSEGV, pesan channel tertimpa). Sekarang batas rentang, default parameter dan method diperiksa.
    ("arena: batas rentang yang menyimpan ke luar putaran", r#"package main

var log: []string = []

fn bocor(i: int) -> int {
    let s = "iter_" + str(i) + "_aman"
    log = arr::push(log, s)
    return 1
}

pub fn main() {
    var n = 0
    while n < 5 {
        for _ in 0..bocor(n) {
            let sampah = "XXXXXXXXXXXX_" + str(n)
            let _ = len(sampah)
        }
        n += 1
    }
    for i, s in log {
        wok(i, s)
    }
}
"#),
    ("arena: nilai default parameter yang menyimpan ke luar putaran", r#"package main

var log: []string = []

fn catat(k: int) -> int {
    let s = "def_" + str(k)
    log = arr::push(log, s)
    return k
}

fn f(x: int = catat(99)) -> int {
    return x
}

pub fn main() {
    var n = 0
    while n < 4 {
        let r = f()
        let sampah = "YYYYYYYYYYYY_" + str(n)
        let _ = len(sampah) + r
        n += 1
    }
    for i, s in log {
        wok(i, s)
    }
}
"#),
    ("arena: send ke channel luar lewat alias lokal", r#"pub fn main() {
    let ch = make_chan(string, 10)
    var n = 0
    while n < 5 {
        let local_ch = ch
        let s = "chan_" + str(n) + "_msg"
        local_ch.send(s)
        let sampah = "ZZZZZZZZZZZZZ_" + str(n)
        let _ = len(sampah)
        n += 1
    }
    for i in 0..5 {
        wok(i, <-ch)
    }
}
"#),
    ("? meneruskan Err sejenis dan lewat map_err", r#"package main
fn a() -> Result<int, string> { return Err("x") }
fn b() -> Result<int, string> { let v = a()?
 return Ok(v + 1) }
fn n() -> Result<int, int> { return Err(42) }
fn m() -> Result<int, string> { let v = n().map_err(|e| "kode " + str(e))?
 return Ok(v) }
pub fn main() { wok(b(), m()) }
"#),
    // K6 (2026-11-18): `json::merge` antara struct dan dict yang muat di tata letak struct-nya.
    ("json::merge struct dan dict", r#"package main
struct P { pub x: int, pub y: int }
pub fn main() {
    let q = json::merge(dict { y: 2 }, P { x: 1, y: 0 })
    wok(q.y, q, typeof(q))
    wok(json::merge(P { x: 1, y: 0 }, dict { y: 5 }), json::merge(P { x: 1, y: 0 }, dict { x: 7, y: 5 }))
    wok(json::merge(P { x: 1, y: 0 }, dict {}))
}
"#),
    // 655: struct dari `json::merge` membawa field tambahan dan berganti jenis — di LLVM struct lebih (dict bertag
    // berlabel struct-nya); tulis, baca lewat kunci variabel, salinan, `json::`, method bila muat, `dict { ...m }`.
    ("json::merge struct berfield tambahan", r#"package main
struct P { pub x: int, pub y: int }
struct Q { pub w: string }
impl P { pub fn jum(self) -> int { self.x + self.y } }
fn f(p: P) -> int { p.x * 10 }
pub fn main() {
    var d = dict::new()
    for i in 0..30 { d = dict::set(d, «k${i}», i) }
    let m = json::merge(d, P { x: 1, y: 2 })
    var t = 0
    for i in 0..30 { t = t + m[«k${i}»] }
    wok(typeof(m), len(json::keys(m)), t, m.x, m.y)
    var e = json::merge(dict { z: 2, a: [1, 2] }, P { x: 1, y: 0 })
    e.x = "s"
    e.z = 9
    e["y"] = e["y"] + 5
    e["a"][0] = 7
    var k = e
    k.z = 100
    wok(e, [e, k], typeof([e][0]), e.z, k.z, str(e))
    let n = json::merge(dict { y: 7 }, P { x: 1, y: 3 })
    wok(n.jum(), f(n), n == n, n.x + n.y)
    let c = json::merge(P { x: 1, y: 0 }, dict { y: 5 })
    wok(c, f(c), json::merge(c, dict { w: 1 }), typeof(json::merge(c, P { x: 9, y: 9 })))
    wok(json::merge(P { x: 1, y: 2 }, Q { w: "a" }), typeof(json::merge(Q { w: "a" }, P { x: 1, y: 2 })))
    wok(json::get(e, "z"), json::has(e, "q"), json::keys(e), json::values(c), json::stringify(e))
    wok(dict { ...e }, dict { b: 1, ...c }, d["k3"])
}
"#),
    // Lokal BERANOTASI yang ditulis ke dict berisi jenis lain membuat dict-nya bertag, seperti yang tanpa anotasi —
    // dulu penyimpul tidak mengenal tipe lokal beranotasi dan LLVM menolak `d["q"] = a` (`float` ke `int`).
    ("lokal beranotasi ditulis ke dict berjenis lain", r#"package main
pub fn main() {
    let a: float = 0.1
    var d = {"p": 1}
    d["q"] = a
    wok(d, typeof(d["q"]))
    let s: string = "teks"
    var e = {"n": 1}
    e["t"] = s
    wok(e)
}
"#),
    // Operator gabungan atas pecahan dengan bulat: `c *= 2` berarti `c = c * 2` — bulatnya naik jadi pecahan. Dulu LLVM
    // menolak ("tidak bisa `*` antara `float` dan `int`"), ditemukan Bayu lewat `f32`.
    ("operator gabungan pecahan lawan bulat", r#"package main
pub fn main() {
    var c: float = 1.5
    c *= 2
    var n = 3
    c += n
    var x = 0.5
    x -= 1
    var i = 7
    i += 2
    wok(c, x, i, typeof(c))
}
"#),
    // Runtime ringan R2: `reverse`, `upper`/`lower` ASCII dan `replace` satu bita di IR — UTF-8 2–4 bita, emoji, tepi
    // ASCII sekitar huruf, jatuh ke tabel Unicode runtime (`straße`), pengganti kosong dan multi-bita.
    // #1404: larik tetap besar bernilai nol lewat `memset` (dulu kompilasi N=65 536 lebih dari 10 menit).
    ("larik tetap besar bernilai nol", r#"package main
pub fn main() {
    var a: [65536]float
    var b: [40000]int
    for i in 0..65536 { a[i] = float(i % 7) }
    b[39999] = 5
    var s = 0.0
    for i in 0..65536 { s = s + a[i] }
    wok(s, b[0], b[39999], a[65535])
}
"#),
    ("teks R2: reverse, upper/lower, replace satu bita", r#"package main
pub fn main() {
    wok(str::reverse(""), str::reverse("abc"), str::reverse("héllo"), "日本語".reverse(), str::reverse("a😀b𝄞"))
    wok(str::upper(""), str::upper("abc-XYZ_09 z{`@["), "Hello".lower(), str::lower("ÀBÇ"), str::upper("straße"))
    wok(str::replace("a-b-c", "-", "_"), str::replace("--", "-", ""), str::replace("héllo-é", "-", "+"))
    wok("x-y".replace("-", "é"), str::replace("é-é", "é", "e"), str::replace("", "-", "_"), str::replace("aaa", "a", "bb"))
    // Satu bita ke satu bita delapan bita sekali: panjang 1–17 (tepi kata, kata terakhir tumpang tindih), bita tinggi, nol.
    var t = ""
    for i in 0..17 {
        t = t + (i % 3 == 0 $ "-" : str(i % 10))
        wok(str::replace(t, "-", "_"), str::replace(t, "1", "-"), str::replace("ÿ-" + t + "é\u0000", "\u0000", "z"))
    }
}
"#),
    // Runtime ringan R1: baris `wok` berisi bulat sampai 64 bit, `bool` dan literal teks dirakit di satu penyangga IR
    // lalu dicetak sekali — tepi `i64`, `i32` negatif, UTF-8, teks kosong, `wok_`, `wok()` kosong.
    ("wok dirakit satu penyangga", r#"package main
pub fn main() {
    let b = 3 > 2
    var n: i32 = -7
    wok(1, -9223372036854775807 - 1, 9223372036854775807, 0, "teks é", b, !b, n, "")
    wok_("tanpa baris", 5)
    wok()
    wok("x", 10, "y")
    for i in 0..3 { wok(i, i * i, i > 1) }
}
"#),
    // Dict campur yang kuncinya ditulisi jenis lain dari CLOSURE (menangkap pengikatan): petunjuk tipe per kunci dibuang
    // seperti tulisan di badan fungsinya sendiri (`infer_bentrok::tulisan_dict`).
    ("dict campur ditulisi jenis lain dari closure", r#"package main
pub fn main() {
    var d = {"a": 1, "b": "teks"}
    let f = || { d["a"] = "rahasia" }
    f()
    wok("mulai")
    let x = d["a"]
    wok(x)
    var e = {"n": 1, "s": "x"}
    let g = |v| { e["n"] = v }
    g([1, 2])
    wok(e["n"], e)
    arr::each([1], |_| { e["s"] = 2.5 })
    wok(e, typeof(e["s"]))
}
"#),
    // Struct lebih berfield tambahan ke tempat bertipe struct asalnya: fungsi dan method diturunkan untuk struct lebih
    // itu (`$turunan`/`$pada`), kembalian bertipe `P` ikut membawa field tambahannya.
    ("json::merge berfield tambahan ke parameter, self, kembalian dan larik bertipe struct", r#"package main
struct P { pub x: int, pub y: int }
impl P {
    fn jum(self) -> int { self.x + self.y }
    fn geser(self, d: int) -> P { var s = self
 s.x = s.x + d
 return s }
    fn tampil(self) -> string { "P(" + str(self.x) + ")" }
}
fn f(p: P) -> int { p.x }
fn g(p: P) -> P { p }
fn h(p: P) { wok(p.z, typeof(p)) }
fn jumlah(ps: []P) -> int { var t = 0
 for _, p in ps { t = t + p.x }
 return t }
pub fn main() {
    let m = json::merge(dict { z: 2 }, P { x: 1, y: 3 })
    wok(f(m), f(json::merge(dict { z: 2 }, P { x: 5, y: 0 })))
    wok(g(m))
    h(m)
    wok(m.jum(), m.tampil())
    wok(m.geser(10))
    let t = json::merge(P { x: 1, y: 0 }, dict { y: "teks" })
    wok(f(t), g(t))
    let q: P = m
    var r: P = json::merge(dict { w: 1 }, P { x: 2, y: 2 })
    r.x = 9
    wok(q, q.z, r, r.w)
    let a: []P = [m, json::merge(dict { w: 5 }, P { x: 2, y: 0 })]
    wok(a, len(a), a[0].z, typeof(a[1]))
    var b: []P = [m]
    b = arr::push(b, m)
    b[0].x = 7
    wok(b, jumlah(b), jumlah([m, m]))
}
"#),
    // K5 (2026-11-18): nilai fungsi yang baru diketahui saat jalan — urutan argumen bernama dari nama parameter
    // fungsi DI BALIK nilainya, juga sesudah `var` ditugasi closure lain bernama parameter lain.
    ("argumen bernama dan spread ke nilai fungsi dari var dan parameter", r#"package main
fn bagi(a, b) { return a / b }
fn pakai(g) { return g(a: 10, b: 2) }
fn sebar(g, v) { return g(...v) }
pub fn main() {
    var tambah = |a, b| a + b
    wok(tambah(...[1, 2]), tambah(b: 5, a: 1))
    tambah = |b, a| a * 100 + b
    wok(tambah(a: 1, b: 2), tambah(3, a: 4))
    wok(pakai(|a, b| a / b), pakai(|b, a| a / b), pakai(bagi))
    var xs = [7, 3]
    wok(sebar(bagi, xs), sebar(|x, y| x - y, xs))
    var m = T::m
    wok(m(T { v: 1 }, k: 5), m(T { v: 4 }, 2))
}
struct T { v: int }
impl T { fn m(self, k) { return self.v + k } }
"#),
    // Method `Option`/`Result` dari prelude JRG (`src/opsi.jrg`), dilayani interpreter, `--vm`, `--jit` dan LLVM.
    ("prelude Option: cadangan, ganti, gabung", r#"package main
fn dua() -> Option<int> { Some(2) }
fn kosong() -> Option<int> { None }
pub fn main() {
    wok(kosong().unwrap_or_else(|| 5), dua().unwrap_or_else(|| 5))
    wok(kosong().or(Some(9)), dua().or(Some(9)), kosong().or_else(|| Some(7)))
    wok(dua().and(Some("a")), kosong().and(Some("a")))
    wok(dua().xor(kosong()), dua().xor(Some(3)), kosong().xor(Some(3)))
    wok(dua().ok_or("tidak ada"), kosong().ok_or("tidak ada"), kosong().ok_or_else(|| "telat"))
    wok(dua().filter(|x| x % 2 == 0), Some(3).filter(|x| x % 2 == 0))
    wok(Some(Some(4)).flatten(), dua().zip(Some("b")), dua().zip(kosong()))
    wok(dua().map_or(0, |x| x * 10), kosong().map_or(0, |x| x * 10))
    wok(kosong().map_or_else(|| -1, |x| x), dua().map_or_else(|| -1, |x| x + 1))
    wok(dua().is_some_and(|x| x > 1), kosong().is_some_and(|x| x > 1), kosong().is_none_or(|x| x > 9))
    wok(dua().inspect(|x| wok("lihat", x)), dua().contains(2), kosong().contains(2))
}
"#),
    ("prelude Result: cadangan, ganti, predikat", r#"package main
fn bagi(a: int, b: int) -> Result<int, string> { if b == 0 { return Err("nol") } Ok(a / b) }
pub fn main() {
    wok(bagi(6, 0).unwrap_or_else(|e| len(e)), bagi(6, 3).unwrap_or_else(|e| len(e)))
    wok(bagi(1, 0).or(bagi(4, 2)), bagi(1, 0).or_else(|e| Ok(len(e))))
    wok(bagi(4, 2).and(bagi(9, 3)), bagi(4, 0).and(bagi(9, 3)))
    wok(bagi(4, 2).map_or(-1, |x| x * 100), bagi(4, 0).map_or(-1, |x| x * 100))
    wok(bagi(4, 0).map_or_else(|e| e + "!", |x| str(x)))
    wok(bagi(4, 2).is_ok_and(|x| x == 2), bagi(4, 0).is_err_and(|e| e == "nol"))
    wok(bagi(4, 0).inspect_err(|e| wok("galat", e)), bagi(4, 0).expect_err("harus gagal"))
    wok(bagi(4, 2).contains(2))
}
"#),
    ("prelude: transpose dua arah, flatten Result", r#"package main
pub fn main() {
    let a: Option<Result<int, string>> = Some(Ok(1))
    let b: Option<Result<int, string>> = Some(Err("x"))
    let c: Option<Result<int, string>> = None
    wok(a.transpose(), b.transpose(), c.transpose())
    let d: Result<Option<int>, string> = Ok(Some(3))
    let e: Result<Option<int>, string> = Ok(None)
    wok(d.transpose(), e.transpose())
    let f: Result<Result<int, string>, string> = Ok(Err("dalam"))
    wok(f.flatten())
}
"#),
    ("Result<_, Galat> sebagai anotasi, diteruskan lewat ?", r#"package main
fn f(n: int) -> Result<int, Galat> { let v = tangkap(|| 10 / n)?; Ok(v * 2) }
pub fn main() {
    wok(f(5))
    match f(0) { Ok(v) => wok(v), Err(g) => wok("gagal di baris", g.baris) }
}
"#),
    // Ukuran enum = tipe yang dipancarkan (`{ i32, [n x i64] }`), bukan perataan muatannya: `Option<bool>`/`Option<i32>`
    // dulu terhitung 8 byte padahal 16, jadi larik yang tumbuh menjawab nilai salah dan `<?>` dengan kode 0; di wasm32
    // kotak `Option<P>` di dalam tuple ditulis melewati tempatnya dan tampilannya berulang sampai stack habis.
    ("enum bermuatan kecil di larik dan kotak", r#"struct N { pub x: (bool, Option<N>) }
fn main() {
    var a = [Some(true), Some(false)]
    for i in 0..5 { a = arr::push(a, Some(i % 2 == 0)) }
    wok(a)
    let n = N { x: (true, Some(N { x: (false, None) })) }
    wok(n)
    var b: []Option<i32> = []
    for i in 0..4 { b = arr::push(b, Some(i as i32)) }
    wok(b)
}
"#),
    // `str::join` atas larik bukan teks jalan seperti `arr::join` (dulu ditolak LLVM saat kompilasi: literal `[1, 2]`
    // dipaksa ke `[]string` sebelum sampai ke jalur lapis); larik kosong tetap bertipe teks.
    ("str::join atas larik bukan teks", r#"package main
pub fn main() {
    wok(str::join([1, 2], "-"))
    let a = [1.5, 2.25]
    wok(str::join(a, "|"))
    var b: []int = []
    b = arr::push(b, 7)
    wok(str::join(b, ","), str::join([], ","), str::join(["x", "y"], ""))
    wok(str::join([[1], [2, 3]], ";"))
}
"#),
    // #1053: pop berbagi penyangga hanya kalau `a` ditimpa tepat sesudahnya; `r[0]` yang dibaca lagi sesudah `a`
    // diubah tetap nilai lama, parameter pinjaman tidak tersentuh, bentuk method `d.pop()` sama.
    ("pop dua pernyataan berbagi penyangga", r#"package main
fn kuras(a: []int) -> int {
    var b = a
    var n = 0
    while len(b) > 0 {
        let r = arr::pop(b)
        b = r[0]
        n += 1
    }
    return n
}
fn pinjam(a: []int) -> []int {
    var x = a
    let r = arr::pop(x)
    x = r[0]
    x = arr::push(x, 99)
    return x
}
pub fn main() {
    var a = [1, 2, 3, 4]
    let r = arr::pop(a)
    a = r[0]
    a[0] = 9
    wok(a, r[0], r[1])
    var c = [5, 6, 7]
    let q = arr::pop(c)
    c = q[0]
    c = arr::push(c, 70)
    wok(c, q[1])
    var d = [1, 2, 3]
    let s = d.pop()
    d = s[0]
    d[1] = 42
    wok(d, s[1])
    let asli = [10, 20, 30]
    wok(kuras(asli), asli)
    wok(pinjam(asli), asli)
    var e = [1, 2]
    let t = arr::pop(e)
    e = []
    wok(e, t)
}
"#),
    // `str::char_at` diturunkan di tempat dengan memo jumlah karakter per fungsi: teks Unicode, indeks negatif,
    // teks yang berganti di tengah loop (memo lama tidak boleh terpakai untuk teks lain sepanjang sama).
    ("str::char_at di tempat dengan memo lokal", r#"package main
fn kode(s: string) -> int {
    var n = 0
    for i in 0..len(s) { n = n * 31 + (str::char_at(s, i) as int) % 1000 }
    return n
}
pub fn main() {
    wok(kode("halo"), kode("日本語"), kode("ab日c"))
    var t = ["abc", "xyz", "日本x", "aé", "éa"]
    var keluar = []
    for _, s in t {
        keluar = arr::push(keluar, str::char_at(s, 0))
        keluar = arr::push(keluar, str::char_at(s, -1))
        keluar = arr::push(keluar, str::char_at(s, len(s) - 1))
    }
    wok(keluar)
    var s = "aaaa"
    var acc = ""
    for i in 0..4 {
        acc = acc + str(str::char_at(s, i))
        s = i % 2 == 0 $ "bbbb" : "日日日日"
    }
    wok(acc)
}
"#),
    // `match` bulat berlengan literal/rentang diturunkan jadi satu `switch` LLVM: nilai kembar milik lengan pertama,
    // rentang tertutup dan terbuka, alternatif, lengan yang tak pernah tercapai, literal negatif (jalur lama).
    ("match bulat lewat switch", r#"package main
fn k(v: int) -> int {
    match v {
        0 => 5,
        1 | 2 | 3 => 7,
        2 => 99,
        4..=8 => 11,
        9..12 => 12,
        12 | 300 => 30,
        _ => 13,
    }
}
fn neg(v: int) -> int {
    match v { -1 => 1, 0 => 2, 5 => 3, _ => 4 }
}
fn penuh(v: int) -> string {
    match v { 0 => "nol", 1..=2 => "kecil" }
}
pub fn main() {
    var keluar = []
    for i in -2..15 { keluar = arr::push(keluar, k(i)) }
    wok(keluar)
    wok(k(300), k(299), k(9223372036854775807))
    wok(neg(-1), neg(0), neg(5), neg(6))
    wok(penuh(0), penuh(2))
}
"#),
    // Fase SEBAR-GENERIK: sebar di literal varian enum generik dari basis instans enum yang sama — dulu ditolak LLVM.
    ("sebar varian enum generik dari varian sama dan lain", r#"package main
enum E<T> { V { a: T, b: int }, W { a: T } }
pub fn main() {
    let x = E::V { a: "s", b: 1 }
    wok(E::V { b: 9, ...x })
    let w = E::W { a: "w" }
    wok(E::V { b: 2, ...w })
    let p = E::V { a: 2.5, b: 3 }
    wok(E::V { a: 1.5, ...p })
    match (E::V { b: 7, ...x }) {
        E::V { a, b } => wok("cocok", a, b),
        E::W { a } => wok("lain", a),
    }
}"#),
    // Fase ISI-SISIP: `arr::insert` dengan nilai berjenis lain membuat larik campur bertag, seperti `push`.
    ("arr::insert berjenis lain jadi larik campur", r#"package main
pub fn main() {
    let f = |x| x
    wok(arr::insert([f], 0, 1), arr::insert([1, 2], 1, "a"), arr::insert([1, 2], -1, 9), arr::insert(["x"], 1, true))
    let a = arr::insert([1, 2], 0, "z")
    wok(len(a), typeof(a[0]), a[1] + 1)
    wok(arr::insert([], 0, 5), arr::insert([1, 3], 1, 2), arr::insert(["a"], 0, "b"))
    var xs = [1]
    xs = arr::insert(xs, 1, 2)
    wok(xs)
}"#),
    // Fase LAPIS-SITUS: `==` lintas golongan `false` (juga fungsi lawan bilangan), `index_of`/`contains` dengan jarum
    // bertipe lain, `unique` atas satu fungsi — dulu ditolak LLVM saat kompilasi, sebagian di `<lapis>:baris`.
    ("banding lintas tipe, index_of/contains berjarum lain, unique satu fungsi", r#"package main
pub fn main() {
    wok(1.0 == 1, 2 == 2.0, arr::index_of([1.0, 2.0], 2), arr::contains([1.0], 1), arr::index_of(["a"], 1), arr::contains(["a"], 1))
    let f = |x| x
    wok(f == 1, 1 != f, arr::index_of([f], 1), arr::unique([f]))
    wok(arr::index_of([3, 4], 4), arr::contains(["a", "b"], "b"), arr::index_of(["x"], "y"))
}"#),
    // Fase SEBAR-CLOSURE: spread dan argumen bernama ke closure literal yang diikat `let` — dulu ditolak LLVM.
    ("spread dan argumen bernama ke closure ber-let", r#"package main
pub fn main() {
    let f = |a, b| a * 10 + b
    let v = [1, 2]
    wok(f(...v), f(b: 2, a: 10), f(5, b: 3), f(...[7, 8]))
    let h = |x: int, y: int| -> int { x - y }
    wok(h(y: 1, x: 10))
    let f2 = |s| s + "!"
    wok(f2(...["ya"]), f2(s: "nama"))
    if true {
        let f = |a| a * 100
        wok(f(...[3]))
    }
    wok(f(...[4, 5]))
}"#),
    // Fase BAWAAN-HOF (#868): builtin langsung sebagai callback HOF dan di `terap` dulu ditolak LLVM.
    ("builtin sebagai callback: map, filter, sort_by_key, each(wok), terap", r#"package main
fn f() {
 let b = [-1, -2].map(abs)
 wok("di f", b)
 return 7
}
pub fn main() { wok("hasil", f())
 wok(arr::map(["a"], str::upper))
wok(["1", "a"].filter(str::is_numeric))
 wok([-3, 1, -2].sort_by_key(abs))
wok(terap(abs, [-5]))
 wok("sebelum")
 [1, 2].each(wok)
 wok("sesudah") }"#),
    // Fase TERNARY-DUGA + POLA-ATAU (#866–#867): dulu "butuh tipe yang bisa disimpulkan" dan
    // "binding tidak didukung di dalam alternasi" di LLVM.
    ("ternary: tipe dari cabang pertama yang bernilai", r#"package main
pub fn main() { let n = 7; wok(n > 3 $ -1 : 1); wok(n > 3 $ !false : true); wok(n > 3 $ ~1 : 0); wok(n > 3 $ 'z' : 'y') }"#),
    ("pola alternatif yang mengikat: tuple, bersarang, array, guard", r#"for _, t in [(2, 5), (1, 7), (9, 9)] { wok(match t { (1, a) | (a, 5) => a, _ => 0 }) }
wok(match (1, (2, 3)) { (x, (y, 3) | (3, y)) => x + y, _ => 0 })
wok(match [1, 9] { [a, 9] | [9, a] => a, _ => 0 })
wok(match (2, 5) { (1, a) | (a, 5) if a > 1 => a * 10, _ => 0 })"#),
    ("pola alternatif yang mengikat: enum, struct, @, sisa array", r#"enum E { A(int), B(int), C }
struct P { pub x: int, pub y: int }
for _, e in [E::A(1), E::B(2), E::C] { wok(match e { E::A(n) | E::B(n) => n, E::C => -1 }) }
let p = P { x: 1, y: 4 }
wok(match p { P { x: 1, y: v } | P { x: v, y: 1 } => v, _ => 0 })
wok(match 3 { n @ (1 | 3) => n * 2, _ => 0 })
wok(match [0, 1, 2] { [0, ...r] | [9, ...r] => r, _ => [] })"#),
    // Fase POLA-LET (#864): pola literal, struct, `@` dan tuple yang bisa gagal di `let`/`for` dulu ditolak LLVM.
    ("let: pola yang bisa gagal lewat pencocok match", r#"package main
struct T { pub x: int, pub y: int = 2 }
pub fn main() {
 let (a, 5) = (1, 5)
 wok(a)
 let T { x, y } = T { x: 5 }
 wok(x, y)
 let n @ 1..=9 = 4
 wok(n)
 for _, (p, 1) in [(3, 1), (4, 1)] { wok(p) }
}"#),
    // Fase SAMBUNG-CAMPUR (#865): `[]bertag + []int` dulu ditolak "tipe elemennya beda".
    ("sambung array berjenis elemen berbeda", r#"package main
pub fn main() { var h = [1]
 let f = || { h = [0]; return [7] }
 h = h + [2]
 h = h.push(3)
 h = h + [4] + [5]
 wok(h)
 var g = len(env::args()) > 99 $ [1] : [2.5]
 wok(g + [3], [4] + g) }"#),
    // Fase JOIN-METODE (#863): `[1, 2].join("-")` dulu ditolak LLVM; objeknya dievaluasi sekali.
    ("join sebagai method atas array bukan teks", r#"package main
fn xs() -> []int { wok("sekali")
 return [1, 2] }
pub fn main() { wok([1, 2].join("-"), xs().join(", "), [1.5, 2.0].join("|")) }"#),
    // Fase RUNE-TEKS (#862): `rune` di argumen teks `str::` dulu ditolak LLVM ("rune sebagai string").
    ("str: rune sebagai teks satu karakter di semua pintu", r#"package main
pub fn main() {
    let r = "abc".char_at(1)
    wok(str::contains("abc", r), str::starts_with("bc", r), str::ends_with("ab", r))
    wok(str::replace("abc", r, "X"), str::split("abcbd", r), str::index_of("abc", r))
    wok(str::repeat(r, 3), str::upper(r), str::count("bbb", r))
    wok(str::pad_left("7", 3, r), str::join(["x", "y"], r))
}"#),
    // Fase SEBAR-DICT (#861): tuple kosong dan sebar struct/dict berjenis lain ke `dict { .. }` dulu ditolak LLVM.
    ("potong: tuple kosong", r#"package main
pub fn main() { let t = (1, 2)
 let k = t[1:1]
 wok(typeof(k), k, len(k), k == t[0:0])
 wok(t[2:], t[:0]) }"#),
    ("sebar ke literal dict: basis struct dan dict berjenis lain", r#"package main
struct Q { pub a: int, pub b: int = 3 }
pub fn main() { wok(dict { a: 9, ...Q { a: 1 } }, dict { z: "t", ...Q { a: 1 } })
 let d = dict { a: 1 }
 wok(dict { s: "x", ...d }, dict::merge(d, {"a": "y"}))
 wok(dict { ...Q { a: 2 } }) }"#),
    // Fase MINMAX-CAMPUR (#860): bulat lawan pecahan dulu ditolak LLVM; jawabannya argumen aslinya.
    ("math::max/min bulat lawan pecahan: seri, NaN, typeof", r#"package main
pub fn main() {
 wok(math::max(1, 2.5), math::max(3, 2.5), math::max(2, 2.0), math::max(2.0, 2))
 wok(math::min(1, 2.5), math::min(3, 2.5), math::min(2, 2.0), math::min(2.0, 2))
 let a = math::max(1, 2.5)
 wok(typeof(a), typeof(math::max(3, 2.5)))
 wok(math::max(1, math::NAN), math::min(math::NAN, 1))
}"#),
    // Fase KUNCI-VARIABEL (#859): `p[k]` dengan kunci dari variabel dulu ditolak LLVM saat kompilasi.
    ("struct: indeks teks dari variabel, campur dan setipe, privat dari dalam method", r#"package main
struct P { pub x: int, pub nama: string, rahasia: int = 7 }
struct Q { pub a: int, pub b: int }
impl P { fn baca(self, k) { return self[k] } }
pub fn main() {
    let p = P { x: 1, nama: "a" }
    for _, k in ["x", "nama"] { wok(p[k], typeof(p[k])) }
    wok(p.baca("rahasia"))
    let q = Q { a: 3, b: 4 }
    var t = 0
    for _, k in ["a", "b"] { t = t + q[k] }
    wok(t)
}"#),
    // Fase TUPLE-INDEKS (#856): `t[i]` dengan `i` dari variabel dulu ditolak LLVM saat kompilasi.
    ("tuple: indeks dari variabel, setipe (baca/tulis) dan campur tipe", r#"package main
pub fn main() {
    var t: (int, int) = (1, 2)
    var i: int = 0
    wok(t[i])
    i = -1
    wok(t[i])
    t[i] = 9
    wok(t)
    let c = (1, "dua", 3.5)
    for k in 0..3 { wok(c[k], typeof(c[k])) }
    var j = -3
    wok(c[j])
}"#),
    // Fase BAWAAN-NILAI (#855): fungsi pustaka sebagai nilai dulu ditolak LLVM ("dipakai sebagai NILAI").
    ("fungsi bawaan sebagai nilai", r#"package main
pub fn main() {
    wok([1.0, 4.0].map(math::sqrt))
    let f = str::upper
    wok(f("ab"), typeof(f), f)
    wok(arr::map(["a", "bc"], len))
    let g = math::max
    wok(g(1, 5))
}"#),
    // Fase KTOR-GENERIK (#854): dulu "belum mendukung konstruktor sebagai nilai" di LLVM.
    ("konstruktor generik, Some, Ok, Err sebagai nilai", r#"package main
enum G<T> { V(T), C }
enum P<A, B> { Dua(A, B) }
pub fn main() {
    let f = G::V
    wok(f(3), f("x"), typeof(f), f)
    let s = Some
    let o = Ok
    let e = Err
    wok(s(1), o("a"), e(2.5), typeof(s), s)
    wok(arr::map([1, 2], Some))
    let d = P::Dua
    wok(d(1, "b"))
}"#),
    // Fase WARIS-GENERIK (#853): mewarisi struct generik dulu ditolak LLVM ("field warisannya tidak bisa diratakan").
    ("warisan: induk generik, method dan default warisan", r#"package main
struct Dasar<T> { pub isi: T, pub n: int = 1 }
struct Anak: Dasar { pub tambah: int }
struct Cucu: Anak { pub z: bool = true }
impl<T> Dasar<T> { fn ambil(self) -> T { self.isi } fn dua(self) -> int { self.n * 2 } }
pub fn main() {
    let a = Anak { isi: "x", tambah: 2 }
    wok(a, a.isi, a.n, a.tambah)
    wok(a.ambil(), a.dua())
    let b = Anak { isi: 5, tambah: 1, n: 7 }
    wok(b, b.dua(), b == b)
    let c = Cucu { isi: [1, 2], tambah: 0 }
    wok(c, c.ambil())
}"#),
    // Fase ENUM-GENERIK (#852): enum generik milik program dulu "enum `E` tidak dikenal" di LLVM.
    ("enum generik: konstruktor, anotasi, fungsi dan impl generik, rekursif, varian ber-field", r#"package main
enum Pilih<T> { Ada(T), Kosong }
enum Daftar<T> { Isi(T, Daftar<T>), Habis }
enum Dua<A, B> { Kiri(A), Kanan(B), Titik { x: A, y: B } }
fn buka<T>(p: Pilih<T>, d: T) -> T { match p { Pilih::Ada(x) => x, Pilih::Kosong => d } }
fn panjang<T>(l: Daftar<T>) -> int { match l { Daftar::Isi(_, s) => 1 + panjang(s), Daftar::Habis => 0 } }
impl<T> Pilih<T> {
    fn ada(self) -> bool { match self { Pilih::Ada(_) => true, Pilih::Kosong => false } }
}
pub fn main() {
    let a = Pilih::Ada(5)
    let b: Pilih<string> = Pilih::Kosong
    wok(a, b, typeof(a))
    wok(buka(a, 0), buka(b, "x"), buka(Pilih::Ada("y"), "z"))
    wok(a.ada(), b.ada())
    var l: Daftar<int> = Daftar::Habis
    for i in 0..4 { l = Daftar::Isi(i, l) }
    wok(l, panjang(l))
    let d: Dua<int, string> = Dua::Kanan("k")
    let e: Dua<int, string> = Dua::Titik { x: 1, y: "s" }
    wok(d, e, Dua::Kiri(2.5))
    wok(a == Pilih::Ada(5), a == Pilih::Ada(6))
    match e { Dua::Titik { x, y } => wok(x, y), _ => wok("lain") }
    let xs = [Pilih::Ada(1), Pilih::Kosong, Pilih::Ada(3)]
    wok(xs)
}"#),
    ("enum generik: varian unit tanpa konteks dan varian telanjang", r#"package main
enum G<T> { V(T), C }
pub fn main() {
    let k = G::C
    wok(k)
    let m = V(3)
    wok(m, C)
}"#),
    // Fase JSON-JEMBATAN (#851): dulu "belum bisa disandikan jadi JSON di backend `--emit-llvm`".
    ("json: struct, enum, tuple dan wadahnya", r#"package main
struct N { pub v: int, pub kiri: Option<N> }
enum E { A, B(int) }
pub fn main() { let n = N { v: 1, kiri: Some(N { v: 2, kiri: None }) }
 wok(json::stringify(n), json::stringify([E::A, E::B(3)]), json::stringify((1, "x")))
 wok(json::pretty(n))
 wok(json::pretty({"k": E::B(1)}, 4), json::stringify([1, 2])) }"#),
    // Fase ENUM-JEMBATAN (#850): enum milik program dulu tidak bisa menyeberang jembatan, jadi struct
    // apa pun yang memuat `Option` ditolak; argumen struct/enum langsung ditolak saat kompilasi.
    ("jembatan: struct berisi enum, enum dan struct rekursif", r#"package main
struct Q { pub v: int, pub o: Option<int> }
struct N { pub v: int, pub kiri: Option<N> }
enum Bentuk { Titik, Lingkar(float), Kotak { w: int, h: int }, Garis(int, int) }
pub fn main() { let c = Chan::new(1)
 c <- Q { v: 1, o: Some(5) }
 let r = <-c
 wok(r.v, r.o)
 wok(dok::json_encode(N { v: 1, kiri: Some(N { v: 2, kiri: None }) }))
 wok(dok::json_encode([Bentuk::Titik, Bentuk::Lingkar(1.5), Bentuk::Kotak { w: 2, h: 3 }, Bentuk::Garis(4, 5)]))
 wok(ptr::get(ptr::new(Bentuk::Garis(1, 2))), dok::json_encode((1, "a"))) }"#),
    // Fase KOTAK-LLVM (#849): tipe yang memuat dirinya sebaris dulu ditolak LLVM (#836); field yang
    // menutup siklusnya sekarang kotak di heap — salinan tidak berbagi, tampil/`==`/pola lewat isinya.
    ("tipe rekursif: enum memuat dirinya", r#"package main
enum L { Kosong, Isi(int, L) }
fn jumlah(l: L) -> int { match l { L::Kosong => 0, L::Isi(x, sisa) => x + jumlah(sisa) } }
pub fn main() { var l = L::Kosong
 for i in 0..100 { l = L::Isi(i, l) }
 wok(jumlah(l))
 var k = L::Kosong
 for i in 0..3 { k = L::Isi(i, k) }
 let m = k
 wok(k, m == k, L::Isi(1, L::Kosong) == L::Isi(2, L::Kosong)) }"#),
    ("tipe rekursif: struct lewat Option, salinan tidak berbagi", r#"package main
struct N { pub v: int, pub kiri: Option<N> }
impl N { fn jumlah(self) -> int { match self.kiri { Some(k) => self.v + k.jumlah(), None => self.v } } }
pub fn main() { var a = N { v: 1, kiri: Some(N { v: 2, kiri: Some(N { v: 3, kiri: None }) }) }
 var c = a
 c.v = 9
 var m = N { v: 7, kiri: None }
 let n = N { v: 8, kiri: Some(m) }
 m.v = 70
 wok(a, c.v, a.jumlah(), a == c)
 wok(n, m)
 a.kiri = None
 wok(a, c.jumlah())
 match n.kiri { Some(N { v, kiri }) => wok(v, kiri), None => wok("kosong") } }"#),
    ("tipe rekursif: struct generik, varian ber-field, tuple", r#"package main
struct T<X> { pub v: X, pub a: Option<T<X>> }
enum Pohon { Daun(int), Cabang { kiri: Pohon, kanan: Pohon } }
struct P { pub x: (int, Option<P>) }
fn total(p: Pohon) -> int { match p { Pohon::Daun(x) => x, Pohon::Cabang { kiri, kanan } => total(kiri) + total(kanan) } }
pub fn main() { let t = T { v: 1, a: Some(T { v: 2, a: None }) }
 wok(t)
 let p = Pohon::Cabang { kiri: Pohon::Daun(1), kanan: Pohon::Cabang { kiri: Pohon::Daun(2), kanan: Pohon::Daun(3) } }
 wok(p, total(p))
 var q = P { x: (1, Some(P { x: (2, None) })) }
 var r = q
 r.x.0 = 9
 wok(q, r)
 let v = len(env::args()) > 99 $ 1 : t
 wok(v, [t, t][1].v) }"#),
    // Fase POTONG-BERTAG (#848): potongan atas nilai bertag dulu ditolak saat kompilasi.
    ("potong: nilai bertag berisi teks", "package main\npub fn main() { let v = len(env::args()) > 99 $ 5 : \"halo dunia\"\n wok(v[0:4], v[5:len(v)], v[:2])\n let s = crypto::hex_encode(\"ab\")\n wok(s[1:3]) }"),
    // Fase BAGI-LLVM: `gcd` atas MIN dulu menjawab bertanda salah (`-2`).
    ("math::gcd dan lcm atas bilangan negatif", "package main\npub fn main() { let m = -9223372036854775807 - 1\n wok(math::gcd(m, 6))\n wok(math::gcd(-12, 18))\n wok(math::lcm(-4, 6))\n wok(math::lcm(0, 5))\n wok(math::gcd(0, 0)) }"),
    // Fase BAGI-LLVM: `akhir - awal` di luar 64 bit dulu memberi panjang karangan (`1`, bukan `18`).
    ("range: selisih di luar 64 bit", "package main\npub fn main() { var a = 9000000000000000000\n var b = -9000000000000000000\n wok(len(range(a, b, -1000000000000000000)))\n var t = 0\n for i in range(9223372036854775800, 9223372036854775807) { t = t + 1 }\n wok(t)\n wok(range_inclusive(6, 3))\n wok(range(10, 0, -4)) }"),
    // Fase BAGI-LLVM: `srem` atas MIN dan -1 tak terdefinisi; dulu menjawab `1`.
    // Fase HOF-LLVM (#832): bukan fungsi atas koleksi kosong tidak pernah dipanggil, jadi tidak gagal.
    ("hof: bukan fungsi atas koleksi kosong", "package main\nfn nol() -> int { 1 }\npub fn main() { var a: []int = []\n wok(a.map(5), a.reduce(0, 1), a.filter(true))\n wok(a.all(|| 1), a.find(nol), a.fold(2, |s| s)) }"),
    // Fase GESER-LLVM (#831): geseran yang muat di 64 bit, juga tak bertanda dan sampai MIN.
    ("geser: hasil yang muat di 64 bit", "package main\npub fn main() { var k = 63\n wok(-1 << k)\n var j = 62\n wok(1 << j, -1 << j)\n var c: u64 = 1\n var m: u64 = 63\n wok(c << m)\n wok(-8 >> k) }"),
    ("bagi: sisa MIN % -1 nol", "package main\npub fn main() { var m = -9223372036854775807 - 1\n var n = -1\n wok(m % n)\n m %= -1\n wok(m)\n wok(-7 % n)\n wok(-7 / n) }"),
    // Fase POTONG: dulu ditolak saat kompilasi ("tidak bisa slicing pada tipe").
    ("potong: tuple berbatas literal", "package main\npub fn main() { let t = (1, \"x\", 2.5)\n let u = t[1:]\n wok(u)\n wok(u.1 + 1.0)\n wok(t[-1:])\n wok(t[:2]) }"),
    // Fase KUNCI-LLVM (#824): `len`/`is_empty` sebagai field atas teks dan array; method skalar tanpa `()`.
    ("indeks teks atas struct", r#"package main
struct P { pub x: int, pub n: string, y: int = 3 }
impl P { fn baca(self) -> int { self["y"] * 2 } }
pub fn main() {
  var p = P { x: 1, n: "a" }
  wok(p["x"] + 1, p["n"], typeof(p["n"]))
  p["x"] = 5
  p["x"] += 2
  wok(p.x, p.baca())
}
"#),
    ("len dan is_empty sebagai field", r#"package main
pub fn main() {
  let s = "éa"
  wok(s.len, s.is_empty, "".is_empty)
  let a = [1, 2]
  wok(a.is_empty, a.len)
  let f = 2.5
  wok(f.floor)
}"#),
    // Fase KUNCI-LLVM (#823): method skalar acuan lewat `math::`, `to_string` atas skalar.
    ("method skalar int dan float", r#"package main
pub fn main() {
  let f = 2.7
  let i = -3
  let r: i32 = -4
  let u: u8 = 9
  wok(f.ceil(), f.round(), (-1.5).abs(), f.pow(2), f.ln(), f.sqrt(), f.is_finite(), f.is_inf())
  wok(i.abs(), r.abs(), u.abs(), i.to_string() + "!", f.to_string(), true.to_string(), 'q'.to_string())
}"#),
    // Fase KUNCI-LLVM (#822): method acuan yang dulu cuma ada di bentuk namespace.
    ("method repeat atas teks dan set atas dict", r#"package main
pub fn main() {
  let s = "ab"
  wok(s.repeat(3), "x".repeat(0))
  let d = {"a": 1}
  wok(d.set("b", 2), d)
}"#),
    // Fase KUNCI-LLVM (#821): penerima method yang bukan variabel dibaca sebagai nilai.
    ("method atas None, const dan varian telanjang", r#"package main
enum W { Merah, Biru }
impl W { fn nama(self) -> string = match self { W::Merah => "m", W::Biru => "b" } }
const K = "ab"
pub fn main() {
  wok(None.unwrap_or(7))
  wok(K.upper())
  wok(Merah.nama())
  wok(None.is_none())
}"#),
    // Fase SEBAR-TIPE: field yang ditulis literalnya tidak dibaca dari basis; field bertag dibuka.
    ("sebar dari struct lain berbeda tipe field", r#"package main
struct A { pub x: int, pub y: string }
struct B { pub x: int, pub y: int }
struct D { pub x: tuple, pub y: tuple }
struct E { pub x: int, pub y: tuple }
pub fn main() {
    let b = B { x: 1, y: 2 }
    let a = A { y: "teks", ...b }
    wok(a.x, a.y)
    let d = D { x: 3, y: "dy" }
    let a4 = A { ...d }
    wok(a4.x, a4.y)
    let e = E { ...a }
    wok(e.x, e.y, typeof(e.y))
}
"#),
    // Fase PTR-LLVM: `Ptr` sebagai tipe field, parameter dan anotasi; pegangan `jawa::` di dalamnya.
    ("Ptr sebagai tipe field dan anotasi", r#"package main
struct Kotak { pub p: Ptr, pub n: int }
struct Sel { pub h: Ptr }
fn ambil() -> Ptr { ptr::new(3) }
fn baca(h: Ptr) -> int { jawa::get(h) }
pub fn main() {
    let k = Kotak { p: ptr::new(5), n: 1 }
    ptr::set(k.p, 9)
    var q = k
    ptr::set(q.p, 11)
    wok(ptr::get(k.p), k.n)
    let p: Ptr = ambil()
    let xs: []Ptr = [p, ptr::new(4)]
    wok(ptr::get(p), typeof(p), ptr::get(xs[1]))
    let a: Ptr = jawa::alloc(7)
    wok(baca(a), typeof(a))
    let s = Sel { h: jawa::alloc(8) }
    jawa::set(s.h, 9)
    wok(jawa::get(s.h))
    jawir::free(a)
    wok(jawa::is_valid(a))
}
"#),
    // Fase PEGANGAN-BERTAG: `Atomic`/`Mutex` di dalam nilai bertag, bentuk namespace dan method.
    ("pegangan sinkron di dalam nilai bertag", r#"package main
fn pilih(n: int) { if n == 0 { return Mutex::new() } if n == 1 { return [7, 8] } return Atomic::new(2) }
pub fn main() {
    let m = pilih(0)
    mutex::lock(m)
    wok("kunci", typeof(m))
    mutex::unlock(m)
    wok(mutex::with_lock(m, || 5), m.with_lock(|| 6))
    let b = pilih(2)
    atomic::add(b, 3)
    wok(atomic::cas(b, 5, 10), atomic::get(b))
    let c = b
    atomic::set(c, 1)
    wok(b.get(), b.add(1), b.cas(2, 9), b.get())
    wok(pilih(1).get(1))
}
"#),
    // Fase KEPUTUSAN-1: `-2 ** 2` = -4, indeks negatif di builtin dari belakang.
    ("pangkat lawan minus, indeks negatif di builtin", r#"package main
pub fn main() {
    let x = 3
    wok(-2 ** 2, -x ** 2, (-2) ** 2, ~2 ** 2, -2 ** 3 ** 2, -128 as i8, - 2 ** 2 + 1, -2.0 ** 2)
    let a = [10, 20, 30]
    wok(a.get(-1), a.get(-4), a.get_or(-1, 0), a.get_or(-9, 0))
    wok(a.remove(-1), a.insert(-1, 9), arr::insert(a, -3, 5), a.swap(-1, 0), "abc".char_at(-1))
}
"#),
    // Fase JAWA-LLVM: `jawa::array(n, isi)` dengan isi awal.
    ("jawa::array dengan isi awal", r#"package main
pub fn main() {
    let a = jawa::array(3, 7)
    jawa::array_set(a, 1, 9)
    wok(jawa::array_get(a, 0), jawa::array_get(a, 1), jawa::array_len(a), jawa::array_to_list(a))
    jawir::free(a)
    wok(jawa::is_valid(a))
}
"#),
    // Fase PETA-OPSI: `map`/`map_err`/`and_then` atas Option dan Result, termasuk yang mengganti tipe isinya.
    ("peta atas Option dan Result", r##"package main
fn bagi(a: float, b: float) -> Result<float, string> {
    if b == 0.0 { return Err("nol") }
    return Ok(a / b)
}
fn cari(xs: []int, x: int) -> Option<int> {
    for i, v in xs { if v == x { return Some(i) } }
    return None
}
fn ke_teks(n: int) -> string { return "#" + str(n) }
pub fn main() {
    wok(Some(2).map(|x| x + 1), cari([1, 2], 9).map(|i| i * 10))
    wok(bagi(20.0, 4.0).map(fn(v) => v * 2.0), bagi(1.0, 0.0).map(|v| v * 2.0))
    wok(bagi(1.0, 0.0).map_err(|s| s + "!"), bagi(2.0, 1.0).map_err(|s| s + "!"))
    wok(cari([5, 6], 6).and_then(|i| cari([0, 1, 2], i)), cari([5], 6).and_then(|i| Some(i)))
    wok(bagi(8.0, 2.0).and_then(|v| bagi(v, 2.0)), bagi(8.0, 0.0).and_then(|v| bagi(v, 2.0)))
    wok(cari([3, 4], 4).map(ke_teks), Some(1).map(|x| x + 1).map(|x| x * 5))
    let urutan = Some(1).map(|x| { wok("di dalam f"); x })
    wok(urutan)
}
"##),
    // Fase KTOR-LLVM: konstruktor enum non-generik sebagai nilai — tampilan, `typeof`, HOF, `|>`.
    ("konstruktor sebagai nilai", r#"package main
enum E { A(int), B, C(int, string) }
enum W { K(string), L }
fn terap(f: fn(string) -> W, x: string) -> W { return f(x) }
fn dua(x: int) -> int { return x * 2 }
pub fn main() {
    let f = E::A
    wok(f, typeof(f), [f], str(f))
    wok(f(3), arr::map([1, 2], E::A))
    let g = E::C
    wok(g(1, "x"))
    let k = K
    wok(k("a"), "b" |> W::K, terap(W::K, "c"))
    let fs = [W::K, W::K]
    wok(fs[1]("d"))
    wok(dua, typeof(dua), typeof(|x| x))
}
"#),
    // Fase SUBSTR: awal `str::substr` negatif, dan eksponen negatif TERTULIS menjawab pecahan.
    ("substr awal negatif, pangkat negatif tertulis", r#"package main
fn separuh(x: int) { return x ** -1 }
pub fn main() {
    let s = "halo dunia"
    wok(str::substr(s, -5, 3), s.substr(-5), str::substr(s, -10, 4), "[" + str::substr(s, 10) + "]", str::substr("héllo", -4, 2))
    wok(2 ** -1, 3 ** -2, typeof(2 ** -1), (-2) ** -3, 10 ** -3 * 1000.0, separuh(4))
    let x = 5
    let h = x ** -2
    wok(h, typeof(h))
}
"#),
    // Fase JRGM-2: `http::` menjawab `Result` (dulu galat saat jalan di tiga mesin).
    ("http: gagal sambung dan URL tak sah jadi Err", r#"package main
pub fn main() {
    match http::get("http://127.0.0.1:1/x") { Ok(j) => wok("ok"), Err(e) => wok("err", str::contains(e, "sambungan ditolak")) }
    wok(http::get("http://127.0.0.1:abc/"))
}
"#),
    // Fase PEGANGAN-LLVM: dulu entri `BELUM_DIDUKUNG_LLVM` ("`i64` sebagai `Atomic`").
    ("pegangan dibandingkan dengan jenis lain menjawab false", r#"package main
pub fn main() {
 let a = Atomic::new(1)
 let m = Mutex::new()
 let c = make_chan(int)
 wok(a == 1, a != 1, m == "x", c == nil, 1 == a, a == m)
}
"#),
    // Fase KALIMAT: `jawa::sizeof` atas nilai biasa menaksir ukurannya, dulu ditolak LLVM.
    ("jawa::sizeof atas nilai yang bukan pegangan", r#"package main
pub fn main() {
 wok(jawa::sizeof(5), jawa::sizeof("abc"), jawa::sizeof([1,2]), jawa::sizeof(2.5), jawa::sizeof(true))
 let b = jawa::buffer(4)
 wok(jawa::sizeof(b))
 wok(jawa::sizeof({"a": 1}))
}
"#),
    // Fase HEKS: buffer dari teks heksa lahir di runtime LLVM, bukan di registri jembatan.
    ("jawa::buffer_from_hex dibaca buffer_get dan buffer_to_hex", r#"package main
pub fn main() {
 let b = jawa::buffer_from_hex("00ff41")
 wok(jawa::buffer_get(b, 1))
 wok(jawa::buffer_len(b))
 let c = jawa::buffer(3)
 wok(jawa::buffer_get(c, 0))
}
"#),
    ("jawa::buffer_to_hex atas buffer dari teks heksa", r#"package main
pub fn main() {
 let c = jawa::buffer(2)
 jawa::buffer_set(c, 0, 171)
 wok(jawa::buffer_to_hex(c))
 wok(jawa::buffer_to_hex(jawa::buffer_from_hex("ABcd")))
 wok(jawa::buffer_len(jawa::buffer_from_hex("")))
}
"#),
    // Fase SALIN-MODUL: nilai milik `var` modul yang dibaca lewat penunjuk disalin kalau yang
    // dipanggil sesudahnya bisa menulis `var` modul. Yang pertama dulu entri `DIVERGENSI_LLVM`.
    ("operan array var modul ditulis operan berikutnya",
     "package main\nvar A = [1, 2]\nfn ubah() -> []int { A[0] = 4; return [5] }\npub fn main() { let x = A + ubah()\n wok(x) }"),
    ("self milik var modul tidak ikut tulisan fungsi lain, operan kiri dibaca lebih dulu", r#"package main
struct K { pub n: int, pub xs: []int }
var G = K { n: 1, xs: [1] }
fn ubah() { G = K { n: 99, xs: [9, 9] } }
impl K {
    fn f(self) -> int {
        let a = self.n
        ubah()
        return a + self.n + len(self.xs)
    }
    fn baca(self) -> int { return self.n }
}
var A = [1, 2, 3]
fn tulis() -> int { A[0] = 4; return 5 }
fn ubah2() -> []int { A[0] = 7; return [5] }
pub fn main() {
    wok(G.f())
    wok(G.baca())
    wok(A + [tulis()])
    wok(A + ubah2())
    let x = A + [1]
    wok(x)
}
"#),
    // Fase RUANG-LLVM: pola varian atas nilai yang pasti bukan enum tidak cocok, bukan ditolak.
    ("pola varian telanjang dan berawalan atas struct jatuh ke lengan lain", r#"package main
enum E { X(int), Y }
struct P { a: int }
pub fn main() {
 let p = P { a: 1 }
 wok(match p { Y => "y", _ => "lain" })
 wok(match p { E::Y => "y", _ => "lain" })
}
"#),
    // Fase GENAP: pintu byte dan `fs::` yang dulu tidak ada di sini, lewat jembatan.
    ("crypto: array byte dan aes_decrypt_bytes", r#"package main
pub fn main() {
    let k = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
    let iv = "000102030405060708090a0b0c0d0e0f"
    let s = crypto::aes_encrypt([0, 255, 65], k, iv).unwrap()
    wok(crypto::aes_decrypt(s, k, iv))
    wok(crypto::aes_decrypt_bytes(s, k, iv))
    wok(crypto::aes_decrypt_bytes(crypto::aes_encrypt("hé", k, iv).unwrap(), k, iv))
    wok(crypto::aes_decrypt_bytes(s, "00", iv))
    wok(crypto::base64_encode([0, 255, 65]), crypto::base64_encode("hé"))
    wok(crypto::hex_encode([0, 255]), crypto::hex_encode("A"))
    wok(crypto::sha256([104, 105]) == crypto::sha256("hi"), crypto::md5([]) == crypto::md5(""))
    wok(crypto::crc32([97]), crypto::crc32("a"), crypto::hmac_sha256([104], "x") == crypto::hmac_sha256("h", "x"))
    wok(crypto::base64_encode(crypto::base64_decode_bytes("AP9B").unwrap()))
}
"#),
    ("fs: try_read dan pintu base64 lewat jembatan", r#"package main
pub fn main() {
    let d = fs::join(fs::temp_dir(), "jrg-l3")
    fs::mkdir(d)
    let f = fs::join(d, "b.bin")
    wok(fs::write_base64(f, "AP9B"))
    wok(fs::read_base64(f))
    wok(fs::try_read(f))
    wok(fs::try_read(fs::join(d, "hilang")))
    wok(fs::append_base64(f, "Qg=="))
    wok(fs::size(f))
    fs::write(fs::join(d, "t.txt"), "hé")
    wok(fs::try_read(fs::join(d, "t.txt")))
    fs::delete(d)
    wok(fs::exists(d))
}
"#),
    // Fase UTF8-LLVM: berkas bukan UTF-8 dibaca sebagai teks dijawab `Err`, bukan teks kosong; `env::exe` ada.
    ("fs: berkas bukan UTF-8 lewat file::, env::exe", r#"package main
pub fn main() {
    let f = fs::join(fs::temp_dir(), "jrg-l3-utf8.bin")
    fs::write_base64(f, "//4K")
    wok(file::read(f))
    wok(file::read_lines(f))
    wok(fs::try_read(f))
    fs::copy(f, f + ".2")
    wok(fs::size(f + ".2"))
    fs::delete(f + ".2")
    fs::write(f, "hé\nya")
    wok(file::read_lines(f), fs::read(f))
    fs::delete(f)
    wok(env::exe().len() > 0, fs::exists(env::exe()))
}
"#),
    ("dok: BLOB SQLite jadi array byte, TEXT bukan UTF-8 jadi Err", r#"package main
pub fn main() {
    if !dok::db_tersedia() { wok("tanpa sqlite")  return }
    let db = dok::db_open(":memory:").unwrap()
    wok(dok::db_query(db, "SELECT x'00ff41' AS b, 'é' AS t, 3 AS n"))
    wok(dok::db_query(db, "SELECT CAST(x'ff41' AS TEXT) AS rusak"))
    wok(dok::db_query(db, "SELECT CAST(CAST(x'ff41' AS TEXT) AS BLOB) AS rusak"))
    dok::db_close(db)
    let d16 = dok::db_open(":memory:").unwrap()
    dok::db_exec(d16, "PRAGMA encoding = 'UTF-16le'", []).unwrap()
    wok(dok::db_query(d16, "SELECT x'41004200' AS b, 'é' AS t"))
    dok::db_close(d16)
}
"#),
    ("dok: tcp_recv tidak membelah karakter, pintu byte TCP dan UDP", r#"package main
fn port(l) {
    let a = dok::tcp_local_addr(l)
    let p = str::split(a, ":")
    return str::to_int(p[p.len() - 1])
}
fn port_udp(u) {
    let p = str::split(dok::udp_local_addr(u), ":")
    return str::to_int(p[p.len() - 1])
}
pub fn main() {
    let l = dok::tcp_listen("127.0.0.1", 0).unwrap()
    let k = dok::tcp_connect("127.0.0.1", port(l), 2000).unwrap()
    let c = dok::tcp_accept(l).unwrap()
    dok::tcp_send(k, "aaaé€b").unwrap()
    wok(dok::tcp_recv(c, 4))
    wok(dok::tcp_recv(c, 4))
    wok(dok::tcp_recv(c, 1))
    wok(dok::tcp_recv(c, 4))
    dok::tcp_send(k, [97, 255, 98]).unwrap()
    wok(dok::tcp_recv(c, 8))
    wok(dok::tcp_recv(c, 8))
    wok(dok::tcp_recv_bytes(c, 8))
    dok::tcp_send(k, [0, 200, 10]).unwrap()
    wok(dok::tcp_recv_line(c))
    dok::tcp_send(k, [226, 130]).unwrap()
    dok::tcp_close(k)
    wok(dok::tcp_recv(c, 8))
    wok(dok::tcp_recv(c, 8))
    dok::tcp_close(c)
    dok::tcp_close_listener(l)
    let u = dok::udp_bind("127.0.0.1", 0).unwrap()
    let v = dok::udp_bind("127.0.0.1", 0).unwrap()
    let pu = port_udp(u)
    dok::udp_send_to(v, "127.0.0.1", pu, "héé").unwrap()
    wok(dok::udp_recv_from(u, 64).unwrap().data)
    dok::udp_send_to(v, "127.0.0.1", pu, "héé").unwrap()
    wok(dok::udp_recv_from(u, 2).unwrap().data)
    dok::udp_send_to(v, "127.0.0.1", pu, [1, 255]).unwrap()
    wok(dok::udp_recv_from(u, 64))
    wok(dok::udp_recv_bytes_from(u, 64).unwrap().data)
}
"#),
    ("crypto: dekode byte bukan teks", r#"package main
pub fn main() {
    wok(crypto::base64_decode_bytes("AP9B"))
    wok(crypto::base64_decode("AP9B"))
    wok(crypto::hex_decode_bytes("00ff"))
}
"#),
    // Fase SEBAR: basis bertipe lain sah selama field-nya bagian dari sasaran.
    ("basis sebar bertipe struct lain yang field-nya bagian dari sasaran", r#"package main
struct B { pub x: int, pub y: int = 7 }
struct H { pub x: int }
struct K: H { pub k: int }
struct N { pub nama: string, pub x: int }
struct M { pub x: int, pub nama: string, pub z: int = 3 }
pub fn main() {
    let h = H { x: 4 }
    wok(K { k: 1, ...h })
    wok(B { ...h })
    let n = N { nama: "nn", x: 8 }
    wok(M { ...n })
    wok(M { x: 1, ...n })
    let b = B { x: 1, y: 2 }
    wok(B { x: 5, ...b })
}"#),
    // Fase BINER: LLVM dulu menjawab "tipe `V` tidak dikenal" untuk varian yang ditulis telanjang.
    ("literal varian ber-field yang ditulis telanjang", r#"package main
enum E { V { a: int, b: int }, K }
fn lihat(e: E) -> int {
    match e { E::V { a, b } => a + b, E::K => 0 }
}
pub fn main() {
    let e = V { a: 1, b: 2 }
    wok(lihat(e))
    wok(lihat(V { b: 5, a: 4 }))
    wok(V { a: 7, b: 8 })
}"#),
    // Fase PULIH: `A { ...a }` dulu ditolak parser di tiga mesin.
    ("literal struct yang isinya cuma basis sebar",
     "package main\nstruct A { pub x: int, pub y: int }\npub fn main() {\n let a = A { x: 1, y: 2 }\n wok(A { ...a })\n let b = A { ...a }\n wok(b.x + b.y)\n}"),
    // Fase WAJIB: urutan evaluasi default field sama di tiga mesin.
    ("default field struct: hanya yang tidak diisi, sesudah field tertulis", r#"package main
fn catat(s: string) -> int { wok(s); return 1 }
struct A { pub x: int = catat("default A.x"), pub y: int = catat("default A.y"), pub z: int = catat("default A.z") }
struct B: A { pub w: int = catat("default B.w"), pub y: int = catat("default B.y") }
pub fn main() {
    wok(A { y: catat("tulis y") })
    let a = A { x: 5, y: 6, z: 7 }
    wok(A { y: catat("tulis y2"), ...a })
    wok(B { z: catat("tulis z") })
    wok(B {})
}
"#),
    // Fase BONGKAR: `q, v = q.pop()` di biner berjalan di tempat `q`. 200 ribu elemen —
    // bentuk dua pernyataan kehabisan memori di ukuran ini.
    ("std/queue, deque, heap: q, v = q.pop() atas 200 ribu elemen", r#"package main
import "std/queue"
import "std/deque"
import "std/heap"
pub fn main() {
    var q: queue::Queue<int> = queue::new()
    var d: deque::Deque<int> = deque::new()
    var h: heap::Heap<int, int> = heap::new()
    var s = 0
    var v: Option<int> = None
    for i in 0..200000 { q = q.push(i)
      d = d.push_front(i) }
    for i in 0..20000 { h = h.push((i * 7919) % 10007) }
    for i in 0..200000 { q, v = q.pop()
      s = s + (v ?? 0)
      d, v = d.pop_back()
      s = s + (v ?? 0) }
    for i in 0..20000 { h, v = h.pop()
      s = s + (v ?? 0) }
    wok(s); wok(q.len()); wok(d.len()); wok(h.len()); wok(q.pop()[1])
}
"#),
    // Fase TUTUP: array literal yang meluruh jadi slice DISALIN ke heap. Dulu slice-nya
    // menunjuk stack fungsinya, dan `return [v, v + 1]` menjawab sampah.
    ("array literal jadi slice lalu keluar dari fungsi: return, field, Some", r#"package main
fn f(v: int) -> []int { return [v, v + 1] }
fn g(v: int) -> []int { let a = [v, v * 2]
  return a }
fn kotor(n: int) -> int { var t = [9, 9, 9, 9, 9, 9, 9, 9]
  return t[n] + n }
struct K { pub xs: []int }
fn h(v: int) -> K { return K { xs: [v, 7] } }
fn o(v: int) -> Option<[]int> { return Some([v]) }
pub fn main() {
    let a = f(3)
    let b = g(5)
    let c = h(4)
    let d = o(6)
    wok(kotor(1))
    wok(a); wok(b); wok(c); wok(d)
}
"#),
    ("match di ekor fungsi dengan lengan array beda panjang; return [v] lawan return []", r#"package main
fn ta(o) {
    match o {
        Some(v) => [v],
        None    => [],
    }
}
fn tb(o) {
    match o {
        Some(v) => return [v, v],
        None => return [],
    }
}
pub fn main() { wok(ta(Some(3))); wok(typeof(ta(Some(3)))); let k: Option<int> = None
  wok(ta(k)); wok(tb(Some(4))); wok(tb(k)) }
"#),
    ("separuh tipe tak terlihat jadi nilai bertag: None, Ok, Err, var x = nil", r#"package main
pub fn main() {
    var kosong = nil
    kosong = 5
    wok(kosong); kosong = "teks"; wok(kosong)
    var x = None
    wok(x); x = Some(3); wok(x); x = Some("teks"); wok(x)
    var r = Ok(4)
    wok(r); r = Err("rusak"); wok(r)
    let e = Err(5)
    wok(e); wok(typeof(e)); wok(e == Err(5)); wok(None == None)
    match x { Some(v) => wok(v), None => wok("kosong") }
    let daftar = [None, Some(1)]
    wok(daftar); wok(len(daftar))
    wok(x ?? "bawaan"); let y = None
    wok(y ?? 7)
}
"#),
    ("x = f(x, ..) dan nama tertangkap: closure melihat nilai LAMA selagi fungsinya jalan", r#"package main
struct K { pub xs: []int }
impl K {
    pub fn terap(self, f: fn() -> int) -> K { self.xs += [1]
      self.xs += [f()]
      return self }
}
fn pakai(a: []int, f: fn() -> int) -> []int { a = arr::push(a, 1)
  a = arr::push(a, f())
  return a }
pub fn main() {
    var p = K { xs: [5] }
    let g = || len(p.xs)
    p = p.terap(g)
    wok(p.xs)
    var a = [5]
    let h = || len(a)
    a = pakai(a, h)
    wok(a)
    var b = [1]
    let b0 = b
    b = pakai(b, || 0)
    wok(b); wok(b0)
}
"#),
    ("x = f(x, ..): dict::set, dict::remove, fungsi pemakai — tanpa alias", r#"package main
struct K { pub xs: []int }
fn tambah(k, x) { k.xs += [x]
  return k }
fn isi(d, k, v) { d[k] = v
  return d }
fn dorong(a, x) { a = arr::push(a, x)
  return a }
fn rek(d, n) { if n == 0 { return d }
  d = isi(d, n, n * n)
  d = rek(d, n - 1)
  return d }
fn banyak(a, xs...) { for _, x in xs { a = a + [x] }
  return a }
fn bawaan(a, x = 7) { a = a + [x]
  return a }
fn gagal(d, i) { let a = [1]
  d["x"] = a[i]
  return d }
pub fn main() {
    var k = K { xs: [1] }
    let k0 = k
    var k1 = k
    k = tambah(k, 2)
    k = tambah(tambah(k, 3), 4)
    wok(k); wok(k0); wok(k1)
    var d = {"a": 1}
    let d0 = d
    d = dict::set(d, "b", 2)
    d = isi(d, "c", 3)
    d = dict::remove(d, "a")
    d = dict::remove(d, "tak ada")
    wok(d); wok(d0)
    let f = || { d = dict::set(d, "f", 0) }
    f()
    wok(d)
    var a = [1]
    let a0 = a
    a = dorong(a, 2)
    a = banyak(a, 3, 4)
    a = bawaan(a)
    a = bawaan(a, 9)
    wok(a); wok(a0)
    wok(rek({"0": 0}, 4))
    var e = {"z": 1}
    e = rek(e, 2)
    wok(e)
    var s = "ab"
    s = str::upper(s)
    wok(s)
    var t = {"k": 1}
    wok("sebelum")
}
"#),
    // Fase BERTIPE: penyalin-dalam menembus struct bersarang dan payload enum; nilai yang
    // dikembalikan dari `self` pinjaman, dari pengikat pola, dan dari `var` modul disalin.
    // Dua puluh dari 34 baris ini dulu dijawab salah tanpa pesan.
    ("alias: kembalian dari self, struct bersarang, enum, pola, var modul", r#"package main
struct K { pub a: []int, pub b: []int }
impl K {
    pub fn sama(self) -> K { return K { a: self.a, b: self.b } }
    pub fn dorong(self, x: int) -> K { return K { a: arr::push(self.a, x), b: self.b } }
    pub fn isi(self) -> []int { return self.a }
}
fn lewat(k: K) -> K { return k }
fn ambil(k: K) -> []int { return k.b }
pub fn main() {
    var k = K { a: [1, 2], b: [7, 8] }
    var m = k.sama()
    m.a[0] = 9; m.b[1] = 0
    wok(k); wok(m)
    var n = k.dorong(3)
    n.b[0] = 100; n.a[0] = 50
    wok(k); wok(n)
    var x = k.isi()
    x[1] = 77
    wok(k); wok(x)
    var l = lewat(k)
    l.a[0] = -1
    var y = ambil(k)
    y[0] = -2
    wok(k); wok(l); wok(y)
    let p = k.dorong(4)
    let r = k.dorong(5)
    wok(p.a); wok(r.a)
    var t = (k.a, k.b)
    t[0][0] = 31
    wok(k); wok(t)
    kedua()
    ketiga()
}
struct D { pub d: dict<int>, pub n: K, pub o: Option<[]int> }
impl D {
    pub fn diri(self) -> D { return self }
    pub fn dik(self) -> dict<int> { self.d }
    pub fn dalam(self) -> []int = self.n.a
    pub fn pasang(self) -> (K, []int) { return (self.n, self.n.b) }
    pub fn pilih(self, c: bool) -> []int { if c { return self.n.a }
      return self.n.b }
    pub fn opsi(self) -> []int { match self.o { Some(v) => return v, None => return [] } }
}
pub fn kedua() {
    var d = D { d: {"a": 1}, n: K { a: [1, 2], b: [3] }, o: Some([5, 6]) }
    var e = d.diri()
    e.n.a[0] = 9; e.d["a"] = 2
    var f = d.dik()
    f["a"] = 3; f["z"] = 0
    var g = d.dalam()
    g[1] = 8
    var h = d.pasang()
    h[0].a[0] = 7; h[1][0] = 6
    var i = d.pilih(true)
    i[0] = 5
    var j = d.opsi()
    j[0] = 4
    wok(d); wok(e); wok(f); wok(g); wok(h); wok(i); wok(j)
}
var G = [1, 2]
enum Bentuk { Daftar([]int), Kosong }
fn ambil_g() { return G }
fn isi_bentuk(b: Bentuk) -> []int { match b { Bentuk::Daftar(xs) => return xs, Bentuk::Kosong => return [] } }
pub fn ketiga() {
    var x = ambil_g()
    x[0] = 9
    wok(G); wok(x)
    var o = Some([1, 2])
    var p = o
    match p { Some(v) => { v[0] = 7
        wok(v) } None => {} }
    wok(o); wok(p)
    var b = Bentuk::Daftar([3, 4])
    var c = b
    var z = isi_bentuk(c)
    z[0] = 0
    wok(isi_bentuk(b)); wok(isi_bentuk(c)); wok(z)
    var d1 = D { d: {"a": 1}, n: K { a: [1, 2], b: [3] }, o: Some([5, 6]) }
    var d2 = d1
    d2.n.a[0] = 99
    let ds = [d1, d2]
    var d3 = ds[0]
    d3.n.b[0] = 55
    wok(d1.n); wok(d2.n); wok(ds[0].n); wok(d3.n)
    let tp = (K { a: [1], b: [2] }, Some([3]))
    var tq = tp
    tq[0].a[0] = 4
    wok(tp); wok(tq)
}
"#),
    ("std/queue, deque, heap bertipe; parameter tipe tak terlihat jadi nilai bertag", r#"package main
import "std/queue"
import "std/deque"
import "std/heap"
struct Titik { pub x: int }
pub fn main() {
    var q: queue::Queue<Titik> = queue::new()
    q = q.push(Titik { x: 1 }).push(Titik { x: 2 })
    wok(q.len()); wok(q.pop()[1]); wok(q.peek())
    let s = queue::from(["a", "b"]).push("c")
    wok(s); wok(s.to_array()); s.each(|x| wok(x + "!"))
    var d: deque::Deque<float> = deque::new()
    d = d.push_back(1.5).push_front(0.5)
    wok(d); wok(d.pop_back()[1]); wok(d.peek_front())
    var h = heap::new()
    h = h.push(3).push(1).push(2)
    wok(h); wok(h.pop()[1]); wok(h.to_sorted_array())
    var bebas = queue::new()
    bebas = bebas.push(1).push("dua").push(3.5)
    wok(bebas); wok(bebas.pop()[1])
}
"#),
    ("method tanpa anotasi atas struct generik: closure tanpa hasil, struct baru dari penduga", r#"package main
struct S<T> { pub d: []T }
impl<T> S<T> {
    pub fn ubah(self, f) {
        var k = []
        for _, v in self.d { k = arr::push(k, f(v)) }
        return S { d: k }
    }
    pub fn tiap(self, f) { for _, v in self.d { f(v) } }
}
struct S2<T> { pub d: dict<T> }
impl<T> S2<T> {
    pub fn ubah(self, f) {
        var d = dict::new()
        for _, v in dict::values(self.d) {
            let y = f(v)
            d = dict::set(d, y, y)
        }
        return S2 { d: d }
    }
}
pub fn main() { let a = S { d: [1, 2] }
  a.tiap(|x| wok(x))
  wok(a.ubah(|x| x * 2).d)
  let b = S2 { d: {"1": 1, "2": 2} }
  wok(b.ubah(|x| x * 2).d) }
"#),
    // Fase GENERIK: struct generik dimonomorfisasi per susunan argumen tipe.
    ("struct generik: literal, method, fungsi generik, tipe dari tempat hasil", r#"package main
struct Kotak<T> { pub isi: []T, pub nama: string }
impl<T> Kotak<T> {
    pub fn tambah(self, x: T) -> Kotak<T> { return Kotak { isi: arr::push(self.isi, x), nama: self.nama } }
    pub fn banyak(self) -> int { return len(self.isi) }
    pub fn pertama(self) -> Option<T> { return arr::first(self.isi) }
}
fn baru<T>(nama: string) -> Kotak<T> { return Kotak { isi: [], nama: nama } }
fn id<T>(x: T) -> T { return x }
pub fn main() {
    var k: Kotak<int> = baru("angka")
    k = k.tambah(3)
    k = k.tambah(4)
    wok(k.banyak()); wok(k.pertama()); wok(k); wok(typeof(k))
    var t: Kotak<string> = baru("teks")
    t = t.tambah("a")
    wok(t); wok(id(5)); wok(id("x"))
    let l = Kotak { isi: [1.5], nama: "pecahan" }
    wok(l.tambah(2.5))
}
"#),
    ("struct generik: dua parameter, impl<U>, operator, hook, field fn, bersarang", r#"package main
struct Pasang<A, B> { pub kiri: A, pub kanan: B }
struct Tumpuk<T> { isi: []T, pub nama: string = "tumpukan" }
struct Titik { pub x: int, pub y: int }
struct Pilih<T> { pub f: fn(T) -> int, pub bawaan: Option<T> }
impl<A, B> Pasang<A, B> {
    pub fn tukar(self) -> Pasang<B, A> { return Pasang { kiri: self.kanan, kanan: self.kiri } }
    pub fn to_string(self) -> string { return "<" + str(self.kiri) + " | " + str(self.kanan) + ">" }
}
impl<U> Tumpuk<U> {
    pub fn dorong(self, x: U) -> Tumpuk<U> { return Tumpuk { isi: arr::push(self.isi, x), nama: self.nama } }
    pub fn ambil(self) -> (Tumpuk<U>, Option<U>) {
        let h = arr::pop(self.isi)
        return (Tumpuk { isi: h[0], nama: self.nama }, h[1])
    }
    pub fn tinggi(self) -> int { return len(self.isi) }
    pub fn eq(self, lain: Tumpuk<U>) -> bool { return self.isi == lain.isi }
}
impl<T> Pilih<T> {
    pub fn nilai(self, x: T) -> int { let f = self.f
      return f(x) }
}
fn kosong<T>() -> Tumpuk<T> { return Tumpuk { isi: [] } }
fn pasang<A, B>(a: A, b: B) -> Pasang<A, B> { return Pasang { kiri: a, kanan: b } }
fn pertama<T>(xs: []T) -> Option<T> { return arr::first(xs) }
fn jumlah(t: Tumpuk<int>) -> int { var s = 0
  var k = t
  for i in 0..t.tinggi() { let r = k.ambil()
    k = r[0]
    s = s + (r[1] ?? 0) }
  return s }
pub fn main() {
    let p = pasang(1, "satu")
    wok(p); wok(p.tukar()); wok(p.tukar().kiri); wok(typeof(p))
    var t: Tumpuk<Titik> = kosong()
    t = t.dorong(Titik { x: 1, y: 2 }).dorong(Titik { x: 3, y: 4 })
    wok(t.tinggi()); wok(t.nama)
    let r = t.ambil()
    wok(r[1]); wok(r[0].tinggi())
    var a: Tumpuk<int> = kosong()
    for i in 0..5 { a = a.dorong(i * i) }
    wok(jumlah(a)); wok(a == a.dorong(1)); wok(a == a)
    let daftar = [pasang(1, 2.5), pasang(3, 4.5)]
    wok(daftar[1].kanan); wok(len(daftar)); wok(daftar)
    let pl = Pilih { f: |s: string| len(s), bawaan: Some("xy") }
    wok(pl.nilai("halo")); wok(pl.bawaan)
    wok(pertama([7, 8])); wok(pertama(["a"]))
    let dalam = pasang(pasang(1, 2), [pasang("a", true)])
    wok(dalam.kiri.kanan); wok(dalam.kanan[0].kiri)
}
"#),
    ("std/heap bertipe: Heap<T, K> lewat tiga mesin", r#"package main
import "std/heap"
pub fn main() { let h = heap::from([5,3,8,1,9,2]); wok(h.len()); wok(h.peek()); wok(h.to_sorted_array()); let r = h.pop(); wok(r[1]); wok(r[0].to_sorted_array()); wok(heap::from_by(["ccc","a","bb"], |s| len(s)).to_sorted_array())
  var k: heap::Heap<string, string> = heap::new()
  k = k.push("b").push("a")
  wok(k); wok(k.pop()[1]); wok(typeof(k))
  let kosong: heap::Heap<int, int> = heap::new()
  wok(kosong.pop()[1]); wok(kosong.peek()) }
"#),
    ("std/mesin/tween: closure dan fungsi bernama ke field fn(float) -> float", r#"package main
import "std/mesin/tween"
pub fn main() {
    var t = tween::baru(0, 10, 2, tween::masuk_kuad)
    t = t.maju(1); wok(t.nilai())
    let u = tween::baru(1.5, 3, 4.0, tween::pantul).maju(3)
    wok(u.nilai()); wok(tween::antara(0, 8, 0.25, tween::keluar_kubik)); wok(tween::linear(2)); wok(tween::sinus(0.5))
}
"#),
    ("math::sign: NaN tetap NaN, tanda mengikuti jenis argumennya", r#"package main
pub fn main() { wok(math::sign(math::NAN), math::sign(-2.5), math::sign(0.0), math::sign(-3), math::sign(7), math::sign(0)) }
"#),
    // Fase SERPIH-3: tiga bentuk yang dulu ditolak atau mematikan program di LLVM.
    ("bilangan bulat beda lebar dan tanda: dibandingkan dan dihitung menurut nilainya", r#"package main
pub fn main() {
    let x: i32 = 5
    let y: i64 = 5
    wok(x == y, x < y, x + y, typeof(x + y))
    let a: u8 = 200
    let b: i8 = -100
    wok(a + b, a - b, a * b, a > b, a == b)
    let c: u64 = 18446744073709551615
    let d: i64 = -1
    wok(c == d, c > d, d < c, d != c)
    let e: i16 = 300
    let f: i64 = 9000000000
    wok(e * f, f / e, f % e)
}
"#),
    ("defer di badan closure: jalan saat closure pulang, lewat return maupun ekor", r#"package main
fn pakai(f: fn(int) -> int) -> int { return f(3) }
pub fn main() {
    var jml = 0
    let g = |a: int| -> int {
        defer wok("keluar", a)
        if a > 2 { return a * 10 }
        jml += a
        a
    }
    wok(g(1), g(5), jml)
    wok(pakai(|x| { defer wok("dalam"); x + 1 }))
}
"#),
    ("goroutine yang gagal berhenti sendirian: defer-nya jalan, main lanjut", r#"package main
fn gagal() {
    defer wok("defer goroutine")
    let a = [1]
    wok(a[5])
}
pub fn main() {
    spawn { gagal() }
    time::sleep(0.05)
    wok("main lanjut")
}
"#),
    // Fase SAPU-29: temuan dua sapuan builtin (contoh benar, dan argumen angka berganti jenis).
    ("env::set tidak menjawab apa-apa; handle jawa:: tampil dengan kind-nya", r#"package main
pub fn main() {
    wok(typeof(env::set("JRG_SAPU29", 1)), env::get("JRG_SAPU29"))
    let p = jawa::alloc(5)
    let a = jawa::array(2)
    let b = jawa::buffer(2)
    wok(p, a, b)
    wok(p.id, a.kind, typeof(b))
    jawa::array_set(a, 0, 9)
    jawa::array_push(a, 4)
    wok(jawa::array_get(a, 0), jawa::array_get(a, 2), jawa::array_len(a))
    wok(math::degrees(180), math::radians(3.5), math::is_finite(1), math::log(8, 2))
}
"#),
    // Fase PINJAM-LLVM: argumen ke parameter yang cuma dibaca tidak disalin lagi, jadi yang
    // DIKEMBALIKAN dari pinjaman (self, parameter, elemen `for`) harus nilai sendiri.
    ("tugas yang gagal dan tidak pernah diambil hasilnya tidak menghentikan program", r#"package main
fn bagi(a: int, b: int) -> int { return a / b }
pub fn main() {
    let f = Future::new(bagi, 6, 0)
    let g = Task::spawn(bagi, 6, 2)
    wok("jalan terus")
    wok(task::join(g))
    time::sleep(0.02)
    wok(future::is_done(f))
}
"#),
    ("`Self` di tanda tangan dan badan method adalah tipe penerimanya", r#"package main
struct T { pub x: int }
impl T { fn baru(x: int) -> Self { return Self { x: x } }
 fn tambah(self, n: int) -> Self { return Self { x: self.x + n } }
 fn sama(self, o: Self) -> bool { return self.x == o.x }
 fn daftar(self) -> []Self { return [self, Self { x: 0 }] } }
struct A { pub x: int }
struct B: A { pub y: int }
impl A { fn buat(self) { return Self { x: self.x + 1 } } }
struct K<T> { pub v: T }
impl K<T> { fn lagi(self) -> Self { return Self { v: self.v } } }
pub fn main() { let t = T::baru(3)
 wok(t.tambah(4).x, t.sama(T::baru(3)), t.daftar())
 let a = A { x: 1 }
 wok(a.buat(), typeof(a.buat()))
 let k = K { v: 2 }
 wok(k.lagi())
 }
"#),
    ("Option::ok, Result::ok dan Result::err menjawab Option; isinya nilai sendiri", r#"package main
pub fn main() { let o: Option<int> = Some(3)
 let n: Option<int> = None
 let r: Result<int, string> = Ok(4)
 let e: Result<int, string> = Err("x")
 wok(Option::ok(o), Option::ok(n), o.ok(), n.ok())
 wok(r.ok(), r.err(), e.ok(), e.err(), typeof(e.err()))
 wok(e.err().unwrap() + "y", r.ok().unwrap() + 1)
 wok(Result::ok(r), Result::err(e))
 let ra: Result<[]int, string> = Ok([1, 2])
 var x = ra.ok().unwrap()
 x[0] = 9
 wok(x, ra) }
"#),
    ("predikat HOF memakai truthiness; enumerate/zip/list telanjang; str::sub satu argumen", r#"package main
pub fn main() { wok(str::sub("a,b"), str::slice("a,b"), str::substring("a,b"))
 wok(list("ab"), list([1, 2]), typeof(list("ab")))
 wok(arr::count([0, 1, 2], |x| x), arr::count_if([0, 1, 2], |x| x), arr::find([0, 1, 2], |x| x), arr::find_idx([0, 3], |x| x), arr::partition([0, 1, 2], |x| x))
 wok(arr::filter([0, 1, 2, 0, 3], |x| x), arr::filter(["", "a"], |s| s), [0.0, 1.5].filter(|x| x))
 wok(arr::any(["", "a"], |s| s), arr::all(["", "a"], |s| s), [1, 2].any(|x| x - 1), [[], [1]].filter(|a| a))
 wok(enumerate([10, 20]), zip([1, 2], ["a", "b"]))
 wok(arr::count([1, 2, 3], |x| x > 1), arr::partition([1, 2, 3], |x| x % 2 == 0)) }
"#),
    ("jawa::array_pop, array_to_list, buffer_fill, buffer_to_hex, sizeof", r#"package main
pub fn main() { let a = jawa::array(2)
 jawa::array_set(a, 0, 5)
 jawa::array_set(a, 1, 6)
 jawa::array_push(a, 7)
 wok(jawa::array_to_list(a), typeof(jawa::array_to_list(a)))
 let p = jawa::array_pop(a)
 wok(p, typeof(p), jawa::array_len(a))
 wok(jawa::array_pop(a), jawa::array_pop(a))
 let b = jawa::buffer(3)
 let r = jawa::buffer_fill(b, 171)
 wok(r, typeof(r), jawa::buffer_to_hex(b), jawa::buffer_get(b, 2))
 wok(jawa::sizeof(a), jawa::sizeof(b), jawa::sizeof(jawa::alloc(1)), typeof(jawa::sizeof(b)))
 }
"#),
    ("json::set dan json::merge menjawab objek baru", r#"package main
pub fn main() { let o = {"a": 1, "b": 2}
 let p = json::set(o, "c", 3)
 wok(p, o, json::set(o, "a", 9))
 wok(json::merge(o, {"b": 7, "z": 1}), json::merge({"a": 1}, {"a": 1}))
 let j = json::parse("{\"k\": [1, 2], \"s\": \"x\"}")
 wok(json::set(j, "n", 5))
 wok(json::stringify(json::merge(j, json::parse("{\"s\": 2}"))))
 }
"#),
    ("pinjaman: yang dikembalikan dari self atau parameter yang cuma dibaca adalah nilai sendiri", r#"package main
struct Q { pub xs: []int, pub ys: [][]int }
struct K { pub xs: []int }
impl Q {
    pub fn a(self) -> Option<[]int> { return Some(self.xs) }
    pub fn b(self) -> ([]int, int) { return (self.xs, 1) }
    pub fn c(self, k: bool) -> []int { return k $ self.xs : self.xs }
    pub fn d(self) -> []int { self.xs }
    pub fn e(self) -> [][]int { return [self.xs] }
    pub fn g(self) -> []int { return match 1 { _ => self.xs } }
    pub fn h(self) -> int { for i, y in self.ys { y[0] = 5 }
        return 0 }
    pub fn k(self) -> fn() -> int { return || self.xs[0] }
    pub fn m(self) -> ([]int, []int) { return self.xs, self.ys[0] }
}
fn pa(p: []int) -> Option<[]int> { return Some(p) }
fn pb(p: []int) -> K { return K { xs: p } }
fn pc(p: [][]int) -> []int { return p[0] }
fn pd(p: []int) -> []int { p }
fn pe(p: [][]int, i: int) -> []int { if i > 0 { return p[1] }
    return arr::first(p).unwrap() }
fn pf(p: [][]int) -> []int { for _, y in p { return y }
    return [] }
fn pg(p: []int) -> int { return p[0] + len(p) }
fn ph(k: K) -> []int { return k.xs }
fn baca(p: [][]int) -> int { return pg(p[1]) + pg(pc(p)) }
pub fn main() {
    var q = Q { xs: [1, 2], ys: [[1]] }
    var a = q.a().unwrap()
    a[0] = 9
    var b = q.b()
    b.0[0] = 9
    var c = q.c(true)
    c[0] = 9
    var d = q.d()
    d[0] = 9
    var e = q.e()
    e[0][0] = 9
    var g = q.g()
    g[0] = 9
    let _ = q.h()
    let k = q.k()
    q.xs[0] = 40
    var m = q.m()
    m.0[1] = 9
    m.1[0] = 9
    wok(q.xs, q.ys, k())
    var x: []int = [1, 2]
    var xx: [][]int = [[1, 2], [3]]
    var ra = pa(x).unwrap()
    ra[0] = 9
    var rb = pb(x)
    rb.xs[0] = 9
    var rc = pc(xx)
    rc[0] = 9
    var rd = pd(x)
    rd[0] = 9
    var re = pe(xx, 0)
    re[0] = 9
    var re2 = pe(xx, 1)
    re2[0] = 9
    var rf = pf(xx)
    rf[0] = 9
    var kk = K { xs: [7, 8] }
    var rh = ph(kk)
    rh[0] = 9
    wok(x, xx, kk.xs, pg(x), baca(xx))
}
"#),
    ("elemen yang diambil bawaan dan elemen for adalah salinan; tumbuh lewat tangkapan closure", r#"package main
struct K { pub xs: []int }
pub fn main() {
    var ys: [][]int = [[1], [2]]
    var a = ys.first().unwrap()
    a[0] = 10
    var c = arr::get(ys, 1).unwrap()
    c[0] = 12
    var d = arr::last(ys).unwrap()
    d[0] = 13
    var e = arr::find(ys, |v: []int| true).unwrap()
    e[0] = 14
    var g = arr::get_or(ys, 0, [0])
    g[0] = 16
    var dflt: []int = [0]
    var g2 = arr::get_or(ys, 9, dflt)
    g2[0] = 16
    var o = Some(ys[0])
    var u = o.unwrap()
    u[0] = 17
    var u2 = o.unwrap_or([0])
    u2[0] = 18
    var kosong: Option<[]int> = None
    var u3 = kosong.unwrap_or(dflt)
    u3[0] = 18
    var dd: dict<[]int> = dict::new()
    dd["a"] = [1]
    var v = dict::get(dd, "a").unwrap()
    v[0] = 19
    for i, y in ys { y[0] = 5 }
    for _, y in ys { var z = y
        z[0] = 6 }
    var jumlah = 0
    for _, y in ys { jumlah += y[0] }
    wok(ys, o, dd, dflt, jumlah)
    var a2: []int = []
    let tambah = |x: int| { a2 = a2 + [x] }
    for i in 0..5 { tambah(i) }
    a2 += [9]
    tambah(7)
    let beku = move || len(a2)
    let awal = move || a2[0]
    let tulis = move |v: int| { a2[0] = v
        return a2[0] }
    a2 = a2 + [1]
    a2[0] = 44
    wok(a2, beku(), awal(), tulis(3), a2[0])
}
"#),
    ("arr::swap: salinan dengan dua elemen ditukar", r#"package main
pub fn main() { let a = [1, 2, 3]
  wok(arr::swap(a, 0, 2)); wok(arr::swap(a, 1, 1)); wok(a); wok(arr::swap(["x", "y"], 1, 0)) }
"#),
    // Fase PETA: dict LLVM jadi tabel hash (primitif C). Yang dikunci: kepemilikan (salinan,
    // parameter, elemen array, iterasi sambil menyisip), urutan tampil, dan 60 ribu kunci acak —
    // ukuran yang dulu menghabiskan memori.
    ("dict tabel hash: alias, urutan, hapus, gabung, banding, 60 ribu kunci", r#"package main
fn isi(d, n) { for i in 0..n { d[str(i * 3 % 17)] = i }
  return d }
fn tambah(d) { d["zz"] = 1
  return len(d) }
pub fn main() {
    var d = {"m": 0}
    for i in 0..30 { d[str((i * 7) % 31)] = i }
    wok(len(d)); wok(d["21"]); wok(dict::has(d, "30")); wok(dict::has(d, "31")); wok(dict::get(d, "7")); wok(dict::get(d, "x"))
    wok(dict::keys(d))
    d["0"] = 100; d["a"] = 5
    wok(d)
    var e = d
    e["baru"] = 1
    for i in 0..40 { e[str(i + 100)] = i }
    wok(len(d)); wok(len(e)); wok(dict::has(d, "baru")); wok(dict::has(e, "139")); wok(dict::has(d, "139"))
    wok(tambah(d)); wok(len(d)); wok(dict::has(d, "zz"))
    let f = isi(d, 20)
    wok(len(f)); wok(len(d)); wok(f["16"]); wok(dict::has(d, "16"))
    var n = 0
    for k, v in d { d[k + "!"] = v
      n = n + 1 }
    wok(n); wok(len(d))
    for k in d { if len(k) > 2 { d = dict::remove(d, k) } }
    wok(dict::keys(d))
    var g = dict::merge(d, {"q": 9, "0": 1})
    g["k"] = 2
    wok(g == d); wok(len(g)); wok(dict::values(g)[0])
    var h = {"x": 1}
    var i2 = {"x": 1}
    h["b"] = 2; h["a"] = 3
    i2["a"] = 3; i2["b"] = 2
    wok(h == i2); wok(h); wok(i2)
    let xs = [h, i2]
    var y = xs[1]
    y["c"] = 0
    wok(xs); wok(y)
    var kosong = dict::remove({"a": 1}, "a")
    kosong["p"] = 1
    wok(kosong)
    var besar = {"s": 0}
    for i in 0..60000 { besar[str(i * 7919 % 100003)] = i }
    var s = 0
    for i in 0..60000 { s = s + besar[str(i * 7919 % 100003)] }
    wok(len(besar)); wok(s); wok(dict::keys(besar)[1]); wok(besar[dict::keys(besar)[4000]])
    besar["zzz"] = 1
    wok(dict::has(besar, "zzz")); wok(dict::has(besar, "99999x")); wok(besar[str(59999 * 7919 % 100003)])
}
"#),
    ("dict: alias lewat fungsi, closure, iterasi, salinan", r#"package main

fn ubah(d) { d["a"] = 99
  d["z"] = 5
  return d["a"] }
fn buat() { var d = {"a": 1}
  return d }
pub fn main() {
    var d = {"a": 1, "b": 2}
    wok(ubah(d)); wok(d)
    var e = d
    e["a"] = 7; e["c"] = 3
    wok(d); wok(e)
    let xs = [d, d]
    var y = xs[0]
    y["b"] = 50
    wok(xs); wok(y)
    var f = buat()
    f["q"] = 1
    wok(f); wok(buat())
    let g = || { d["a"] = 1000 }
    g()
    wok(d)
    for k, v in d { d[k] = v + 1 }
    wok(d)
    var h = dict::remove(d, "a")
    h["a"] = 0
    wok(d); wok(h); wok(dict::merge(d, h)); wok(dict::keys(h)); wok(dict::values(h)); wok(d == e); wok(dict::has(h, "b")); wok(dict::get(h, "zz"))
}
"#),
    ("dict: anotasi `dict`/`dict<V>`, kunci bukan teks, dict::set", r#"package main
pub fn main() { var d: dict<string, int> = {"a": 1}
 var e: dict<int> = {"b": 2}
 var f: dict = {"c": 3}
 wok(d, e, f)
 var g = {1: "x", 20: "y"}
 wok(g); wok(g[1]); wok(g["20"]); wok(dict::has(g, 1)); g[2.5] = "p"; g[true] = "q"
 let r = 'k'
 g[r] = "rune"
 wok(g); wok(dict::get(g, 2.5)); g = dict::set(g, 7, "tujuh"); wok(g); wok(dict::keys(g)) }
"#),
    ("dict telanjang di field struct, dict::set di tempat, dict::get_or", r#"package main
struct Set { pub d: dict }
fn dari(a) { var d = dict::new()
  for _, x in a { d = dict::set(d, x, x) }
  return Set { d: d } }
fn hitung(teks) { var c = dict::new()
  for _, k in str::split(teks, " ") { c = dict::set(c, k, dict::get_or(c, k, 0) + 1) }
  return c }
pub fn main() {
    let s = dari([3, 1, 2, 3, 1])
    wok(dict::len(s.d)); wok(dict::values(s.d)); wok(dict::has(s.d, 2)); wok(dict::has(s.d, 9))
    let t = dari(["b", "a"])
    wok(dict::keys(t.d)); wok(t.d)
    var d = {"a": 1}
    let e = dict::set(d, "b", 2)
    wok(d); wok(e)
    wok(hitung("a b a c a b"))
    var besar = dict::new()
    for i in 0..3000 { besar = dict::set(besar, i * 7 % 3001, i) }
    wok(len(besar)); wok(besar[7])
}
"#),
    ("argumen method berparameter tanpa anotasi dievaluasi SEKALI", r#"package main
struct P { pub n: int }
impl P { pub fn m(self, x) { return x + self.n } }
fn efek() { wok("efek")
 return 1 }
pub fn main() { let p = P { n: 1 }
 wok(p.m(efek())) }
"#),
    ("arr::sort atas elemen bertag: angka campur, teks, stabil", r#"package main
struct K { pub isi: array }
pub fn main() {
    wok(arr::sort(K { isi: [3, 1.5, 2, 2.0, 1] }.isi)); wok(arr::sort(K { isi: ["b", "a", "c"] }.isi))
    wok(arr::sort(K { isi: [true, false] }.isi)); let e: []int = []
    wok(arr::sort(K { isi: e }.isi))
}
"#),
    // Fase BUNGKUS: `array<T>` yang masuk field `array` telanjang dikotak per elemen, dan
    // nilai bertag yang menuju variabel bertipe dibuka dengan pemeriksaan tag.
    ("array bertipe masuk field `array` telanjang, lalu dibaca kembali", r#"package main
struct Kotak { pub isi: array }
fn jumlah(k) { var s = 0
  for _, x in k.isi { s = s + x }
  return s }
pub fn main() {
    let a = [1, 2, 3]
    let k = Kotak { isi: a }
    wok(k.isi); wok(len(k.isi)); wok(k.isi[1]); wok(jumlah(k))
    let t = Kotak { isi: ["a", "b"] }
    wok(t.isi); wok(typeof(t.isi[0])); wok(typeof(k.isi[0]))
    var b = [4.5]
    b = arr::push(b, 2.5)
    let f = Kotak { isi: b }
    wok(f.isi); wok(a)
    var s = 0
    s = k.isi[2]
    wok(s + 1)
    var u = 7
    u = t.isi[0]
    wok(u)
    let e: []int = []
    wok(Kotak { isi: e }.isi)
}
"#),
    // Fase SEPARUH: `Ok`/`Err`/`None` yang separuh tipenya datang dari `return` LAIN di fungsi
    // tanpa anotasi, termasuk di dalam tuple.
    ("separuh tipe: Ok dan Err, Some dan None, tuple berisi None", r#"package main
fn bagi(a, b) {
    if b == 0 { return Err("bagi nol") }
    return Ok(a / b)
}
fn cari(xs, x) {
    if len(xs) == 0 { return None }
    for i, v in xs { if v == x { return Some(i) } }
    return None
}
fn pasang(n) {
    if n < 0 { return (n, Option::None) }
    return (n, Some("ada"))
}
fn ekst(s) {
    match str::index_of(s, ".") { None => return Option::None, Some(i) => if i < 1 { return Option::None }, }
    return Option::Some(str::sub(s, 1, len(s)))
}
pub fn main() {
    wok(bagi(6, 3)); wok(bagi(1, 0))
    match bagi(9, 3) { Ok(v) => wok(v), Err(e) => wok(e) }
    wok(cari([4, 5, 6], 6)); wok(cari([1], 7)); wok(cari([], 1))
    wok(pasang(-1)); wok(pasang(2)); wok(ekst("a.b")); wok(ekst("ab"))
}
"#),
    ("arr:: bentuk namespace: pop, first, last, get, get_or, take, skip", r#"package main
fn pecah(daftar, n) {
    var keluar = []
    var bagian = []
    for i in daftar {
        bagian = arr::push(bagian, daftar[i])
        if bagian.len() == n { keluar = arr::push(keluar, bagian)
            bagian = [] }
    }
    return keluar
}
fn kiri(ps) { var k = []
    for i in ps { let p = ps[i]
        k = arr::push(k, p.0) }
    return k }
pub fn main() {
    let a = [3, 4, 5]
    wok(arr::pop(a)); wok(arr::first(a)); wok(arr::last(a)); wok(arr::get(a, 1)); wok(arr::get(a, 9)); wok(arr::get_or(a, 9, 7))
    let e: []int = []
    wok(arr::pop(e)); wok(arr::last(e))
    wok(arr::take(a, 2)); wok(arr::take(a, 9)); wok(arr::take(a, 0)); wok(arr::skip(a, 1)); wok(arr::skip(a, 9))
    wok(pecah([1, 2, 3, 4], 2)); wok(kiri([(1, "a"), (2, "b")]))
}
"#),
    ("str::join, str::sub, dan `for j, c in teks`", r#"package main
fn potong(p) { var k = []
    for _, b in str::split(p, "/") { if len(b) > 0 { k = arr::push(k, b) } }
    return k }
pub fn main() {
    let n = "abé.cd"
    wok(str::join(["a", "b"], "-")); wok(str::join([], "-")); wok(["x", "y"].join("+")); wok(str::join(potong("/usr//lib/"), "/"))
    wok(str::sub(n, 1, 3)); wok(n.sub(4, len(n))); wok(str::sub(n, 2, 2)); wok(str::substring(n, 0, 2))
    for j, c in n { wok_(j); wok_(" "); wok_(c); wok_(" "); wok(c == '.') }
}
"#),
    // Fase SIMPUL-1: closure tanpa anotasi yang diserahkan ke fungsi tanpa anotasi — tipe
    // parameternya dibaca dari cara BADAN fungsi itu memakainya, termasuk di modul `std/`.
    ("closure tanpa anotasi ke fungsi pemakai: map, filter, lipat, panggil dua kali", r#"package main
fn petakan(daftar, f) { var keluar = []
  for _, x in daftar { keluar = arr::push(keluar, f(x)) }
  return keluar }
fn saring(daftar, pred) { var keluar = []
  for _, x in daftar { if pred(x) { keluar = arr::push(keluar, x) } }
  return keluar }
fn lipat(daftar, awal, f) { var a = awal
  for _, x in daftar { a = f(a, x) }
  return a }
fn dua_kali(f, x) { return f(f(x)) }
pub fn main() {
  let k = 10
  wok(petakan([1, 2, 3], |x| x * 2 + k))
  wok(petakan(["a", "b"], |s| s + "!"))
  wok(saring([1, 2, 3, 4], |x| x % 2 == 0))
  wok(lipat([1, 2, 3], 0, |a, x| a + x))
  wok(dua_kali(|x| x + 3, 4))
}"#),
    // Fase TUMBUH-LLVM: pertumbuhan di tempat tidak boleh membocorkan alias ke nama lain,
    // ke pemanggil, ke global yang sudah disalin, atau antar-putaran loop.
    ("tumbuh di tempat: salinan, parameter, global, loop, closure, a + a", r#"package main
var G = []
fn tumbuh(d, x) { d = d + [x]
  d = arr::push(d, x * 2)
  return d }
fn isi_global(n) { for i in 0..n { G = arr::push(G, i) } }
fn bikin(n) { var k = []
  for i in 0..n { k = arr::push(k, i * i) }
  return k }
pub fn main() {
  var a = [1, 2]
  var b = a
  a = a + [3]
  a += [4, 5]
  b = arr::push(b, 99)
  wok(a, b)
  a = a + a
  wok(a, len(a))
  let c = tumbuh(a, 7)
  wok(len(a), len(c), c[len(c) - 1])
  var d = bikin(5)
  var e = d
  d = arr::push(d, -1)
  e[0] = 42
  wok(d, e)
  for r in 0..3 { var k = []
    for i in 0..r + 2 { k = arr::push(k, r * 10 + i) }
    k = arr::concat(k, [r])
    wok(k) }
  isi_global(4)
  let h = G
  isi_global(2)
  wok(G, h)
  var t = ["a"]
  for i in 0..3 { t = arr::push(t, "s" + str(i)) }
  let tambah = |x| { a = arr::push(a, x) }
  tambah(1000)
  wok(t, a[len(a) - 1], len(a))
  var kosong = []
  kosong = kosong + []
  kosong = arr::push(kosong, true)
  wok(kosong)
}"#),
    // Fase SIMPUL-3: nama yang diikat pola `match` punya tipe di penyimpul (`Some(v) => v`), dan
    // field `array` tanpa tipe elemen disimpan bertag — satu tata letak untuk isi apa pun.
    ("pola match berpengikat di penyimpul, iterator::filter_map, field array telanjang", r#"package main
import "std/iterator"
struct Kotak { pub isi: array, pub n: int = 0 }
impl Kotak {
  fn tambah(self, x) { return Kotak { isi: arr::push(self.isi, x), n: self.n + 1 } }
  fn panjang(self) { return len(self.isi) }
}
fn pilih(d, f) { var k = []
  for _, x in d { match f(x) { Some(v) => { k = arr::push(k, v) }
    None => {} } }
  return k }
fn atau_nol(d, f) { var k = []
  for _, x in d { let r = f(x)
    k = arr::push(k, r ?? 0) }
  return k }
pub fn main() {
  let a = [3, 1, 2]
  wok(pilih(a, |x| x > 1 $ Some(x * 10) : None), atau_nol(a, |x| x > 1 $ Some(x) : None))
  wok(iterator::filter_map(a, |x| x > 1 $ Option::Some(x * 10) : Option::None))
  var k = Kotak { isi: [] }
  k = k.tambah(1)
  k = k.tambah(2)
  wok(k.panjang(), k.n, k.isi, k.isi[0], k)
}"#),
    // Fase SIMPUL-2: fungsi yang mengembalikan `Some`/`None` tanpa anotasi (tata letaknya dibawa
    // pulang dari salinan penduga), `for … in range`, dan parameter-fungsi yang DITERUSKAN.
    ("closure tanpa anotasi: Option dari penduga, range, penerusan, std/iterator fold/find", r#"package main
import "std/iterator"
fn cari(daftar, pred) { for i in daftar { if pred(daftar[i]) { return Some(daftar[i]) } }
  return None }
fn isi(n, f) { var keluar = []
  for _, i in range(0, n) { keluar = arr::push(keluar, f(i)) }
  return keluar }
fn lipat(d, f, awal) { var a = awal
  for _, x in d { a = f(a, x) }
  return a }
fn lipat2(d, f, awal) { return lipat(d, f, awal) }
pub fn main() {
  let a = [3, 1, 2]
  wok(cari(a, |x| x < 3), cari(a, |x| x > 9))
  wok(isi(4, |i| i * i))
  wok(lipat2(a, |s, x| s + x, 0), iterator::fold(a, |s, x| s * x, 1), iterator::reduce(a, |s, x| s + x, 0))
  wok(iterator::find(a, |x| x > 1), iterator::any(a, |x| x == 2), iterator::all(a, |x| x > 0))
}"#),
    ("std/iterator lewat LLVM: map, filter, each dengan closure tanpa anotasi", r#"package main
import "std/iterator"
pub fn main() {
    wok(iterator::map([1, 2], |x| x * 2))
    wok(iterator::filter([1, 2], |x| x > 1))
    wok(typeof(iterator::each([1], |x| x)))
}"#),
    ("panik: pesan dirakit, keluaran sebelumnya utuh — lihat GAGAL_SAAT_JALAN", r#"package main
fn aman(x) { if x < 0 { panik("negatif: " + str::to_string(x)) }
  return x * 2 }
pub fn main() { wok(aman(4)) }"#),
    // Fase LEBAR-LLVM: tepat di batas masih jalan, dan yang sengaja membungkus ditulis.
    ("int 64 bit: tepi yang muat, dan math::wrap_*", r#"package main
pub fn main() {
    var x = 9223372036854775806
    x += 1
    var m = -9223372036854775807
    m = m - 1
    wok(x, m, -x, math::abs(-x), [9223372036854775806, 1].sum())
    var h: uint = 1469598103934665603
    for i in 0..5 { h = math::wrap_mul(h ^ (i as uint), 1099511628211) }
    wok(h, math::wrap_sub(0, 1), math::wrap_add(18446744073709551615, 2))
}"#),
    // Fase DUGA: tipe kembalian fungsi tanpa anotasi dibaca dari penurunan badannya.
    ("kembalian tanpa anotasi: match berpola pengikat, ??, fungsi pustaka", r#"package main
enum E { A(int), B }
fn g(e) { return match e { E::A(n) => n, E::B => -1 } }
fn m(o: Option<int>) { return o ?? 5 }
fn p(x: int) { return math::abs(x) }
pub fn main() { wok(g(E::A(3)), g(E::B), m(Option::Some(1)), m(Option::None), p(-5), typeof(p(-5))) }"#),
    ("kembalian tanpa anotasi: fn bersarang, method, default, tuple, rekursi", r#"package main
var G = 7
struct K { pub v: int = 0 }
impl K {
    fn ambil(self) { return self.v }
    fn pasangan(self) { return (self.v, "k") }
}
fn h(a, b = a + 1) { return b }
fn k(a = G) { return a }
fn luar() { let r = kedua(1); fn kedua(x) { return x + 100 }; return r }
fn fakt(n) { if n < 2 { return 1 }
    return n * fakt(n - 1) }
pub fn main() {
    wok(K { v: 5 }.ambil(), K { v: 2 }.pasangan(), h(3), k(), k(99), luar(), fakt(10))
}"#),
    // Fase PACU-3: literal diperiksa lebarnya, dan `-2^63` tetap sah sebagai operand `-`.
    ("literal tepi 64 bit", "package main\npub fn main() { let x: u64 = 18446744073709551615\n let y: i8 = -128\n wok(-9223372036854775808, 9223372036854775807, x, y) }"),
    // Fase LLVM-17: `self` dulu penunjuk ke milik pemanggil, `wok` mencetak di tengah evaluasi
    // argumennya, tiap nilai fungsi `function`, dan geseran >= lebar adalah poison.
    ("penerima disalin, urutan cetak, typeof closure, geseran", r#"package main
struct P { pub n: int, pub xs: []int }
impl P {
    fn naik(self) -> int { self.n += 1; return self.n }
    fn dua(self) -> int { return self.naik() + self.n }
    fn isi(self) -> P { self.xs[0] = 7; self.n = 3; return self }
    fn baca(self) -> int { return self.n + self.xs[0] }
    fn lewat_closure(self) -> int { let f = || { self.n = 50; return self.n }; return f() + self.n }
}
fn tambah(a: int, b: int) -> int { return a + b }
fn f(n: int) -> int { wok_("[", n, "]"); return n }
pub fn main() {
    var p = P { n: 1, xs: [1, 2] }
    wok(p.naik(), p.n, p.dua(), p.n)
    let q = p.isi()
    wok(p, q, p.baca(), q.baca())
    wok(p.lewat_closure(), p.n)
    wok(f(1), f(2))
    let g = |x: int| x + 1
    let k = 5
    let h = |x: int| x + k
    let t = tambah
    wok(typeof(g), typeof(h), typeof(tambah), typeof(t), g(1), h(1), t(1, 2))
    let n = 70
    let z = 0
    wok(-8 >> n, 8 >> n, z << n, 1 << 3, 256 >> 4, -256 >> 4, 5 << 0)
}"#),
    ("method default trait, hook tampilan darinya, dan teks + agregat", r#"package main
struct B { pub n: int }
impl Bentuk for B { fn luas(self) -> int { return self.n * self.n } }
trait Bentuk {
    fn luas(self) -> int
    fn sapa(self) -> string = "dari trait"
    fn to_string(self) -> string { return "Bentuk luas " + str(self.luas()) }
    fn dobel(self) -> int { return self.luas() * 2 }
}
struct A { pub n: int }
impl Bentuk for A {
    fn luas(self) -> int { return self.n }
    fn sapa(self) -> string { return "milik A" }
}
struct P { pub a: int }
enum E { X(int), Y }
struct V { pub variant: string }
pub fn main() {
    let a = A { n: 3 }
    let b = B { n: 4 }
    wok(a.sapa(), b.sapa(), a.dobel(), b.dobel())
    wok(a, b, [a], "x" + b, a.to_string())
    let p = P { a: 1 }
    wok("x" + p, "x" + [1, 2], "x" + (1, "a"), "x" + E::X(2), "x" + E::Y, [1] + "y", p + "z")
    let v = V { variant: "None" }
    wok(match v { None => "none", _ => "lain" }, match p { Y => "y", _ => "lain" })
}"#),
    // Fase LLVM-16: tanpa anotasi, kembalian ternary/`if … else`/`match` dulu ditebak `()`
    // dan nilainya dibuang tanpa kata — `wok(f(0), f(1))` mencetak `() ()`.
    ("kembalian ternary, if, dan match tanpa anotasi", r#"package main
fn f(n) { return n == 0 $ true : false }
fn g(e) { return match e { 1 => 10, _ => 20 } }
fn h(n) { if n > 0 { "pos" } else { "neg" } }
fn k(n) { return if n > 0 { 1.5 } else { 2.5 } }
pub fn main() {
    wok(f(0), f(1), g(1), g(2), h(1), h(-1), k(1))
}"#),
    // `math::pow` selalu pecahan, dan min/max memakai rumus acuan `a < b $ a : b`.
    ("math: pow selalu pecahan, min dan max seperti acuan", r#"package main
pub fn main() {
    wok(math::pow(2, 10), pow(2, 3), math::pow(2, -1), math::pow(2.0, 0.5))
    wok(math::min(math::NAN, 1.0), math::min(1.0, math::NAN), math::max(math::NAN, 1.0))
    wok(math::min(-0.0, 0.0), math::min(0.0, -0.0), math::max(3, 2), math::min(2.5, 1.5))
}"#),
    // Fase SERPIH: `a, _ = …` dulu ditolak LLVM ("`_` bukan variabel yang bisa dialamati").
    ("pembuang: `_ = f()` dan `a, _ = …` membuang nilainya", r#"package main
fn f() -> int {
    wok("f")
    return 5
}
pub fn main() {
    _ = f()
    var a = 1
    a, _ = 7, f()
    wok(a)
}"#),
    // Fase RUANG: fungsi milik program menang atas bawaan bernama sama, di tiga mesin —
    // dulu LLVM menjawab `abs(-5)` dengan bawaannya dan menolak `len(1, 2, 3)`.
    (
        "fungsi milik program menang atas bawaan bernama sama",
        "package main\nfn len(a, b, c) { return a + b + c }\nfn abs(x) { return 7 }\npub fn main() {\n    wok(len(1, 2, 3), abs(-5), ::len(\"ab\"), ::abs(-5))\n}\n",
    ),
    // Fase TERM: `exit` satu aturan di tiga mesin.
    (
        "exit: kode 0 sesudah keluaran, sisanya tidak jalan",
        "package main\npub fn main() {\n    wok(\"sebelum\")\n    exit(0)\n    wok(\"tidak sampai\")\n}\n",
    ),
    // `()` yang ditulis adalah unit, di tiga mesin (dulu tuple kosong).
    (
        "unit: () yang ditulis sama dengan unit yang dijawab fungsi",
        "package main\nfn f() { }\npub fn main() {\n    wok(typeof(()), f() == (), () == ())\n}\n",
    ),
    // Fase KEMBALIAN: yang tidak menjawab apa-apa menjawab `unit` — LLVM sudah
    // begitu sejak dulu, dua mesin acuan menjawab `nil`.
    (
        "jawa::set dan jawir::free menjawab unit",
        r#"package main
pub fn main() {
    let p = jawa::alloc(1)
    wok(typeof(jawa::set(p, 2)), jawa::get(p))
    let a = jawa::array(2)
    wok(typeof(jawa::array_set(a, 0, 7)), typeof(jawir::free(p)))
    let u = jawa::array_push(a, 1)
    wok(1, u, typeof(u))
}
"#,
    ),
    // Fase KURUNG: penjaganya menyentuh pintu yang dilewati SETIAP pemanggilan
    // method, jadi sisi positifnya dikunci berdampingan.
    (
        "pemanggilan method dan pseudo-field tetap jalan",
        r#"package main
struct P { pub a: int }
impl P { fn dua(self) { return self.a * 2 } }
pub fn main() {
    let p = P { a: 5 }
    wok(p.dua())
    let s = "halo"
    wok(s.len, s.upper())
}
"#,
    ),
    // Fase POLA-FIELD: sisi POSITIF penjaga pola field. Penjaga yang menolak
    // semuanya juga menghijaukan tabel penolakan, jadi batasnya dikunci di sini.
    (
        "pola sebagian field tetap cocok",
        r#"package main
struct P { pub a: int, pub b: int }
pub fn main() {
    let p = P { a: 7, b: 2 }
    match p { P { a } => wok(a), _ => wok("lain") }
    let q = P { a: 8, b: 3 }
    match q { P { a, .. } => wok(a), _ => wok("lain") }
}
"#,
    ),
    // `byte` bilangan 8 bit tak bertanda di ketiga mesin (Fase KONVERSI) —
    // kasus ini dulu satu-satunya isi `DIVERGENSI_LLVM`.
    (
        "byte: bilangan 8 bit, bukan karakter",
        r#"package main
pub fn main() {
    wok(65 as byte)
    wok((65 as byte) == 65)
}"#,
    ),
    // Tipe hasil dari ANOTASI method struct, di fungsi tanpa anotasi dan di
    // closure. Dulu `f` dipancarkan `void`: nilainya dibuang dan `typeof`
    // menjawab `unit` — hasil salah yang diam.
    (
        "method struct: tipe hasil dari anotasinya",
        r#"package main
struct P { pub n: int }
impl P {
    fn dua(self) -> int { return self.n * 2 }
    fn besar(self) -> bool { return self.n > 1 }
}
fn f(t: P) { return t.dua() }
fn g(t: P) { return P::dua(t) }
pub fn main() {
    let xs = [P { n: 1 }, P { n: 2 }]
    wok(f(P { n: 3 }), typeof(f(P { n: 3 })), g(P { n: 4 }))
    wok(xs.map(|t| t.dua()), xs.map(|t: P| t.dua()), xs.filter(|t| t.besar()))
    wok(arr::map(xs, |t| t.dua()), xs.map(|t| P::dua(t)))
}"#,
    ),
    // Nilai FUNGSI di parameter: tipe hasilnya dari tipenya. Dulu `jalankan`
    // ditebak `()` dan `assert_eq(jalankan(..), 3)` di `closures.jrg` LULUS
    // karena `() == 3` dikompilasi jadi `true` — dua cacat saling menutupi.
    (
        "nilai fungsi di parameter: tipe hasil dari tipenya",
        r#"package main
fn jalankan(f) { return f() }
pub fn main() {
    var arg = 1
    wok(jalankan(|| 3), typeof(jalankan(|| 3)))
    assert_eq(jalankan(|| { arg = arg * 3; return arg }), 3)
    wok(arg)
}"#,
    ),
    // `()` lawan nilai lain: `false`, seperti acuan. Dulu literal `6` menyesuaikan
    // diri ke `()` dan `kosong() == 6` jadi konstanta `true`.
    (
        "unit lawan nilai lain: == lintas tipe",
        r#"package main
fn kosong() { }
pub fn main() {
    let u = kosong()
    wok(u == 6, u != 6, kosong() == 6, kosong() == "teks", kosong() != 0)
}"#,
    ),
    // Bentuk path atas method ber-`self`. Di sini penerimanya diketahui saat
    // KOMPILASI, jadi pemeriksaannya gratis dan tepat.
    (
        "path method di llvm",
        r#"package main
struct P { pub n: int }
impl P { pub fn tambah(self, k: int) -> int { return self.n + k } }
pub fn main() {
    let p = P{n: 1}
    wok(P::tambah(p, 4))
    wok(p.tambah(4))
}
"#,
    ),
    (
        "sebar array di llvm",
        r#"package main
pub fn main() {
    let a = [2, 3]
    let b = [1, ...a, 4]
    wok(b)
    wok(len(b))
}
"#,
    ),
    // `"""` — pembatas ASCII untuk template, di backend ketiga.
    (
        "tiga kutip di llvm",
        r#"package main
pub fn main() {
    let n = 7
    wok("""nilai ${n}
baris dua""")
    wok(«lama ${n * 2}»)
    wok("biasa", "")
}"#,
    ),
    // ── `str::format`: aturan template yang sama dengan interpreter ──────
    ("format: dua desimal",       "package main\npub fn main() { wok(str::format(\"{:.2}\", 3.14159)) }"),
    ("format: nol desimal",       "package main\npub fn main() { wok(str::format(\"{:.0}\", 2.7)) }"),
    ("format: int dapat desimal", "package main\npub fn main() { wok(str::format(\"{:.2}\", 5)) }"),
    ("format: campur",           "package main\npub fn main() { wok(str::format(\"{} = {:.3}\", \"pi\", 3.14159265)) }"),
    ("format: {x} tetap teks",   "package main\npub fn main() { wok(str::format(\"{x} {}\", 1)) }"),
    // Closure `move`. Di backend ini tangkapan berupa kotak heap dan `env`
    // menyimpan PENUNJUK ke tiap kotak; `move` menyimpan penunjuk ke kotak
    // BARU berisi salinan. Kedua arah diuji terpisah.
    ("move llvm: berbagi (biasa)",  "package main\npub fn main() { var n = 1\n let f = || n\n n = 9\n wok(f()) }"),
    ("move llvm: snapshot",         "package main\npub fn main() { var n = 1\n let f = move || n\n n = 9\n wok(f()) }"),
    ("move llvm: dalam->luar putus","package main\npub fn main() { var n = 1\n let f = move || { n = 5\n return n }\n wok(f())\n wok(n) }"),
    ("move llvm: mutasi bertahan",  "package main\npub fn main() { var n = 0\n let f = move || { n = n + 1\n return n }\n wok(f())\n wok(f())\n wok(n) }"),
    ("move llvm: dua nama",         "package main\npub fn main() { var a = 1\n var b = 2\n let f = move || a + b\n a = 10\n b = 20\n wok(f()) }"),
    ("move llvm: tanpa tangkapan",  "package main\npub fn main() { let f = move || 7\n wok(f()) }"),

    // Operator yang didefinisikan pengguna.
    ("operator llvm: a + b",   "package main\nstruct V { pub x: int }\nimpl V {\n  fn add(self, o) -> V { return V{x: self.x + o.x} }\n  fn sub(self, o) -> V { return V{x: self.x - o.x} }\n  fn mul(self, o) -> V { return V{x: self.x * o.x} }\n  fn neg(self) -> V { return V{x: 0 - self.x} }\n  fn eq(self, o) -> bool { return self.x == o.x }\n  fn cmp(self, o) -> int { return self.x - o.x }\n  fn to_string(self) -> string { return \"V\" + fmt::sprint(self.x) }\n}\npub fn main() { wok(V{x:1} + V{x:2}) }"),
    ("operator llvm: a - b",   "package main\nstruct V { pub x: int }\nimpl V {\n  fn add(self, o) -> V { return V{x: self.x + o.x} }\n  fn sub(self, o) -> V { return V{x: self.x - o.x} }\n  fn mul(self, o) -> V { return V{x: self.x * o.x} }\n  fn neg(self) -> V { return V{x: 0 - self.x} }\n  fn eq(self, o) -> bool { return self.x == o.x }\n  fn cmp(self, o) -> int { return self.x - o.x }\n  fn to_string(self) -> string { return \"V\" + fmt::sprint(self.x) }\n}\npub fn main() { wok(V{x:5} - V{x:2}) }"),
    ("operator llvm: -a",      "package main\nstruct V { pub x: int }\nimpl V {\n  fn add(self, o) -> V { return V{x: self.x + o.x} }\n  fn sub(self, o) -> V { return V{x: self.x - o.x} }\n  fn mul(self, o) -> V { return V{x: self.x * o.x} }\n  fn neg(self) -> V { return V{x: 0 - self.x} }\n  fn eq(self, o) -> bool { return self.x == o.x }\n  fn cmp(self, o) -> int { return self.x - o.x }\n  fn to_string(self) -> string { return \"V\" + fmt::sprint(self.x) }\n}\npub fn main() { wok(-V{x:7}) }"),
    ("operator llvm: a == b",  "package main\nstruct V { pub x: int }\nimpl V {\n  fn add(self, o) -> V { return V{x: self.x + o.x} }\n  fn sub(self, o) -> V { return V{x: self.x - o.x} }\n  fn mul(self, o) -> V { return V{x: self.x * o.x} }\n  fn neg(self) -> V { return V{x: 0 - self.x} }\n  fn eq(self, o) -> bool { return self.x == o.x }\n  fn cmp(self, o) -> int { return self.x - o.x }\n  fn to_string(self) -> string { return \"V\" + fmt::sprint(self.x) }\n}\npub fn main() { wok(V{x:1} == V{x:1}); wok(V{x:1} == V{x:2}) }"),
    ("operator llvm: a != b",  "package main\nstruct V { pub x: int }\nimpl V {\n  fn add(self, o) -> V { return V{x: self.x + o.x} }\n  fn sub(self, o) -> V { return V{x: self.x - o.x} }\n  fn mul(self, o) -> V { return V{x: self.x * o.x} }\n  fn neg(self) -> V { return V{x: 0 - self.x} }\n  fn eq(self, o) -> bool { return self.x == o.x }\n  fn cmp(self, o) -> int { return self.x - o.x }\n  fn to_string(self) -> string { return \"V\" + fmt::sprint(self.x) }\n}\npub fn main() { wok(V{x:1} != V{x:2}) }"),
    ("operator llvm: a < b",   "package main\nstruct V { pub x: int }\nimpl V {\n  fn add(self, o) -> V { return V{x: self.x + o.x} }\n  fn sub(self, o) -> V { return V{x: self.x - o.x} }\n  fn mul(self, o) -> V { return V{x: self.x * o.x} }\n  fn neg(self) -> V { return V{x: 0 - self.x} }\n  fn eq(self, o) -> bool { return self.x == o.x }\n  fn cmp(self, o) -> int { return self.x - o.x }\n  fn to_string(self) -> string { return \"V\" + fmt::sprint(self.x) }\n}\npub fn main() { wok(V{x:1} < V{x:2}); wok(V{x:3} < V{x:2}) }"),
    ("operator llvm: a >= b",  "package main\nstruct V { pub x: int }\nimpl V {\n  fn add(self, o) -> V { return V{x: self.x + o.x} }\n  fn sub(self, o) -> V { return V{x: self.x - o.x} }\n  fn mul(self, o) -> V { return V{x: self.x * o.x} }\n  fn neg(self) -> V { return V{x: 0 - self.x} }\n  fn eq(self, o) -> bool { return self.x == o.x }\n  fn cmp(self, o) -> int { return self.x - o.x }\n  fn to_string(self) -> string { return \"V\" + fmt::sprint(self.x) }\n}\npub fn main() { wok(V{x:3} >= V{x:3}) }"),
    ("operator llvm: rantai",  "package main\nstruct V { pub x: int }\nimpl V {\n  fn add(self, o) -> V { return V{x: self.x + o.x} }\n  fn sub(self, o) -> V { return V{x: self.x - o.x} }\n  fn mul(self, o) -> V { return V{x: self.x * o.x} }\n  fn neg(self) -> V { return V{x: 0 - self.x} }\n  fn eq(self, o) -> bool { return self.x == o.x }\n  fn cmp(self, o) -> int { return self.x - o.x }\n  fn to_string(self) -> string { return \"V\" + fmt::sprint(self.x) }\n}\npub fn main() { wok(V{x:1} + V{x:2} + V{x:3}) }"),
    ("operator llvm: bawaan tak tersentuh", "package main\nstruct V { pub x: int }\nimpl V {\n  fn add(self, o) -> V { return V{x: self.x + o.x} }\n  fn sub(self, o) -> V { return V{x: self.x - o.x} }\n  fn mul(self, o) -> V { return V{x: self.x * o.x} }\n  fn neg(self) -> V { return V{x: 0 - self.x} }\n  fn eq(self, o) -> bool { return self.x == o.x }\n  fn cmp(self, o) -> int { return self.x - o.x }\n  fn to_string(self) -> string { return \"V\" + fmt::sprint(self.x) }\n}\npub fn main() { wok(1 + 2); wok(-5); wok(1 < 2) }"),
    ("mut llvm: var",          "package main\npub fn main() { var x = 1\n x = 2\n wok(x) }"),
    ("mut llvm: let mut",      "package main\npub fn main() { let mut x = 1\n x = 2\n wok(x) }"),

    // Hook tampilan `to_string`.
    ("hook llvm: wok",            "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\npub fn main() { wok(P{n:1}) }"),
    ("hook llvm: wok_",           "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\npub fn main() { wok_(P{n:1}); wok(\"\") }"),
    ("hook llvm: fmt::sprint",    "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\npub fn main() { wok(fmt::sprint(P{n:1})) }"),
    ("hook llvm: dalam array",    "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\npub fn main() { wok([P{n:1}, P{n:2}]) }"),
    ("hook llvm: dalam tuple",    "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\npub fn main() { wok((P{n:1}, 7)) }"),
    ("hook llvm: di field",       "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\nstruct Q { pub p: P }\npub fn main() { wok(Q{p: P{n:1}}) }"),
    ("hook llvm: eksplisit",      "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\npub fn main() { wok(P{n:1}.to_string()) }"),
    ("hook llvm: tanpa hook",     "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\nstruct R { pub m: int }\npub fn main() { wok(R{m:2}) }"),
    ("hook llvm: typeof tetap",   "package main\nstruct P { pub n: int }\nimpl P { fn to_string(self) -> string { return \"P#\" + fmt::sprint(self.n) } }\npub fn main() { wok(typeof(P{n:1})) }"),

    // `let … else` dan parameter pengumpul.
    ("let else dan parameter pengumpul", r#"package main
fn satu(o: Option<int>) -> int {
    let Some(x) = o else { return -1 }
    return x * 10
}
fn banyak(o: Option<(int, int)>) -> int {
    let Some((a, b)) = o else { return -1 }
    return a + b
}
fn jumlah(xs...) -> int {
    var t = 0
    for i in xs { t = t + xs[i] }
    return t
}
pub fn main() {
    wok(satu(Some(3)), satu(None))
    wok(banyak(Some((3, 4))), banyak(None))
    wok(jumlah(1, 2, 3), jumlah())
    wok(match 5 { x => x }, match 9 { n @ _ => n })
}"#),

    // ── pola pengikat, koalesensi, dan varian unit telanjang ────────────
    ("pola pengikat dan koalesensi", r#"package main
enum E { A(int), B }
var n = 0
fn mahal() -> int { n = n + 1; return 9 }
pub fn main() {
    wok(match 5 { m @ 1..=9 => m * 10, _ => 0 })
    wok(match 50 { m @ 1..=9 => m * 10, _ => 0 })
    let o: Option<int> = Some(3)
    wok(match o { None => 0, Some(v) => v })
    let e = E::A(3)
    wok(match e { B => 0, E::A(v) => v })

    let k: Option<int> = None
    let b: Option<int> = None
    let c: Option<int> = Some(7)
    wok(o ?? 9, k ?? 9, k ?? b ?? c ?? 0)

    wok(o ?? mahal(), n)
    wok(o.unwrap_or(mahal()), n)
}"#),

    // ── sintaks yang diturunkan di parser ───────────────────────────────
    ("if let dan while let", r#"package main
pub fn main() {
    let o = Some(3)
    if let Some(x) = o { wok("ada", x) }
    let k: Option<int> = None
    if let Some(x) = k { wok(x) } else { wok("kosong") }
    wok(if let Some(v) = o { v } else { 0 })
    if let [a, b] = [1, 2] { wok(a, b) }

    var n = 0
    while let Some(x) = Some(n) {
        n = n + 1
        if x > 2 { break }
        wok("n", x)
    }
}"#),
    ("penugasan jamak dan for klasik `:=`", r#"package main
pub fn main() {
    var a = 1
    var b = 2
    a, b = b, a
    wok(a, b)
    c, d := 5, 6
    wok(c, d)
    for i := 0; i < 3; i = i + 1 { wok(i) }
}"#),
    ("else boleh memimpin barisnya sendiri", r#"package main
pub fn main() {
    if 1 > 2 { wok("a") }
    else if 1 > 0 { wok("b") }
    else { wok("c") }
}"#),

    // ── closure ─────────────────────────────────────────────────────────
    ("closure: tangkapan bermutasi terlihat dua arah", r#"package main
pub fn main() {
    var x = 1
    let ubah = || { x = 2 }
    wok(x)
    ubah()
    wok(x)
}"#),
    ("closure: dua closure berbagi satu pengikatan", r#"package main
pub fn main() {
    var n = 0
    let naik = || { n = n + 1 }
    let lihat = || n
    naik(); naik(); naik()
    wok(n, lihat())
}"#),
    ("closure: lolos keluar dari bingkai asalnya", r#"package main
fn bikin() -> fn() -> int {
    var n = 0
    return || { n = n + 1; return n }
}
pub fn main() {
    let c = bikin()
    wok(c(), c(), c())
    let d = bikin()
    wok(d())
}"#),
    ("closure: tiap putaran loop mengikat ulang", r#"package main
pub fn main() {
    var fs = []
    for i in 0..3 { fs = fs + [|| i] }
    wok(fs[0](), fs[1](), fs[2]())
}"#),
    ("closure: tipe parameter dibaca dari situs pemanggilan", r#"package main
pub fn main() {
    var p = 1
    let byparam = |p| p
    wok(byparam(5), p)
    let dua = |a, b| a + b
    wok(dua(3, 4))
}"#),
    ("closure: menangkap var tingkat modul", r#"package main
var g = 0
pub fn main() {
    let gn = || { g = g + 1; return g }
    wok(gn(), gn(), g)
}"#),
    // Fungsi BERSARANG bukan closure: ia tidak melihat lokal fungsi luarnya
    // (diukur — acuannya menolak dengan "variabel belum dikenal") dan di-hoist …
    ("fungsi bersarang: hoist per blok dan saling panggil", r#"package main
fn luar() -> int {
    wok(a(2))
    fn a(x: int) -> int { return b(x) + 1 }
    fn b(x: int) -> int { return x * 10 }
    return a(3)
}
pub fn main() {
    wok(luar())
    fn dalam(x: int) -> int { return x * 3 }
    wok(dalam(2))
    if true {
        fn blok(x: int) -> int { return x + 100 }
        wok(blok(1))
    }
}"#),
    ("fungsi bersarang: dimonomorfisasi per tipe argumen", r#"package main
pub fn main() {
    fn ganda(x) { return x + x }
    wok(ganda(3), ganda("ab"))
}"#),

    // ── jawa:: / jawir:: ────────────────────────────────────────────────
    ("jawa: sel tunggal, array, buffer, dan handle salinan", r#"package main
pub fn main() {
    let p = jawa::alloc(42)
    wok(jawa::get(p), jawa::is_valid(p), typeof(p))
    jawa::set(p, 99)
    wok(jawa::get(p))
    jawir::free(p)
    wok(jawa::is_valid(p))

    let a = jawa::array(3)
    jawa::array_set(a, 0, 10)
    let a2 = jawa::array_push(a, 30)
    wok(jawa::array_len(a), jawa::array_get(a, 0), jawa::array_get(a, 3), a2)

    let b = jawa::buffer(4)
    jawa::buffer_set(b, 0, 255)
    wok(jawa::buffer_len(b), jawa::buffer_get(b, 0))

    let asli = jawa::alloc(1)
    let salinan = asli
    jawa::set(salinan, 123)
    wok(jawa::get(asli))
    jawir::free(salinan)
    wok(jawa::is_valid(asli), jawa::is_valid(salinan))
}"#),

    ("fungsi bernama sebagai nilai", r#"package main
fn tambah(a: int, b: int) -> int { return a + b }
fn kali(a: int, b: int) -> int { return a * b }
fn pakai(f: fn(int, int) -> int, x: int, y: int) -> int { return f(x, y) }
pub fn main() {
    let f = tambah
    var g = tambah
    g = kali
    wok(f(2, 3), g(2, 3))
    wok(pakai(tambah, 4, 5), pakai(kali, 4, 5))
}"#),

    // ── defer ───────────────────────────────────────────────────────────
    ("defer: urutan LIFO dan pembekuan argumen", r#"package main
fn urutan() {
    defer wok("A")
    defer wok("B")
    defer wok("C")
    wok("badan")
}
fn beku() {
    var x = 1
    defer wok("beku:", x)
    x = 99
    wok("akhir:", x)
}
pub fn main() { urutan(); beku() }"#),
    ("defer: lingkup fungsi, bukan blok", r#"package main
fn dalam_blok() {
    if true {
        defer wok("dalam if")
        wok("di if")
    }
    wok("sesudah if")
}
fn dalam_loop() {
    for i in 0..3 { defer wok("loop", i) }
    wok("sesudah loop")
}
pub fn main() { dalam_blok(); dalam_loop() }"#),
    ("defer: fungsi yang dipanggil dibekukan saat didaftarkan",
     "package main\nfn a() { wok(\"a\") }\nfn b() { wok(\"b\") }\npub fn main() { var f = a\n defer f()\n f = b\n defer f()\n wok(\"badan\") }"),
    ("defer: tetap jalan lewat return lebih awal", r#"package main
fn dg_return() -> int {
    defer wok("defer jalan")
    return 7
}
fn kondisional(c: bool) {
    if c { defer wok("hanya kalau true") }
    wok("selesai", c)
}
pub fn main() {
    wok(dg_return())
    kondisional(true)
    kondisional(false)
}"#),

    // ── method tingkat-tinggi ───────────────────────────────────────────
    ("hof: map filter reduce find any all", r#"package main
pub fn main() {
    let a = [1, 2, 3]
    wok(a.map(|x| x * 2))
    wok(a.filter(|x| x > 1))
    wok(a.reduce(|acc, x| acc + x, 0))
    wok(a.any(|x| x > 2), a.all(|x| x > 0))
    wok(a.find(|x| x > 1))
    wok(a.find(|x| x > 9))
    wok(a.map(|x| x * 2).filter(|x| x > 2))
    let s = ["a", "bb"]
    wok(s.map(|x| x.len()))
}"#),

    // ── parameter default ───────────────────────────────────────────────
    ("parameter default dievaluasi di bingkai callee", r#"package main
fn a(x: int, y: int = 10) -> int { return x + y }
fn b(x: int, y: int = x * 2) -> int { return x + y }
var hit = 0
fn efek() -> int { hit = hit + 1; return 100 }
fn c(x: int, y: int = efek()) -> int { return x + y }
pub fn main() {
    wok(a(5), a(5, 1))
    wok(b(3), b(3, 1))
    wok(c(1), c(1, 2), c(1))
    wok(hit)
}"#),

    // ── var tingkat modul ───────────────────────────────────────────────
    ("var tingkat modul: urutan inisialisasi dan mutasi", r#"package main
var n = 0
var pesan = "halo"
var xs = [1, 2, 3]
var turunan = n + 5
fn naik() { n = n + 1 }
pub fn main() {
    wok(n, pesan, xs, turunan)
    naik(); naik()
    wok(n)
    pesan = pesan + " dunia"
    xs = xs + [4]
    wok(pesan, xs)
}"#),

    // ── range ───────────────────────────────────────────────────────────
    ("range: satu, dua, dan tiga argumen", r#"package main
pub fn main() {
    wok(range(3))
    wok(range(1, 4))
    wok(range(0, 10, 3))
    wok(range(0))
    wok(typeof(range(3)))
}"#),

    // ── aliasing: penunjuk DI DALAM agregat ─────────────────────────────
    ("aliasing: slice di dalam struct ikut disalin", r#"package main
struct Kotak { pub isi: []int }
pub fn main() {
    var k1 = Kotak { isi: [9, 9] }
    var k2 = k1
    k2.isi[0] = 88
    wok(k1.isi[0], k2.isi[0])
}"#),
    ("aliasing: array di dalam array ikut disalin", r#"package main
pub fn main() {
    var a1 = [[1], [2]]
    var a2 = a1
    a2[0] = a2[0] + [3]
    wok(a1[0], a2[0])
}"#),

    // ── method string ───────────────────────────────────────────────────
    ("method string: split, contains, ubah huruf", r#"package main
pub fn main() {
    wok("a,b,c".split(","))
    wok("abc".split(""))
    wok("a,,b".split(","))
    wok("a,b,c".split(",").len())
    wok("halo".to_uppercase(), "HALO".to_lowercase())
    wok("halo".contains("al"), "halo".contains("z"))
    wok("halo".starts_with("ha"), "halo".ends_with("lo"))
    wok("a-b".replace("-", "+"))
    wok("  x  ".trim())
}"#),

    // ── nama internal tidak boleh bocor ─────────────────────────────────
    ("nama enum termangel tidak bocor ke keluaran", r#"package main
enum Warna { Merah, Biru }
pub fn main() {
    let o: Option<int> = Some(3)
    wok(o, typeof(o))
    let w = Warna::Merah
    wok(w, typeof(w))
    let r: Result<int, string> = Ok(1)
    wok(r, typeof(r))
}"#),

    // ── dict ────────────────────────────────────────────────────────────
    ("dict: literal, baca, dan cetak", r#"package main
pub fn main() {
    let d = {"b": 2, "a": 1, "c": 3}
    wok(d)
    wok(d["a"], d["b"], d["c"])
    wok(typeof(d), len(d))
}"#),
    ("dict: kunci kembar, yang terakhir menang", r#"package main
pub fn main() {
    wok({"a": 1, "b": 2, "a": 9})
}"#),
    ("dict: namespace dict::", r#"package main
pub fn main() {
    let d = {"a": 1, "b": 2}
    wok(dict::len(d), dict::is_empty(d))
    wok(dict::has(d, "a"), dict::has(d, "z"))
    wok(dict::keys(d), dict::values(d))
    wok(dict::get(d, "a").unwrap())
    wok(dict::remove(d, "a"))
    wok(dict::merge(d, {"z": 9}))
}"#),
    ("dict: tulis lewat indeks, tumbuh dan menimpa", r#"package main
pub fn main() {
    var d = {"a": 1}
    d["b"] = 2
    d["a"] = 9
    wok(d, len(d))
}"#),
    ("dict: iterasi menyebut KUNCI, bukan indeks", r#"package main
pub fn main() {
    let d = {"x": 10, "y": 20}
    for k in d { wok(k, d[k]) }
    for k, v in d { wok(k, v) }
}"#),
    ("dict: kesamaan tidak bergantung urutan penulisan", r#"package main
pub fn main() {
    wok({"a": 1, "b": 2} == {"b": 2, "a": 1})
    wok({"a": 1} == {"a": 2}, {"a": 1} == {"a": 1, "b": 2})
    wok({"a": 1} != {"a": 2})
}"#),
    ("dict: nilai array, panjang boleh beda", r#"package main
pub fn main() {
    let d = {"a": [1, 2], "b": [3]}
    wok(d)
    wok(d["a"], d["b"])
}"#),
    ("dict: penyerahan menyalin, bukan berbagi", r#"package main
pub fn main() {
    var a = {"k": 1}
    var b = a
    b["k"] = 99
    b["baru"] = 5
    wok(a, b)
}"#),
    ("aritmatika int", r#"package main
pub fn main() {
    var a: int = 17
    var b: int = 5
    wok(a + b, a - b, a * b, a / b, a % b)
}"#),

    ("presedensi dan tanda", r#"package main
pub fn main() {
    wok(2 + 3 * 4, (2 + 3) * 4, -7 / 2, -7 % 2)
}"#),

    ("float dibagi dan dicetak", r#"package main
pub fn main() {
    var x: f64 = 7.0
    var y: f64 = 2.0
    wok(x / y, x * y, x - y)
}"#),

    ("bool dan operator logika", r#"package main
pub fn main() {
    var t: bool = true
    var f: bool = false
    wok(t && f, t || f, !t)
}"#),

    ("perbandingan", r#"package main
pub fn main() {
    var a: int = 3
    var b: int = 9
    wok(a < b, a > b, a <= b, a >= b, a == b, a != b)
}"#),

    ("if else berantai", r#"package main
fn kelas(n: int) -> int {
    if n < 10 { return 1 }
    if n < 100 { return 2 }
    return 3
}
pub fn main() {
    wok(kelas(5), kelas(50), kelas(500))
}"#),

    ("while dan akumulator", r#"package main
pub fn main() {
    var i: int = 0
    var s: int = 0
    while i < 10 { s = s + i; i = i + 1 }
    wok(s)
}"#),

    ("for range", r#"package main
pub fn main() {
    var s: int = 0
    for i in 0..5 { s = s + i }
    wok(s)
}"#),

    ("rekursi fib", r#"package main
fn fib(n: int) -> int {
    if n < 2 { return n }
    return fib(n - 1) + fib(n - 2)
}
pub fn main() { wok(fib(15)) }"#),

    ("break dan continue", r#"package main
pub fn main() {
    var s: int = 0
    var i: int = 0
    while i < 20 {
        i = i + 1
        if i % 2 == 0 { continue }
        if i > 11 { break }
        s = s + i
    }
    wok(s, i)
}"#),

    ("array indeks dan len", r#"package main
pub fn main() {
    var a: [4]int = [10, 20, 30, 40]
    wok(a[0], a[3], len(a))
}"#),

    ("array ditulis di tempat", r#"package main
pub fn main() {
    var a: [3]int = [1, 2, 3]
    a[1] = 99
    wok(a[0], a[1], a[2])
}"#),

    ("string dan cetak", r#"package main
pub fn main() {
    var s: string = "halo"
    wok(s, len(s))
}"#),

    ("struct dan field", r#"package main
struct Titik { pub x: int, pub y: int }
pub fn main() {
    var p: Titik = Titik { x: 3, y: 4 }
    wok(p.x, p.y)
}"#),

    ("method dengan self", r#"package main
struct Kotak { pub w: int, pub h: int }
impl Kotak {
    fn luas(self) -> int { return self.w * self.h }
}
pub fn main() {
    var k: Kotak = Kotak { w: 3, h: 5 }
    wok(k.luas())
}"#),

    ("enum dan match", r#"package main
enum Warna { Merah, Hijau, Biru }
fn kode(w: Warna) -> int {
    match w {
        Warna::Merah => { return 1 }
        Warna::Hijau => { return 2 }
        Warna::Biru  => { return 3 }
    }
}
pub fn main() {
    wok(kode(Warna::Merah), kode(Warna::Hijau), kode(Warna::Biru))
}"#),

    ("match pada int dengan default", r#"package main
fn nama(n: int) -> int {
    match n {
        0 => { return 100 }
        1 => { return 200 }
        _ => { return 900 }
    }
}
pub fn main() { wok(nama(0), nama(1), nama(7)) }"#),

    ("fungsi banyak argumen", r#"package main
fn campur(a: int, b: int, c: int) -> int { return a * 100 + b * 10 + c }
pub fn main() { wok(campur(1, 2, 3)) }"#),

    ("cast int ke float dan balik", r#"package main
pub fn main() {
    var i: int = 7
    var f: f64 = i as f64 / 2.0
    wok(f, f as int)
}"#),

    ("operator bit", r#"package main
pub fn main() {
    var a: int = 12
    var b: int = 10
    wok(a & b, a | b, a ^ b, a << 2, a >> 2)
}"#),

    ("ternary dolar", r#"package main
pub fn main() {
    var n: int = 7
    wok(n > 5 $ 111 : 222)
}"#),

    ("loop bersarang", r#"package main
pub fn main() {
    var s: int = 0
    var i: int = 0
    while i < 4 {
        var j: int = 0
        while j < 4 { s = s + i * j; j = j + 1 }
        i = i + 1
    }
    wok(s)
}"#),

    // ── truthiness ─────────────────────────────────────────────────────
    ("truthiness sebagai kondisi", r#"package main
pub fn main() {
    if 2 { wok("dua") } else { wok("SALAH") }
    var n: int = 5
    if n { wok("n") } else { wok("SALAH") }
    var z: int = 0
    if z { wok("SALAH") } else { wok("nol") }
    if "x" { wok("isi") } else { wok("SALAH") }
    if "" { wok("SALAH") } else { wok("kosong") }
}"#),

    ("konversi bool eksplisit", r#"package main
pub fn main() {
    wok(bool(0), bool(1), bool(-5), bool(0.0), bool(1.5))
    wok(bool(""), bool("x"), bool("0"), bool(true), bool(false))
}"#),

    // NaN falsy — `fcmp one`, bukan `une`. Perbedaan satu huruf yang cuma
    // kelihatan kalau NaN benar-benar diuji, dan sudah pernah menyimpang
    // antara interpreter dan VM.
    ("NaN falsy, inf truthy", r#"package main
pub fn main() {
    var n: f64 = math::NAN
    var i: f64 = math::INF
    wok(bool(n), bool(i))
    if n { wok("SALAH") } else { wok("NaN falsy") }
}"#),

    ("konstanta math lengkap", r#"package main
pub fn main() {
    wok(math::PI, math::E, math::TAU, math::INF, math::NAN)
}"#),

    // ── aturan indeks ──────────────────────────────────────────────────
    ("indeks negatif pada array, baca dan tulis", r#"package main
pub fn main() {
    var a: [4]int = [10, 20, 30, 40]
    wok(a[-1], a[-4], a[0], a[3])
    a[-1] = 99
    a[-4] = 11
    wok(a[3], a[0])
}"#),

    ("indeks negatif pada slice", r#"package main
fn ambil(a: array, i: int) -> int { return a[i] }
pub fn main() {
    var a: [5]int = [1, 2, 3, 4, 5]
    wok(ambil(a[0:4], -1), ambil(a[1:4], -2))
}"#),

    // Elemen tuple bertipe beda-beda, jadi indeksnya wajib konstan di
    // backend statis. Yang diuji di sini bahwa yang konstan BEKERJA dan
    // jawabannya sama.
    ("indeks tuple termasuk negatif", r#"package main
pub fn main() {
    var t: (int, string, bool) = (1, "dua", true)
    wok(t[0], t[1], t[2], t[-1], t[-3])
}"#),

    // Indeks string menghitung KARAKTER, bukan byte. Kalau per byte, `u[1]`
    // akan mengembalikan separuh karakter — sebuah rune yang bukan karakter
    // apa pun, tanpa error.
    ("indeks string per karakter, bukan byte", r#"package main
pub fn main() {
    var s: string = "halo"
    wok(s[0], s[3], s[-1])
    var u: string = "aé漢z"
    wok(len(u), u[0], u[1], u[2], u[3], u[-1])
}"#),

    // ── rune sebagai tipe tersendiri ───────────────────────────────────
    ("rune dicetak sebagai karakter", r#"package main
pub fn main() {
    var c: rune = 'h'
    wok(c, typeof(c), c as int)
    wok(65 as rune, typeof(65 as rune))
    wok('a' < 'b', 'a' == 'a', 'b' > 'a')
    var u: rune = '漢'
    wok(u, u as int)
}"#),

    // ── string: konkatenasi, pengulangan, slicing ──────────────────────
    ("konkatenasi string dua arah", r#"package main
pub fn main() {
    wok("n=" + 5, "f=" + 1.5, "b=" + true, "r=" + 'h')
    wok(5 + "=n", "a" + "b")
}"#),

    ("pengulangan string dua arah", r#"package main
pub fn main() {
    wok("ab" * 3, "ab" * 0, 3 * "ab")
}"#),

    // Slicing string menghitung KARAKTER. Kalau per byte, `u[1:3]` akan
    // memotong di tengah karakter dan menghasilkan byte yang bukan UTF-8
    // sah — string rusak, tanpa error.
    ("slicing string per karakter", r#"package main
pub fn main() {
    var s: string = "halo dunia"
    wok(s[0:4], s[5:], s[:4], s[-5:])
    var u: string = "aé漢z"
    wok(u[1:3], len(u[1:3]), u[:2], u[2:])
}"#),

    // Batas slice negatif — aturan yang sama dengan indeks, dan sebelumnya
    // dipanikkan di backend ini persis seperti indeks dulu.
    ("batas slice negatif pada array", r#"package main
fn cetak(a: array) { for i in 0..len(a) { wok_(a[i]) }; wok("") }
pub fn main() {
    var a: [5]int = [1, 2, 3, 4, 5]
    cetak(a[-3:])
    cetak(a[:-2])
    cetak(a[1:-1])
}"#),

    ("konkatenasi array", r#"package main
pub fn main() {
    var a: [2]int = [1, 2]
    var b: [2]int = [3, 4]
    var c = a + b
    wok(len(c), c[0], c[1], c[2], c[3])
    var s1: [2]string = ["a", "b"]
    var s2: [1]string = ["c"]
    var s3 = s1 + s2
    wok(len(s3), s3[0], s3[2])
}"#),

    // ── inferensi tipe ─────────────────────────────────────────────────
    ("parameter tanpa anotasi, banyak tipe", r#"package main
fn cetak(v) { wok(v) }
fn gandakan(x) -> int { return x * 2 }
pub fn main() {
    cetak(7)
    cetak("teks")
    cetak(1.5)
    cetak(true)
    wok(gandakan(21))
}"#),

    ("tipe return disimpulkan dari badan", r#"package main
fn bikin_array() {
    var lokal = [1, 2, 3]
    return lokal
}
fn jumlah(a: int, b: int) { return a + b }
fn nama() { return "jrg" }
fn ubah_dalam(a) { a[0][0] = 777; return a }
pub fn main() {
    var u = bikin_array()
    u[0] = 999
    wok(u[0], u[1], jumlah(2, 3), nama())
    var c: [2][2]int = [[1, 2], [3, 4]]
    let hasil = ubah_dalam(c)
    wok(hasil[0][0], c[0][0])
}"#),

    ("parameter method tanpa anotasi", r#"package main
struct K { pub n: int }
impl K {
    fn tambah(self, x) -> int { return self.n + x }
    fn gabung(self, s) -> string { return s + "!" }
}
pub fn main() {
    var k: K = K { n: 1 }
    wok(k.tambah(2), k.gabung("hai"))
}"#),

    // `match` tanpa konteks tipe: sebelumnya dianggap tak bernilai, jadi
    // `let z = if c { match .. } else { 5 }` ditolak dengan menuduh `if`-nya.
    ("match menyimpulkan tipe dari arm-nya", r#"package main
pub fn main() {
    let z = if true { match 1 { 1 => 111, _ => 0 } } else { 5 }
    wok(z)
    let w = match 2 { 1 => "satu", _ => "lain" }
    wok(w)
}"#),

    // ── pola array ─────────────────────────────────────────────────────
    ("pola array di match", r#"package main
fn klas(a: array) -> string {
    return match a {
        []           => "kosong",
        [x]          => "satu:" + x,
        [x, y]       => "dua:" + x + "," + y,
        [k, ...sisa] => "kepala:" + k + " sisa:" + len(sisa),
    }
}
pub fn main() {
    var e: [0]int = []
    var s: [1]int = [7]
    var d: [2]int = [1, 2]
    var b: [4]int = [1, 2, 3, 4]
    wok(klas(e), klas(s), klas(d), klas(b))
    match b { [p, ..., z] => wok("ujung:", p, z), _ => wok("?") }
    wok(match [1, 2, 3] { [k, ...] => k, _ => -1 })
    wok(match [[1, 2], [3, 4]] { [[a, b], [c, d]] => a + b + c + d, _ => -1 })
    wok(match [1, 99, 3] { [1, _, 3] => "cocok", _ => "tidak" })
    wok(match [2, 99, 3] { [1, _, 3] => "cocok", _ => "tidak" })
}"#),

    ("pola array di let", r#"package main
pub fn main() {
    let [m, n] = [10, 20]
    wok(m, n)
    let [h, ...t] = [1, 2, 3]
    wok(h, len(t), t)
}"#),

    // ── `nil` ──────────────────────────────────────────────────────────
    ("nil: cetak, banding, truthiness", r#"package main
pub fn main() {
    wok(typeof(nil), «${nil}», sprint(nil), nil)
    wok(nil == nil, nil != nil, nil == 1, 1 == nil)
    wok(bool(nil))
}"#),

    // ── template literal ───────────────────────────────────────────────
    ("template literal untuk semua tipe", r#"package main
struct P { pub x: int, pub y: string }
enum W { A, B }
pub fn main() {
    var n: int = 42
    var f: f64 = 1.5
    var b: bool = true
    var s: string = "dunia"
    var r: rune = 'z'
    var a: [3]int = [1, 2, 3]
    var t: (int, string) = (7, "x")
    var p: P = P { x: 1, y: "q" }
    wok(«halo ${s}, n=${n}»)
    wok(«float ${f} bool ${b} rune ${r}»)
    wok(«array ${a} slice ${a[0:2]} tuple ${t}»)
    wok(«struct ${p} enum ${W::A}»)
    wok(«hitung ${n * 2 + 1} dan ${n > 10}»)
    wok(«bersarang ${«dalam ${n}»}»)
    wok(«»)
}"#),

    // ── namespace `arr::` ──────────────────────────────────────────────
    ("arr:: mengembalikan nilai baru", r#"package main
pub fn main() {
    var a: [5]int = [3, 1, 4, 1, 5]
    wok(arr::push(a, 9))
    wok(arr::sum(a), arr::min(a), arr::max(a))
    wok(arr::reverse(a), arr::sort(a))
    wok(arr::contains(a, 4), arr::contains(a, 7))
    wok("asli:", a)
    var k: [0]int = []
    wok(arr::sum(k), arr::reverse(k), arr::contains(k, 1))
}"#),

    ("arr:: pada float dan string", r#"package main
pub fn main() {
    var f: [3]f64 = [2.5, 1.5, 3.0]
    wok(arr::sum(f), arr::min(f), arr::max(f), arr::sort(f))
    var s: [3]string = ["c", "a", "b"]
    wok(arr::sort(s), arr::contains(s, "a"), arr::reverse(s))
}"#),

    ("arr::push menumbuhkan di dalam loop", r#"package main
pub fn main() {
    var t = []
    for i in 0..5 { t = arr::push(t, i * i) }
    wok(len(t), t, arr::sum(t))
}"#),

    // ── array bertumbuh ────────────────────────────────────────────────
    ("kumpulkan hasil di dalam loop", r#"package main
pub fn main() {
    var t = []
    for i in 0..5 { t = t + [i] }
    wok(len(t), t.len(), t[0], t[4], t == [0, 1, 2, 3, 4])
}"#),

    ("kumpulkan tuple, dan di dalam if/match", r#"package main
pub fn main() {
    var a = []
    for i in 0..3 { a = a + [(i, i * 2)] }
    var b = []
    for i in 0..5 { if i > 1 { b = b + [i] } }
    var c = []
    for i in 0..5 { match i { 3 => break, _ => { c = c + [i] } } }
    wok(len(a), len(b), len(c))
}"#),

    // Lokal BERANOTASI tidak ikut berubah — kalau seseorang menulis
    // `var a: [2000]int`, ia meminta array berukuran tetap, dan mengubahnya
    // diam-diam jadi heap akan memperlambat kode yang sudah benar.
    ("array beranotasi tetap berukuran tetap", r#"package main
pub fn main() {
    var a: [3]int = [1, 2, 3]
    wok(len(a), a.len(), a[0])
}"#),

    // ── break/continue berlabel ────────────────────────────────────────
    ("break dan continue berlabel", r#"package main
pub fn main() {
    var a = []
    'luar: for i in 0..3 {
        for j in 0..3 {
            if i == 1 && j == 1 { break 'luar }
            a = a + [(i, j)]
        }
    }
    var b = []
    'lain: for i in 0..3 {
        for j in 0..3 {
            if j == 1 { continue 'lain }
            b = b + [(i, j)]
        }
    }
    var n = 0
    'w: while true { n = n + 1; if n > 2 { break 'w } }
    var m = 0
    'l: loop { m = m + 1; if m > 4 { break 'l } }
    wok(len(a), len(b), n, m)
}"#),

    // ── `typeof` menjawab nama JRG, bukan nama internal ────────────────
    ("typeof memakai nama JRG", r#"package main
struct P { pub x: int }
enum W { A }
fn kosong() {}
pub fn main() {
    var i: int = 1
    var f: f64 = 1.5
    var r: rune = 'a'
    var a: [2]int = [1, 2]
    var t: (int, string) = (1, "a")
    var p: P = P { x: 1 }
    var u: u32 = 7
    wok(typeof(i), typeof(f), typeof(r), typeof(u))
    wok(typeof(a), typeof(a[0:1]), typeof(t), typeof(p))
    wok(typeof(W::A), typeof(kosong()), typeof("x"), typeof(true))
}"#),

    // ── memindahkan slice juga menyalin ────────────────────────────────
    ("memindahkan slice ke nama lain menyalin", r#"package main
fn ambil(a: array) -> array { return a }
pub fn main() {
    var a: [4]int = [1, 2, 3, 4]
    var s = a[0:3]
    var t = s
    t[0] = 99
    wok(s[0], t[0])
    var g = []
    for i in 0..3 { g = g + [i] }
    var h = g
    h[0] = 77
    wok(g[0], h[0])
    var u = ambil(s)
    u[1] = 55
    wok(s[1], u[1])
}"#),

    // ── slice adalah NILAI, bukan pandangan ────────────────────────────
    ("menulis lewat slice tidak menyentuh asalnya", r#"package main
pub fn main() {
    var a: [4]int = [1, 2, 3, 4]
    var s = a[0:2]
    s[0] = 99
    wok(a[0], a[1], s[0], s[1])
}"#),

    ("slice dari slice juga terpisah", r#"package main
pub fn main() {
    var a: [4]int = [1, 2, 3, 4]
    var s = a[0:3]
    var t = s[0:2]
    t[0] = 55
    wok(a[0], s[0], t[0])
}"#),

    ("fungsi yang menulis slice kiriman tidak menyentuh asalnya", r#"package main
fn ubah(s: array) { s[0] = 900 }
pub fn main() {
    var a: [4]int = [1, 2, 3, 4]
    ubah(a[0:2])
    ubah(a)
    wok(a[0], a[1])
}"#),

    // Sebuah slice bisa MELEWATI hidup frame yang membuatnya.
    ("slice dikembalikan dari fungsi tetap utuh", r#"package main
fn bikin() -> array {
    var lokal: [4]int = [11, 22, 33, 44]
    return lokal[0:3]
}
fn ganggu() -> int {
    var sampah: [8]int = [7, 7, 7, 7, 7, 7, 7, 7]
    return sampah[0]
}
pub fn main() {
    var s = bikin()
    var _ = ganggu()
    wok(len(s), s[0], s[1], s[2])
}"#),

    // ── `a += b` berarti `a = a + b` ───────────────────────────────────
    ("penugasan majemuk pada string", r#"package main
pub fn main() {
    var s: string = "a"
    s += "b"
    s += 5
    wok(s)
    var t: string = "ab"
    t *= 3
    wok(t)
}"#),

    // ── array kosong sebagai literal lentur ────────────────────────────
    ("array kosong di kedua sisi penyambungan", r#"package main
pub fn main() {
    wok(len([1] + []), len([] + [1]))
    var s: [2]string = ["a", "b"]
    wok(len(s + []), len([] + s))
}"#),

    ("array kosong sebagai argumen dan nilai", r#"package main
fn ambil(a: array) -> int { return len(a) }
pub fn main() {
    wok(ambil([]))
    var t = []
    wok(len(t))
}"#),

    // Array berukuran tetap dibandingkan dengan slice: yang dibandingkan ISINYA.
    ("array tetap dibandingkan dengan slice", r#"package main
pub fn main() {
    var xs: [4]int = [1, 2, 3, 4]
    wok(xs[2:2] == [], xs[0:2] == [])
    wok(xs == xs[0:4], xs[0:2] == xs[0:2])
    wok([] == [])
}"#),

    // ── operasi string di level byte ───────────────────────────────────
    ("operasi string dengan karakter multi-byte", r#"package main
pub fn main() {
    var s: string = "Halo Dunia aé漢z"
    wok(str::upper(s))
    wok(str::lower(s))
    wok(str::reverse(s))
    wok(str::replace(s, "a", "_"))
    wok(str::replace(s, "漢", "X"))
    wok(str::contains(s, "Dunia"), str::contains(s, "漢"), str::contains(s, "zz"))
    wok(str::starts_with(s, "Halo"), str::ends_with(s, "z"))
    wok(len(s), str::trim("  x  "))
}"#),

    // Pola kosong menyisipkan penggantinya di setiap BATAS KARAKTER,
    // termasuk kedua ujung. Runtime LLVM dulu mengembalikan stringnya apa
    // adanya — divergensi yang sudah ada sebelum pekerjaan level-byte.
    ("replace dengan pola kosong", r#"package main
pub fn main() {
    wok(str::replace("aé漢", "", "-"))
    wok(str::replace("", "", "-"))
    wok(str::replace("abc", "", "."))
}"#),

    // ── kesetaraan struktural agregat ──────────────────────────────────
    ("eq array tetap", r#"package main
pub fn main() {
    var a: [2]int = [1, 2]
    var b: [2]int = [1, 2]
    var c: [2]int = [1, 3]
    wok(a == b, a == c, a != c, a != b)
}"#),

    ("eq tuple campur tipe", r#"package main
pub fn main() {
    var a: (int, string) = (1, "a")
    var b: (int, string) = (1, "a")
    var c: (int, string) = (2, "a")
    wok(a == b, a == c)
}"#),

    ("eq unit", r#"package main
fn kosong() {}
pub fn main() {
    wok(kosong() == kosong())
}"#),

    ("eq struct field demi field", r#"package main
struct P { pub x: int, pub y: int }
pub fn main() {
    wok(P { x: 1, y: 2 } == P { x: 1, y: 2 }, P { x: 1, y: 2 } == P { x: 9, y: 2 })
}"#),

    ("eq array bersarang", r#"package main
pub fn main() {
    var a: [2][2]int = [[1, 2], [3, 4]]
    var b: [2][2]int = [[1, 2], [3, 4]]
    var c: [2][2]int = [[1, 2], [3, 9]]
    wok(a == b, a == c)
}"#),

    ("eq float dan string di dalam array", r#"package main
pub fn main() {
    var f1: [2]f64 = [1.5, 2.5]
    var f2: [2]f64 = [1.5, 2.5]
    var s1: [2]string = ["a", "b"]
    var s2: [2]string = ["a", "c"]
    wok(f1 == f2, s1 == s2)
}"#),

    // Slice: panjang harus dibandingkan LEBIH DULU. Tanpa itu loopnya
    // membaca melewati ujung yang lebih pendek.
    ("eq slice termasuk beda panjang", r#"package main
fn sama(a: array, b: array) -> bool { return a == b }
pub fn main() {
    var x: [5]int = [1, 2, 3, 4, 5]
    var y: [5]int = [1, 2, 9, 4, 5]
    wok(sama(x[0:3], y[0:2]), sama(x[0:3], y[0:3]), sama(x[0:2], y[0:2]))
}"#),

    // Jalur LOOP, bukan unroll: interpreter menerima array besar, jadi
    // meng-unroll perbandingannya akan meledakkan IR. Kasus "beda di elemen
    // 0" ikut menguji keluar-lebih-awal.
    ("eq array besar lewat loop", r#"package main
pub fn main() {
    var a: [2000]int = [7; 2000]
    var b: [2000]int = [7; 2000]
    wok(a == b)
    b[1999] = 8
    wok(a == b)
    b[1999] = 7
    b[0] = 8
    wok(a == b)
}"#),

    // Sisi POSITIF dari penegakan visibilitas: field privat harus tetap bisa
    // diakses dari dalam method tipenya sendiri, baca maupun tulis.
    ("field privat boleh diakses dari method sendiri", r#"package main
struct Akun { saldo: int = 100, pub nama: string = "a" }
impl Akun {
    fn lihat(self) -> int { return self.saldo }
    fn tambah(self) -> int {
        self.saldo = self.saldo + 5
        return self.saldo
    }
}
pub fn main() {
    var a: Akun = Akun {}
    wok(a.lihat(), a.tambah(), a.nama)
}"#),

    ("shadowing di blok", r#"package main
pub fn main() {
    var x: int = 1
    { var x: int = 2; wok(x) }
    wok(x)
}"#),

    // ── Closure yang dipanggil langsung, dan `move` di posisi HOF ────────
    ("closure langsung dipanggil",        "package main\npub fn main() { wok((|x| x * 2)(4)) }"),
    ("closure langsung, dua parameter",   "package main\npub fn main() { wok((|a, b| a + b)(3, 5)) }"),
    ("closure langsung, argumen string",  "package main\npub fn main() { wok((|s| s + \"!\")(\"halo\")) }"),
    ("closure langsung, tanpa parameter", "package main\npub fn main() { wok((|| 7)()) }"),
    ("closure langsung, anotasi menang",  "package main\npub fn main() { wok((|x: f64| x * 2.0)(1.5)) }"),
    ("closure langsung, move",            "package main\npub fn main() { var n = 1\n wok((move |x| x + n)(10)) }"),
    ("move di HOF memutus tautan",        "package main\npub fn main() { var n = 0\n let b = [1, 2, 3].map(move |x| { n = n + 1\n return x })\n wok(n, b) }"),

    // ── Tangkapan atas PARAMETER closure yang melingkupi ─────────────────
    ("tangkap: fn -> closure atas param fn",     "package main\nfn bikin(a: int) -> fn(int) -> int { return |b: int| { return a + b } }\npub fn main() { wok(bikin(3)(4)) }"),
    ("tangkap: closure atas lokal luar",         "package main\npub fn main() { let n = 3\n let c = |b: int| { return n + b }\n wok(c(4)) }"),
    ("tangkap: closure->closure atas lokal",     "package main\npub fn main() { let d = |a: int| { let m = a\n return |b: int| { return m + b } }\n wok(d(3)(4)) }"),
    ("tangkap: closure->closure atas PARAMETER", "package main\npub fn main() { let e = |a: int| { return |b: int| { return a + b } }\n wok(e(3)(4)) }"),

    // ── Closure berantai (currying) ──────────────────────────────────────
    ("currying: dua tingkat",  "package main\npub fn main() { let luar = |a| { return |b| { return a + b } }\n wok(luar(3)(4)) }"),
    ("currying: tiga tingkat", "package main\npub fn main() { let t = |a| { return |b| { return |c| { return a + b + c } } }\n wok(t(1)(2)(3)) }"),
    ("currying: tipe campur",  "package main\npub fn main() { let c = |s| { return |n| { return s + (n as string) } }\n wok(c(\"x\")(5)) }"),

    // ── Paruh `Result` dari situs panggilan LAIN ─────────────────────────
    ("result: paruh dari situs panggilan lain",
     "package main\nfn lewat(r) { let v = r?\n return Ok(v * 2) }\npub fn main() { wok(lewat(Ok(21)))\n wok(lewat(Err(\"gagal\"))) }"),

    // ── Kesetaraan enum ──────────────────────────────────────────────────
    ("enum ==: Result sama dan beda",
     "package main\npub fn main() { let a: Result<int, string> = Ok(1)\n let b: Result<int, string> = Ok(1)\n let c: Result<int, string> = Ok(2)\n wok(a == b, a == c, a != c) }"),
    ("enum ==: lintas variant",
     "package main\npub fn main() { let a: Result<int, string> = Ok(1)\n let d: Result<int, string> = Err(\"x\")\n wok(a == d, d == d) }"),
    ("enum ==: Option dengan variant unit",
     "package main\npub fn main() { let s: Option<int> = Some(3)\n let t: Option<int> = Some(4)\n let u: Option<int> = None\n wok(s == s, s == t, s == u, u == u) }"),
    ("enum ==: enum pengguna, payload jamak",
     "package main\nenum B { Lingkaran(float), Kotak(float, float), Titik }\npub fn main() { wok(B::Titik == B::Titik, B::Lingkaran(2.0) == B::Lingkaran(2.0), B::Lingkaran(2.0) == B::Lingkaran(3.0)) }"),
    ("enum ==: payload dua field",
     "package main\nenum B { Lingkaran(float), Kotak(float, float), Titik }\npub fn main() { wok(B::Kotak(1.0, 2.0) == B::Kotak(1.0, 2.0), B::Kotak(1.0, 2.0) == B::Kotak(1.0, 9.0), B::Lingkaran(2.0) == B::Titik) }"),

    // ── `d.kunci` pada sebuah dict ───────────────────────────────────────
    ("dict: baca lewat .kunci",  "package main\npub fn main() { let d = {\"a\": 1, \"b\": 2}\n wok(d[\"a\"], d.a, d.b) }"),
    ("dict: tulis lewat .kunci", "package main\npub fn main() { var d = {\"a\": 1}\n d.a = 9\n wok(d.a, d[\"a\"]) }"),
    ("dict: .kunci baru menumbuhkan", "package main\npub fn main() { var d = {\"a\": 1}\n d.c = 30\n wok(d.c, dict::len(d), d) }"),
    ("dict: .kunci dengan +=",   "package main\npub fn main() { var d = {\"a\": 1}\n d.a += 5\n wok(d.a) }"),
    // ── `dict::new()` dan method gaya `d.len()` ──────────────────────────
    ("dict::new lalu diisi",     "package main\npub fn main() { var b = dict::new()\n b[\"x\"] = \"halo\"\n wok(b, dict::len(b)) }"),
    ("dict::new tak pernah diisi","package main\npub fn main() { let k = dict::new()\n wok(dict::len(k), dict::is_empty(k), k) }"),
    ("dict method: len/is_empty/has", "package main\npub fn main() { let d = {\"a\": 1, \"b\": 2}\n wok(d.len(), d.is_empty(), d.has(\"a\"), d.has(\"z\")) }"),
    ("dict method: keys/values",  "package main\npub fn main() { let d = {\"a\": 1, \"b\": 2}\n wok(d.keys(), d.values()) }"),
    ("dict method: remove/merge", "package main\npub fn main() { let d = {\"a\": 1, \"b\": 2}\n wok(d.remove(\"a\"), d.merge({\"c\": 3})) }"),
    ("dict method: get",          "package main\npub fn main() { let d = {\"a\": 1}\n wok(d.get(\"a\"), d.get(\"z\")) }"),

    // ── Nilai bertag: dict bernilai CAMPUR TIPE ──────────────────────────
    ("any: dict campur, baca kunci tertulis",
     "package main\npub fn main() { let d = {\"nama\": \"budi\", \"umur\": 17}\n wok(d[\"nama\"], d[\"umur\"], dict::len(d)) }"),
    ("any: dict campur lewat .kunci",
     "package main\npub fn main() { let d = {nama: \"siti\", umur: 20}\n wok(d[\"nama\"], d.umur) }"),
    // AGI-20261118-02: kunci dict campur ditimpa nilai bertipe SAMA — dibaca lewat indeks, field, dan `dict::get`
    // tetap benar (jalur `buka_terperiksa`, tag cocok). Yang ditimpa tipe LAIN ada di `BELUM_DIDUKUNG_LLVM`.
    ("any: dict campur, kunci ditimpa tipe sama, baca tiga pintu",
     "package main\npub fn main() { var d = {\"a\": 1, \"b\": \"teks\"}\n d[\"a\"] = 99\n d[\"b\"] = \"ganti\"\n wok(d[\"a\"], d[\"b\"], d.a, dict::get(d, \"a\")) }"),
    ("any: dict campur bersarang",
     "package main\npub fn main() { let b = {\"angka\": [1, 2], \"dalam\": {\"k\": \"v\"}}\n wok(b[\"angka\"][1], b[\"dalam\"][\"k\"]) }"),
    ("any: dict campur dengan nil",
     "package main\npub fn main() { let g = {\"ada\": 1, \"kosong\": nil}\n wok(g.get(\"ada\"), g.get(\"kosong\"), g.get(\"tak_ada\")) }"),
    ("any: Option berpayload nol",
     "package main\npub fn main() { let g = {\"ada\": 1, \"kosong\": nil}\n wok(g.get(\"kosong\") == Some(nil), g.get(\"tak_ada\").is_none()) }"),

    // ── Nilai bertag: `var` yang BERGANTI tipe elemen ────────────────────
    ("any: var berganti tipe elemen",
     "package main\nvar jejak = []\nfn catat(s) { jejak = arr::push(jejak, s) }\npub fn main() { jejak = []\n catat(\"a\")\n wok(jejak)\n jejak = []\n catat(1)\n wok(jejak) }"),
    ("any: konflik lewat defer",
     "package main\nvar jejak = []\nfn catat(s) { jejak = arr::push(jejak, s) }\nfn pakai() { defer catat(7)\n catat(\"x\") }\npub fn main() { pakai()\n wok(jejak) }"),

    // Yang TIDAK boleh ikut berubah: koleksi bertipe seragam tetap telanjang.
    // Kalau kotak bocor ke sini, keluarannya masih benar tapi jalannya sudah
    // beda — jadi yang dijaga di sini bukan sekadar jawabannya.
    ("any: dict seragam tetap seragam",
     "package main\npub fn main() { let d = {\"a\": 1, \"b\": 2}\n wok(d[\"a\"] + d[\"b\"], dict::len(d)) }"),
    ("any: var tipe elemen konsisten",
     "package main\nvar t = []\nfn tambah(x) { t = arr::push(t, x) }\npub fn main() { tambah(1)\n tambah(2)\n wok(t) }"),

    // ── Method koleksi yang mengembalikan `Option` ───────────────────────
    ("koleksi: first/last/get",
     "package main\npub fn main() { let a = [10, 20, 30]\n wok(a.first(), a.last(), a.get(1), a.get(99)) }"),
    ("koleksi: first pada kosong",
     "package main\npub fn main() { let k = []\n wok(k.first(), k.last()) }"),
    ("koleksi: Some(nil) beda dari None",
     "package main\npub fn main() { let a = [nil]\n wok(a.first(), a.first().is_some()) }"),
    ("koleksi: get_or",
     "package main\npub fn main() { let a = [10, 20]\n wok(a.get_or(1, -1), a.get_or(9, -1)) }"),
    ("koleksi: pop",
     "package main\npub fn main() { let a = [10, 20, 30]\n let (s, d) = a.pop()\n wok(s, d, a) }"),
    ("koleksi: pop pada kosong",
     "package main\npub fn main() { let k = []\n let (s, d) = k.pop()\n wok(s, d) }"),
    ("koleksi: min/max sbg method",
     "package main\npub fn main() { wok([3, 1, 2].min(), [3, 1, 2].max(), [1, 2].sum()) }"),

    // ── Namespace `str::` ────────────────────────────────────────────────
    ("str:: bentuk namespace",
     "package main\npub fn main() { wok(str::contains(\"halo\", \"al\"), str::upper(\"ab\"), str::trim(\"  x  \")) }"),
    ("str:: is_empty/char_at/repeat",
     "package main\npub fn main() { wok(str::is_empty(\"\"), str::is_empty(\"a\"), str::char_at(\"halo\", 1), str::repeat(\"ab\", 3)) }"),

    // ── Iterasi dict memberi KUNCI ───────────────────────────────────────
    ("dict: iterasi memberi kunci",
     "package main\npub fn main() { let d = {\"b\": 2, \"a\": 1}\n var t = []\n for k in d { t = t + [k] }\n wok(t) }"),
    ("dict: iterasi dua variabel",
     "package main\npub fn main() { let d = {\"b\": 2, \"a\": 1}\n var t = []\n for k, v in d { t = t + [«${k}=${v}»] }\n wok(t) }"),

    // ── Lokal SKALAR yang berganti tipe ──────────────────────────────────
    ("dinamis: int lalu float",   "package main\npub fn main() { var x = 1\n x = 2.5\n wok(x, typeof(x)) }"),
    ("dinamis: int lalu bool",    "package main\npub fn main() { var y = 1\n y = true\n wok(y, typeof(y)) }"),
    ("dinamis: float lalu int",   "package main\npub fn main() { var z = 3.9\n z = 1\n wok(z, typeof(z)) }"),
    ("dinamis: berganti di dalam if", "package main\npub fn main() { var x = 1\n if true { x = \"teks\" }\n wok(x, typeof(x)) }"),
    ("dinamis: int lalu string",  "package main\npub fn main() { var x = 1\n x = \"teks\"\n wok(x, typeof(x)) }"),
    ("dinamis: dibaca sebelum berganti", "package main\npub fn main() { var x = 1\n wok(x, typeof(x))\n x = \"teks\"\n wok(x, typeof(x)) }"),
    ("dinamis: global skalar",    "package main\nvar g = 1\npub fn main() { g = \"teks\"\n wok(g, typeof(g)) }"),

    // Aritmetika dan perbandingan atas nilai yang golongannya baru diketahui
    // saat jalan.
    ("dinamis: aritmetika setelah berganti", "package main\npub fn main() { var x = 1\n x = \"a\"\n x = 2\n wok(x + 1) }"),
    ("dinamis: int + float bertag", "package main\npub fn main() { var y = 1\n y = 2.5\n wok(y + 1, y * 2) }"),
    ("dinamis: gabung string dua arah", "package main\npub fn main() { var s = 1\n s = \"n=\"\n var t = 1\n t = \"x\"\n wok(s + 5, 5 + t) }"),
    ("dinamis: kesetaraan",       "package main\npub fn main() { var x = 1\n x = 2\n var y = 1\n y = \"teks\"\n wok(x == 2, x != 2, y == \"teks\", y == \"lain\") }"),
    ("dinamis: urutan angka",     "package main\npub fn main() { var z = 1\n z = 2.5\n wok(z > 2.0, z < 2.0, z >= 2.5) }"),
    ("dinamis: typeof dari tag",  "package main\npub fn main() { let d = {\"a\": 1, \"b\": \"t\"}\n let k = \"a\"\n wok(typeof(d[k])) }"),

    // Yang TIDAK boleh ikut berubah: lokal yang tipenya konsisten tetap
    // telanjang. Kalau kotaknya bocor ke sini, jawabannya masih benar tapi
    // jalannya sudah beda — jadi yang dijaga bukan sekadar keluarannya.
    ("dinamis: lokal konsisten tetap telanjang", "package main\npub fn main() { var x = 1\n x = 2\n x = 3\n wok(x + 1, typeof(x)) }"),
    ("dinamis: float konsisten tetap telanjang", "package main\npub fn main() { var f = 1.5\n f = 2.5\n wok(f * 2.0, typeof(f)) }"),
    // Posisi per KARAKTER, sama seperti dua backend lain — dan `find`/
    // `index_of` sebelumnya tidak ada di sini sama sekali.
    ("posisi: find per karakter",    "package main\npub fn main() { wok(str::find(\"héllo\", \"l\"), \"héllo\".index_of(\"l\")) }"),
    // Bentuk pulang-perginya lewat `Option` sejak Fase MUDAH. Kasus lamanya
    // berbunyi `s[str::find(s, "k")]` — yang persis jebakan yang ditutup: `-1`
    // adalah indeks yang SAH, jadi pencarian gagal membaca karakter terakhir.
    ("posisi: pulang-pergi s[find]",
     "package main\npub fn main() { let s = \"日本語kode\"\n       match str::find(s, \"k\") { Some(i) => wok(s[i]), None => wok(\"tidak ada\") }\n       match str::find(s, \"z\") { Some(i) => wok(s[i]), None => wok(\"tidak ada\") } }"),
    ("posisi: find tidak ketemu",    "package main\npub fn main() { wok(str::find(\"halo\", \"z\")) }"),

    // `**=` dan struct tuple keduanya diturunkan di PARSER, jadi backend ini
    // mewarisinya tanpa disentuh — dan itu justru yang perlu dibuktikan.
    ("operator **=",
     "package main\npub fn main() { var a = 2\n a **= 10\n wok(a) }"),
    ("struct tuple: konstruksi dan field",
     "package main\nstruct Titik(int, int)\n\
      pub fn main() { let t = Titik(3, 4)\n wok(t._0 + t._1) }"),

    // Pola di posisi parameter, diturunkan di parser jadi parameter biasa plus
    // `let` — jadi backend ini mewarisinya tanpa disentuh.
    ("pola di parameter",
     "package main\nfn jumlah((a, b)) -> int { return a + b }\n\
      pub fn main() { wok(jumlah((3, 4))) }"),

    // Bentuk namespace HOF dialihkan ke bentuk method yang sudah ada di backend ini, dan `fold`
    // memakai mesin `reduce` dengan letak nilai awal yang bertukar.
    ("hof namespace dan fold",
     "package main\npub fn main() { wok(arr::map([1, 2, 3], |x| x * 2))\n\
      wok(arr::filter([1, 2, 3], |x| x > 1))\n wok(arr::reduce([1, 2, 3], |a, b| a + b, 0))\n\
      wok(arr::any([1, 2], |x| x > 1))\n wok(arr::find([1, 2], |x| x > 1))\n\
      wok([1, 2, 3].fold(10, |a, b| a + b))\n wok(arr::fold([1, 2, 3], 10, |a, b| a + b)) }"),

    // ── Warisan struct (Fase LLVM-14) ──────────────────────────────────────
    (
        "warisan: field induk terbaca, dan tampilannya sama",
        r#"package main
struct Hewan { pub nama: string }
struct Anjing: Hewan { pub ras: string }
pub fn main() {
    let a = Anjing { nama: "Bo", ras: "beagle" }
    wok(a.nama, a.ras)
    wok(a)
}"#),
    (
        "warisan: nilai default milik induk ikut berlaku",
        r#"package main
struct Hewan { pub nama: string = "tanpa nama", pub kaki: int = 4 }
struct Anjing: Hewan { pub ras: string = "campuran" }
pub fn main() { let a = Anjing {}  wok(a.nama, a.kaki, a.ras) }"#),
    (
        "warisan: method induk dipanggil atas anak",
        r#"package main
struct Hewan { pub nama: string }
impl Hewan { pub fn sapa(self) -> string { return "halo " + self.nama } }
struct Anjing: Hewan { pub ras: string }
pub fn main() { wok(Anjing { nama: "Bo", ras: "beagle" }.sapa()) }"#),
    (
        "warisan: rantai tiga tingkat",
        r#"package main
struct A { pub a: int }
struct B: A { pub b: int }
struct C: B { pub c: int }
pub fn main() { let x = C { a: 1, b: 2, c: 3 }  wok(x.a + x.b + x.c) }"#),
    // Bayangan yang MENGGANTI TIPE menentukan rancangannya.
    (
        "warisan: anak membayangi field induk, tipenya ikut berganti",
        r#"package main
struct P { pub n: int }
impl P { pub fn lihat(self) -> string { return "n=" + self.n } }
struct Q: P { pub n: string }
pub fn main() { let q = Q { n: "teks" }  wok(q.n)  wok(q.lihat()) }"#),
    (
        "warisan: field privat induk lewat method warisan",
        r#"package main
struct P { rahasia: int = 5 }
impl P { pub fn baca(self) -> int { return self.rahasia } }
struct Q: P { pub x: int }
pub fn main() { wok(Q { x: 1 }.baca()) }"#),
    (
        "warisan: pola, sebar, dan hook to_string",
        r#"package main
struct Hewan { pub nama: string = "x", pub kaki: int = 4 }
impl Hewan { pub fn to_string(self) -> string { return "<" + self.nama + ">" } }
struct Anjing: Hewan { pub ras: string = "y" }
pub fn main() {
    let a = Anjing { nama: "Bo", ras: "beagle" }
    match a { Anjing { nama, ras } => wok(nama, ras) }
    let b = Anjing { nama: "Rex", ...a }
    wok(b.nama, b.kaki, b.ras)
    wok(a)
}"#),

    // Fase SINKRON-LLVM: `Atomic` dan `Mutex` adalah pegangan di backend ini juga.
    ("Atomic: baca, tulis, tambah, cas, dan salinan yang menunjuk keadaan yang sama", r#"package main
pub fn main() {
    let a = Atomic::new(5)
    wok(a, typeof(a))
    wok(atomic::add(a, 3), atomic::sub(a, 1), atomic::get(a))
    wok(atomic::set(a, 10), atomic::get(a))
    wok(atomic::cas(a, 10, 20), atomic::cas(a, 10, 30), atomic::get(a))
    let b = a
    atomic::add(b, 1)
    wok(atomic::get(a), a == b, a == Atomic::new(21), a != b)
    wok([a, b], (a, 1), "x" + str(a))
    let z = Atomic::new()
    wok(atomic::get(z))
}"#),
    ("Atomic dan Mutex sebagai field, lewat spawn dan closure", r#"package main
struct K { pub hit: Atomic, pub m: Mutex }
fn naik(a: Atomic, n: int) { for i in 0..n { atomic::add(a, 1) } }
pub fn main() {
    let k = K { hit: Atomic::new(0), m: Mutex::new() }
    let ch = make_chan(int, 4)
    for i in 0..4 {
        spawn { naik(k.hit, 100); ch <- 1 }
    }
    for i in 0..4 { <-ch }
    wok(atomic::get(k.hit), k)
    let f = |x| { atomic::add(k.hit, x) }
    wok(f(5))
    var total = 0
    let m = k.m
    wok(m, typeof(m), m == k.m, m == Mutex::new())
    wok(mutex::lock(m))
    wok(mutex::unlock(m))
    let r = mutex::with_lock(m, || { 7 * 6 })
    wok(r)
    wok(mutex::with_lock(m, || "teks"))
    wok("beres")
}"#),
    ("mutex::with_lock menjaga baca-tidur-tulis antar goroutine", r#"package main
pub fn main() {
    let m = Mutex::new()
    let p = Atomic::new(0)
    let ch = make_chan(int, 8)
    for i in 0..8 {
        spawn {
            mutex::with_lock(m, || {
                let v = atomic::get(p)
                time::sleep(0.001)
                atomic::set(p, v + 1)
            })
            ch <- i
        }
    }
    for i in 0..8 { <-ch }
    wok(atomic::get(p))
}"#),
    ("ekor badan perulangan bukan nilai kembalian fungsi tanpa anotasi", r#"package main
fn hitung(n: int) { for i in 0..n { math::abs(i) } }
fn putar(n: int) { var i = 0
    while i < n { i += 1; str::upper("a") } }
fn ulang(xs: []int) { for _, x in xs { x * 2 } }
fn cari(xs: []int) { for _, x in xs { if x > 1 { return x } }
    return -1 }
pub fn main() {
    wok(hitung(3), putar(2), ulang([1, 2]), cari([1, 5]))
}"#),
    ("Atomic dan Mutex lewat method, fungsi tanpa anotasi, Future, Task, Option dan dict", r#"package main
struct Pencacah { pub n: Atomic, pub m: Mutex }
impl Pencacah {
    fn baru() -> Pencacah { Pencacah { n: Atomic::new(0), m: Mutex::new() } }
    fn naik(self) { atomic::add(self.n, 1) }
    fn baca(self) -> int { atomic::get(self.n) }
}
fn buat() { Atomic::new(7) }
fn kunci_baru() { Mutex::new() }
fn tambah(a, n) { atomic::add(a, n) }
fn tukar(a: Atomic) { atomic::cas(a, 7, 70) }
pub fn main() {
    let p = Pencacah::baru()
    p.naik(); p.naik()
    let q = p
    q.naik()
    wok(p.baca(), q.baca(), p == q)
    let a = buat()
    wok(tambah(a, 3), tukar(a), tukar(buat()), atomic::get(a))
    let m = kunci_baru()
    let hasil = mutex::with_lock(m, || { atomic::add(a, 1); [atomic::get(a), 2] })
    wok(hasil, str(a), str(m), """${a} ${m}""")
    let f = Future::new(|| { mutex::with_lock(m, || atomic::add(a, 5)) })
    wok(future::await(f))
    var hit = Atomic::new(0)
    let t = Task::spawn(|| { for i in 0..1000 { atomic::add(hit, 2) }; atomic::get(hit) })
    wok(task::join(t), atomic::get(hit))
    hit = Atomic::new(-4)
    wok(atomic::get(hit), atomic::sub(hit, -9223372036854775807))
    let o: Option<Atomic> = Some(a)
    wok(o, typeof(o), [m] == [m], (a, m) == (a, m), (a, m) == (buat(), m))
    let d = {"x": a, "y": buat()}
    wok(d, atomic::add(d["x"], 1), atomic::get(a))
    let g = Future::new(|| { mutex::with_lock(m, || { let z = [1]; z[4] }) })
    time::sleep(0.02)
    mutex::lock(m); wok("kunci bebas lagi"); mutex::unlock(m)
}"#),

    // Fase CAMPUR: dulu ditolak (`BELUM_DIDUKUNG_LLVM`); elemennya sekarang bertag, jadi `2` tetap bulat.
    ("literal bulat ditambahkan ke array pecahan",
     "package main\npub fn main() { var f = [1.5]\n f = arr::push(f, 2)\n wok(f)\n wok(typeof(f[1]), f[1] / 4, f[0] + f[1]) }"),
    // Fase FFI-LLVM: tipe kembalian dari `return Ok(..)` saja, atau dari `?` plus `return Ok(..)`.
    ("tanpa anotasi: return Ok saja", "package main\nfn f() { return Ok(0) }\npub fn main() { match f() { Ok(v) => wok(\"ok\", v), Err(e) => wok(\"err\", e) } }"),
    ("tanpa anotasi: ? lalu return Ok", "package main\nfn cek(n: int) -> Result<int, string> { if n > 0 { return Ok(n) }\n return Err(\"negatif\") }\nfn f(n) {\n let x = cek(n)?\n return Ok(x * 2) }\npub fn main() { wok(f(3), f(-1)) }"),
    ("? di main yang berhasil", "package main\npub fn main() { let x = Result::Ok(5)?\n let y = [7].first()?\n wok(x + y) }"),
    // Fase MAIN-HASIL (#834): `main` beranotasi `Result`/`Option` dulu ditolak saat kompilasi.
    ("main beranotasi Result yang berhasil", "package main\nfn f(x: int) -> Result<int, string> { Ok(x * 2) }\npub fn main() -> Result<int, string> { wok(f(3)?)\n Ok(5) }"),
    // Fase AMAN-1 (#840): NUL dulu memotong jalur di runtime C — `mkdir("d\0x")` membuat `d`.
    ("jalur ber-NUL tidak menyentuh berkas lain", r#"package main
pub fn main() {
    let z = str(rune(0))
    wok(fs::exists("Cargo.toml" + z + "x"), fs::is_file("Cargo.toml" + z), fs::mkdir("jrg_uji_nul" + z + "x"))
    wok(fs::exists("jrg_uji_nul"), env::get("PATH" + z), fs::delete("jrg_uji_nul" + z))
}
"#),
    // Fase AMAN-21 (#899): gzip:: — CRC32, ukuran, bit cadangan, ekor liar dan data terpotong jadi Err.
    ("gzip:: dan gzip jahat", r#"package main
pub fn main() {
    let z = gzip::compress("halo gzip\n")
    wok(len(z), z[0], z[1], z[2])
    wok(gzip::decompress_text(z).unwrap() == "halo gzip\n")
    wok(gzip::decompress(gzip::compress([0, 255, 7])))
    let h = [31, 139, 8, 8, 133, 111, 229, 106, 0, 3, 104, 97, 108, 111, 46, 116, 120, 116, 0, 203, 72, 204, 201, 87, 72, 175, 202, 44, 224, 2, 0, 57, 190, 200, 48, 10, 0, 0, 0]
    wok(gzip::decompress_text(h + gzip::compress("lagi")))
    var rusak = h
    rusak[31] = 0
    wok(gzip::decompress(rusak))
    wok(gzip::decompress_text(gzip::compress([255, 254])))
    wok(gzip::decompress(h + [0]))
    wok(gzip::decompress([80, 75, 3, 4]))
    var cadangan = h
    cadangan[3] = 40
    wok(gzip::decompress(cadangan))
    wok(gzip::decompress(h[0:20]))
}
"#),
    // Fase AMAN-29 (#908): masukan di pesan galat dipotong dan kendalinya di-escape — pesan tidak tumbuh mengikuti masukan.
    ("pesan galat toml::/url:: tidak mengutip masukan utuh", r#"package main
fn main() {
    let x = str::repeat("9", 2000)
    for _, r in [toml::parse("a = " + x), toml::parse("a = " + x + "z"), toml::parse("[" + str::repeat("k", 500) + "]\n[" + str::repeat("k", 500) + "]")] {
        match r {
            Ok(_) => wok("ok"),
            Err(e) => wok(len(e), e),
        }
    }
    for _, r in [url::parse("http://h:" + x), url::parse("http://" + str::repeat("a", 300) + "%41/"), url::parse("http://h:8a")] {
        match r {
            Ok(_) => wok("ok"),
            Err(e) => wok(len(e), e),
        }
    }
}
"#),
    // Fase SEBAR-VARIAN (#975): sebar di literal varian ber-field dari struct atau varian enum yang sama.
    ("sebar di literal varian: dari struct dan varian enum", r#"package main
enum E { V { a: int, b: int }, W { a: int }, U, T(int), X { z: string } }
struct P { pub a: int, pub b: int }
struct Q { pub a: int }
fn ambil(e: E) -> E { E::V { a: 7, ...e } }
pub fn main() {
    let x = E::V { a: 1, b: 2 }
    wok(E::V { a: 5, ...x })
    wok(E::V { ...x })
    wok(E::V { b: 9, ...E::W { a: 3 } })
    wok(E::V { b: 1, ...P { a: 4, b: 6 } })
    wok(E::V { b: 1, ...Q { a: 8 } })
    wok(ambil(x))
    wok(E::W { ...E::W { a: 2 } })
}
"#),
    // Fase OPSI-GANTI (#973–#974): lokal `Option` berganti isi jadi nilai bertag; method `Option` atas nilai bertag.
    ("opsi: lokal Option berganti isi", r#"package main
pub fn main() {
    var o = Some(1)
    o = Some(o)
    o = Some(o)
    wok(o)
    match o { Some(v) => wok(v), None => wok("n") }
    var p = Some(1)
    p = None
    p = Some("t")
    wok(p, p.is_some())
    var q = Some(3)
    q = None
    wok(q, q.is_none())
    var w = Some(1)
    for i in 0..3 { if i == 1 { w = Some([i]) } }
    wok(w)
    var x = nil
    x = Some(4)
    wok(x.is_some(), x.unwrap(), x.unwrap_or(0))
    x = Ok("a")
    wok(x.is_ok(), x.is_err(), x.unwrap())
    x = None
    wok(x.is_none(), x.unwrap_or(9))
}
"#),
    // Fase PANGKAT-TEPAT (#970–#971): `float ** int` dibulatkan tepat di tiga mesin; `**` atas nilai bertag.
    ("pangkat: pecahan dibulatkan tepat, nilai bertag", r#"package main
fn f(x: float, n: int) -> float { return x ** n }
pub fn main() {
    let xs = [1.1, 1.0001, 0.7, 9.87654321, 1.01]
    let ns = [10, 37, 123, 15, 1000]
    for i, x in xs { wok(f(x, ns[i])) }
    wok(1.1 ** 10, 2 ** -3, 3 ** 0.5)
    var x = nil
    x = 2
    wok(x ** 10, x ** -2, x ** 0.5)
    x = 1.1
    wok(x ** 10, x ** 2.5)
    var n = [1, 2.5]
    n[0] **= 2
    n[1] **= 2
    wok(n)
}
"#),
    // Fase TAMBAH-TEKS (#967–#968): `+` dengan teks menghasilkan teks, dua array bertag tersambung, `dict::set` berjenis lain.
    ("tambah: teks lawan apa pun, array bertag, dict::set berjenis lain", r#"package main
pub fn main() {
    var c = [1]
    c = c + "z"
    wok(c, typeof(c))
    var e = [1]
    e = e + [2] + "z"
    wok(e)
    var n = 1
    n = n + "x"
    wok(n, len(1 + "ab"))
    var s = "x"
    s = s + 1 + true + [3, 4]
    wok(s)
    var x = nil
    x = [1, 2]
    var z = nil
    z = ["q"]
    let w = x + z + [3.5]
    wok(w, len(w), w[1])
    var d = {"a": 1}
    d = dict::set(d, "b", 2)
    d = dict::set(d, 3, "tiga")
    wok(d, d["a"] + 1)
}
"#),
    // Fase ISI-ARRAY (#965–#966): elemen `var` array ditulis berjenis lain; literal wadah bersama bukan-wadah.
    ("array: elemen ditulis berjenis lain, wadah campur bukan wadah", r#"package main
pub fn main() {
    var a = [1, 2]
    a[1] = "q"
    wok(a, a[0] + 1)
    var b = [1, 2]
    b = arr::push(b, 3)
    b[0] = "q"
    wok(b)
    var c = [[1], [2]]
    c[0][0] = "q"
    wok(c)
    var e = [[1, 2], "z"]
    e[1] = [1, 1]
    wok(e, arr::max(e), arr::min(e))
    var f = [[1], {"a": 1}]
    f[0] = [3]
    wok(f)
    var g = ["a"]
    g[0] = 5
    g = arr::push(g, [1])
    wok(g)
    var h = [1, 2]
    for i in 0..2 { h[i] = 1.5 }
    wok(h)
}
"#),
    // Fase AMAN-39 (#962): literal array berisi array berbeda panjang atas variabel/tuple/Option jadi slice.
    ("array bersarang berbeda panjang atas tuple dan Option", r#"package main
pub fn main() {
    let x = 1
    let t = (1, "b")
    let p = Some(2)
    var a = [[t], [t, t], []]
    a[2] = [t]
    wok([[x], [x, x]], a, [[p], [p, p]])
    for _, r in [[("a", "b")], [("c", "d"), ("e", "f")]] { wok(len(r), r) }
}
"#),
    // Fase LABEL-LLVM (#952–#953): `str(x)` di rantai sambungan ditulis langsung kalau `x` ternyata bulat.
    ("teks: str(aritmetika/field) di rantai sambungan", r#"package main
struct R { pub id: int, pub skor: float }
pub fn main() {
    let x: int = -9223372036854775807 - 1
    let r = R { id: 7, skor: 1.5 }
    let f = 2.5
    let a = [3, 40, -5]
    wok("a" + str(x % 10) + "b" + str(r.id / 2) + str(f * 2.0) + "|" + str(x))
    wok("n" + str(r.id - 10) + "|" + str(3 * 4) + "|" + str(r.skor) + str(a[1] % 7) + str(a[2]))
    let lebar = 7
    wok("x" + str(lebar * 1000000000000) + "/" + str(0) + str(-0))
}
"#),
    // Fase POLA-BERTAG (#948–#951): pola varian enum generik, varian unit telanjang, dan `for` atas nilai bertag.
    ("bertag: pola Option/Result/enum generik", r#"package main
enum Pohon<T> { Daun(T), Cabang(T, int), Kosong }
fn cek(x) {
    match x {
        Some(1) => "satu",
        Some(v) => "some " + str(v),
        None => "none",
        Ok(v) => "ok " + str(v),
        Err(e) => "err " + e,
        Pohon::Daun(d) => "daun " + str(d),
        Cabang(a, b) => "cabang " + str(a) + " " + str(b),
        Kosong => "kosong",
        _ => "lain",
    }
}
fn belakangan() {
    let a = [Some([1, 2]), 5]
    wok(cek(a[0]))
    let b = [Some(Some(3)), "x"]
    match b[0] {
        Some(Some(n)) => wok("dalam", n),
        _ => wok("tidak"),
    }
}
pub fn main() {
    let xs = [Some(1), Some("dua"), None, 4]
    for _, x in xs { wok(cek(x)) }
    let r: Result<int, string> = Ok(7)
    let e: Result<int, string> = Err("rusak")
    let ys = [r, e, Pohon::Daun(2.5), Pohon::Cabang("c", 3), "s"]
    for _, y in ys { wok(cek(y)) }
    let k: Pohon<int> = Pohon::Kosong
    let zs = [k, 1]
    wok(cek(zs[0]))
    belakangan()
    let campur = [Some(9), "q"]
    let Some(q) = campur[0] else { return }
    wok("q", q + 1)
    wok("akhir")
}
"#),
    ("bertag: varian unit telanjang", r#"package main
enum Arah { Kiri, Kanan }
pub fn main() {
    let a = [Arah::Kiri, 1, None, Arah::Kanan]
    for _, x in a {
        match x {
            Kiri => wok("kiri"),
            Arah::Kanan => wok("kanan"),
            None => wok("none"),
            n => wok("lain", n),
        }
    }
}
"#),
    ("bertag: for atas dict, array, teks, bulat", r#"package main
pub fn main() {
    var d = dict::new()
    d["m"] = {"b": 2, "a": [1, "x"]}
    d["n"] = [5, "enam", 7.5]
    d["s"] = "héllo"
    d["k"] = 3
    for k in d["m"] { wok("kunci", k) }
    for k, v in d["m"] { wok(k, v) }
    for i, v in d["n"] {
        if i == 1 { continue }
        wok(i, v)
    }
    for i, c in d["s"] {
        if c == 'l' { break }
        wok(i, c)
    }
    for i in d["k"] { wok("n", i) }
    var e = d["n"]
    for i, v in e { e[0] = 99; wok(v) }
    wok(e)
    var jumlah = 0
    for _, v in [1, "a", 2.5] { jumlah = jumlah + 1 }
    wok(jumlah)
}
"#),
    // Fase CELAH-BERTAG (#945–#947): tulis lewat indeks ke array/dict bertag (tanpa alias), `t.0` atas tuple bertag.
    ("bertag: tulis lewat indeks, field tuple", r#"package main
pub fn main() {
    var a = []
    a = arr::push(a, ("x", 1))
    a = arr::push(a, 5)
    let t = a[0]
    wok(t.0, t.1)
    var d = dict::new()
    d["k"] = [1, "dua"]
    d["m"] = {"a": 1}
    d["n"] = 3
    var e = d["k"]
    e[1] = "tiga"
    e[-1] = [9]
    var f = d["m"]
    f["b"] = "x"
    f["a"] = 2.5
    wok(d, e, f)
    d["k"] = e
    var g = e
    g[0] = 100
    wok(d, e, g)
}
"#),
    ("bertag: tulis lewat jalur bersarang", r#"package main
pub fn main() {
    var d = dict::new()
    d["k"] = [1, "dua"]
    d["n"] = 3
    d["m"] = {"a": 1}
    d["k"][1] = "x"
    d["k"][-2] = [7]
    d["m"]["b"] = "baru"
    var a = []
    a = arr::push(a, [1, 2])
    a = arr::push(a, "s")
    a[0][1] = "y"
    let salin = d["k"]
    d["k"][0] = 0
    wok(d, a, salin)
}
"#),
    // Fase TEKS-LLVM (#942–#944): sambungan teks n-ari (bulat, `str(bulat)`, negatif, MIN), `s[i]`/`len` lewat
    // memo di IR, `reverse`/`replace` jalur cepat — atas teks ASCII dan multibyte.
    ("teks: sambungan n-ari, indeks dan len lewat memo, reverse/replace", r#"package main
fn nama() { return "fn" }
pub fn main() {
    let n = -42
    let m = -9223372036854775807 - 1
    var s = "a"
    s = s + "b" + "c"
    wok("x" + str(1) + ":" + str(-7) + str(n) + "|" + 0 + "|" + m)
    wok("" + "" + "")
    wok("p" + str(2.5) + "q" + 1.5 + 'r' + true)
    wok("t" + nama() + str("u") + str([1, 2]) + s)
    var t = ""
    for i in 0..5 { t = t + str(i) + "," + i * i + ";" }
    wok(t, len(t))
    for _, w in ["", "abc", "aé日z", "日本", "x"] {
        var o = str(len(w)) + ":"
        for i in 0..len(w) { o = o + str(w[i]) + str(str::char_at(w, i)) + str(w[-1 - i]) }
        wok(o, str::reverse(w), str::replace(w, "a", "_"), str::replace("aXbXXc", "XX", "-"))
    }
}
"#),
    // Fase AMAN-38 (#930–#936): cabang `typeof` pasti, `map_err` di penduga, `Ok(None)` lalu `Ok(Some(..))`,
    // bulat+pecahan di satu literal, `rune` di `str::`, hasil `map` berukuran tetap, dict campur di `for`.
    ("typeof pasti, map_err, separuh Result, literal bulat+pecahan, map meluruh", r#"package main
struct W { pub t: int }
fn _byte(x) {
    if typeof(x) == "string" { return str::bytes(x) }
    if typeof(x) != "array" { return [] }
    return x
}
fn _cek(w) { if w.t < 0 { return Err("negatif") } return Ok(w) }
fn _tiga(s) {
    if s == "" { return Err("kosong") }
    return Ok((1, 2, 3))
}
fn urai(s) {
    if len(s) > 10 { return Err(«panjang ${s}») }
    let (a, b, c) = _tiga(s).map_err(|e| «x ${s}: ${e}»)?
    return _cek(W { t: a + b + c - len(s) }).map_err(|e| «y ${s}: ${e}»)
}
fn cari(n) {
    if n < 0 { return Err("negatif") }
    if n == 0 { return Ok(None) }
    return Ok(Some((n * 2, ["a", "b"])))
}
fn bikin() { return Ok({"A": "1", "B": "2"}) }
fn kunci() {
    let d = bikin().map_err(|e| «x: ${e}»)?
    var k = []
    for n, _ in d { k = arr::push(k, n) }
    return Ok(k)
}
fn isi(e, kini) { return [math::min(3.0, e[0] + 0.5), kini] }
pub fn main() {
    wok(len(_byte("ab")), len(_byte([1, 2, 3])), len(_byte(7)))
    wok(urai("ab"), urai(""), urai("abcdefghijk"))
    wok(cari(2).unwrap(), cari(0).unwrap(), cari(-1))
    wok(kunci())
    let kini = 5
    let d = {"a": [1.0, 2]}
    var e = dict::has(d, "a") $ isi(d["a"], kini) : [3 as float, kini]
    wok(e, isi([2.5, 1], 9))
    wok(str::is_alphanumeric('a'), str::is_alphanumeric('-'))
    var ops = arr::map(["p", "q"], |x| ["=", x])
    ops = arr::concat(ops, arr::push([], ["+", "r"]))
    wok(ops)
    for k, v in {"x": 1, "y": "dua"} { wok(k, v) }
}
"#),
    // Fase AMAN-38 (#938): `Option<any>` ke `Option<T>`, lokal yang berganti jenis di ekor blok, dict berisi dict,
    // `arr::min`/`max` atas slice, argumen dari fungsi ber-closure.
    ("None tanpa petunjuk ke field Option, v = v[k] di ekor blok, dict berisi dict", r#"package main
struct O { pub nama: string, pub bawaan: Option<string> = None }
fn buat(n, b) { return O { nama: n, bawaan: b } }
fn ambil(data, j) {
    var v = data
    for _, k in str::split(j, ".") {
        if typeof(v) == "dict" {
            if !dict::has(v, k) { return Err("tidak ada") }
            v = v[k]
        } else {
            return Err("bukan dict")
        }
    }
    return Ok(v)
}
fn cari(cs, dari, a) {
    var i = dari
    while i < len(cs) {
        if cs[i] == a { return i }
        i += 1
    }
    return -1
}
pub fn main() {
    wok(buat("a", None), buat("b", Some("x")))
    let d = {"a": {"b": "x"}, "c": "y"}
    wok(ambil(d, "a.b"), ambil(d, "c"), ambil(d, "c.z"))
    let cs = arr::map(str::chars("bbab"), |r| str(r))
    wok(cari(cs, 0, "a"))
    var xs: []float = []
    xs = arr::push(xs, 4.5)
    xs = arr::push(xs, 2.0)
    wok(arr::min(xs), arr::max(xs))
    let ini = {"": {"nama": "jrg"}, "s": {"port": 8080, "host": "h"}}
    for b, isi in ini { for k, v in isi { wok(b, k, v) } }
}
"#),
    // Fase AMAN-37 (#926–#929): urutan atas array bertag, `sort_desc` stabil, literal campur, konstanta modul.
    ("urutan array bertag, sort_desc stabil, literal campur dari variabel", r#"package main
const NAMA = ["nol", "satu", "dua"]
pub fn main() {
    var a = []
    a = arr::push(a, 2)
    a = arr::push(a, 2.0)
    a = arr::push(a, 1)
    wok(arr::sort_desc(a), arr::sort(a))
    var h = []
    for _, k in ["pisang", "apel", "jeruk", "anggur"] {
        let n = len(k)
        let i = 0
        h = arr::push(h, [n, i, k])
    }
    wok(arr::sort(h), arr::sort_desc(h))
    var x = []
    x = [x, 1]
    var y = []
    y = [y, 2]
    var t = []
    t = [t, true]
    var f = []
    f = [f, false]
    wok(x < y, y < x, x <= x, f < t)
    wok(NAMA[1], NAMA[-1], len(NAMA))
    var s = ""
    for i, c in "aé😀中z" { s = s + str(i) + c }
    wok(s)
}
"#),
    // Fase AMAN-34 (#919): array/dict di nilai bertag ditampilkan dan dibandingkan penjelajah C tanpa rekursi.
    ("tampil array/dict bertag berisi ragam nilai", r#"package main
struct P { pub x: int, pub y: string }
enum W { Merah, Isi(int) }
pub fn main() {
    var a = []
    a = [a, 1, 2.5, "teks", 'r', true, nil]
    wok(a)
    var d = dict::new()
    d["k"] = 1
    d["s"] = 2
    var x = []
    x = [x, d, [d], P { x: 1, y: "b" }, W::Isi(3), W::Merah, Some(4), (1, "t")]
    wok(x)
    let kosong: dict<int> = dict::new()
    var y = []
    y = [y, kosong, [[]], [1.0, 2.0], -0.5]
    wok(y, str(y), len(str(y)))
    var z = []
    z = [z, [[1, 2], [3]], ["a", "b"]]
    wok(z)
}
"#),
    ("== atas array/dict bertag: urutan sisip dict, NaN, bulat lawan pecahan", r#"package main
fn f(x) { return x }
pub fn main() {
    var a = []
    var b = []
    a = [a, 1, "x"]
    b = [b, 1, "x"]
    var c = []
    c = [c, 1, "y"]
    var d = dict::new()
    d["b"] = 1
    d["a"] = 2
    var e = dict::new()
    e["a"] = 2
    e["b"] = 1
    var p = []
    p = [p, d]
    var q = []
    q = [q, e]
    var r = []
    r = [r, 2.0, math::NAN]
    var s = []
    s = [s, 2, math::NAN]
    wok(a == b, a == c, a != c, p == q, r == s, [a] == [b], a == [[], 1, "x"])
    var m = []
    m = [m, 1.0]
    var n = []
    n = [n, 1]
    wok(m == n, m == p, [] == a)
}
"#),
    // Fase AMAN-34 (#918): `x = [.., x, ..]` memindahkan `x`; salinan yang diambil sebelumnya tidak ikut berubah.
    ("x = [.., x, ..] memindahkan x, salinan lama utuh", r#"package main
pub fn main() {
    var a = []
    a = [a]
    var c = a
    a = [a, [3]]
    wok(a, c)
    var z = []
    var simpan = []
    var i = 0
    while i < 3 {
        simpan = arr::push(simpan, z)
        z = [z, i]
        i += 1
    }
    wok(z, simpan)
    var d = [1]
    let f = || len(d)
    d = [d, [2]]
    var e = [1]
    e = [e, e]
    wok(f(), d, e)
}
"#),
    // Fase AMAN-30 (#909–#910): base64 satu ejaan per isi (kelas CVE-2026-3446), `crypto::base64url_*` ketat.
    ("base64 dan base64url: satu isi satu ejaan", r#"package main
pub fn main() {
    for _, s in ["aGk=", " aGk= ", "aGk=aGk=", "aGl=", "aG k=", "a===", "ab=c", "YQ==", "YR==", "aGk"] {
        match crypto::base64_decode_bytes(s) {
            Ok(b) => wok("ok", b),
            Err(e) => wok(e),
        }
    }
    wok(crypto::base64url_encode([251, 255]), crypto::base64url_encode("hi"))
    wok(crypto::base64url_decode_bytes("-_8"), crypto::base64url_decode("aGk"))
    for _, s in ["aGk=", "a+b", "aGl", "a"] { wok(crypto::base64url_decode_bytes(s)) }
}
"#),
    // `env::os`/`env::arch`: satu daftar nama di tiga mesin (Rust `std::env::consts`, C praprosesor di runtime LLVM).
    ("env::os dan env::arch dari daftar nama yang sama", r#"package main
pub fn main() {
    let o = env::os()
    let a = env::arch()
    wok(arr::contains(["linux", "android", "macos", "windows", "freebsd", "tak-dikenal"], o))
    wok(arr::contains(["x86_64", "aarch64", "arm", "x86", "riscv64", "tak-dikenal"], a))
    wok(o, a, typeof(o))
}
"#),
    // Fase AMAN-29 (#907): `fs::safe_join` — `..`, jalur absolut, `\`, huruf drive, kendali jadi `Err`.
    ("fs::safe_join dan jalur yang keluar dari dasarnya", r#"package main
fn main() {
    let d = fs::join(fs::temp_dir(), "jrg-gabung-aman")
    fs::mkdir(fs::join(d, "statis/css"))
    fs::write(fs::join(d, "berkas.txt"), "x")
    wok(str::replace(fs::safe_join(d, "statis/css/a.css").unwrap(), d, "<d>"))
    wok(str::replace(fs::safe_join(d, "baru/belum/ada.txt").unwrap(), d, "<d>"))
    wok(fs::safe_join(d, "").unwrap() == d, fs::safe_join(d, "statis/").is_ok())
    wok(fs::join(d, "/etc/passwd"))
    for _, r in ["../rahasia", "statis/../../x", "/etc/passwd", "a\\b", "C:/w", "a//b", "./a", "a\nb"] {
        match fs::safe_join(d, r) {
            Ok(p) => wok("lolos", p),
            Err(e) => wok(str::replace(e, d, "<d>")),
        }
    }
    match fs::safe_join(fs::join(d, "berkas.txt"), "a") {
        Ok(p) => wok("lolos", p),
        Err(e) => wok(str::replace(e, d, "<d>")),
    }
    wok(fs::safe_join(fs::join(d, "tidak-ada"), "a").is_err())
}
"#),
    // Fase 9 E4 (#1381): memo analisis pemulihan — `b` selesai diperiksa saat `a` dianggap bersih sementara; `a`
    // ternyata menulis teks ke `var` modul, jadi loop yang cuma memanggil `b` tidak boleh dipulihkan (dulu `[, , , ]`).
    ("memo pemulihan tidak bersandar pada fungsi yang ternyata kotor", r#"package main
var G: []string = []
fn a(i: int, n: int) -> int {
    if n > 0 { return b(i, n - 1) }
    G = G + ["isi" + str(i * 7)]
    return 0
}
fn b(i: int, n: int) -> int {
    if n > 5 { return 0 }
    return a(i, n)
}
pub fn main() {
    var x = 0
    for i in 0..3 { x = x + a(i, 9) }
    var y = 0
    for i in 0..4 { y = y + b(i + 10, 0) }
    wok(x, y, G)
}"#),
    // Fase 9 D bagian 2 (#1380): `fs::safe_join` lewat jembatan mini (`jalur_inti`) — tautan simbolik di dalam,
    // ke luar, menggantung, dan kembali ke dasarnya.
    ("fs::safe_join dan tautan simbolik lewat jembatan mini", r#"package main
fn main() {
    let akar = fs::join(fs::temp_dir(), "jrg-gabung-tautan")
    proses::jalankan("rm", ["-rf", akar])
    let d = fs::join(akar, "dasar")
    fs::mkdir(fs::join(d, "asli/sub"))
    fs::mkdir(fs::join(akar, "luar"))
    proses::jalankan("ln", ["-s", fs::join(d, "asli"), fs::join(d, "dalam")])
    proses::jalankan("ln", ["-s", fs::join(akar, "luar"), fs::join(d, "kabur")])
    proses::jalankan("ln", ["-s", fs::join(akar, "hilang"), fs::join(d, "gantung")])
    proses::jalankan("ln", ["-s", "..", fs::join(d, "asli/balik")])
    for _, r in ["dalam/a.txt", "dalam/sub/", "kabur/a.txt", "gantung", "asli/balik/asli", "asli/sub/x/y"] {
        match fs::safe_join(d, r) {
            Ok(p) => wok("ok", str::replace(p, akar, "<a>")),
            Err(e) => wok(str::replace(e, akar, "<a>")),
        }
    }
    wok(fs::safe_join(d + "/", "asli").unwrap() == d + "/asli", fs::safe_join(fs::join(d, "dalam"), "sub").is_ok())
    wok(str::replace(fs::safe_join(fs::join(akar, "tidak-ada"), "a").unwrap_err(), akar, "<a>"))
    wok(fs::safe_join("", "a"), fs::safe_join(d, "a\u0085b"))
    proses::jalankan("rm", ["-rf", akar])
}
"#),
    // Fase 9 D bagian 2 (#1380): `zip::`/`tar::` list/read/read_text lewat jembatan mini (`arsip_inti`), juga
    // `.tar.gz`, arsip rusak, berkas hilang; `create` masih jembatan penuh.
    ("zip:: dan tar:: baca lewat jembatan mini", r#"package main
fn bersih(t) { return str::replace(str(t), fs::temp_dir(), "<t>") }
fn main() {
    let d = fs::join(fs::temp_dir(), "jrg-arsip-mini")
    fs::mkdir(d)
    let z = fs::join(d, "a.zip")
    wok(zip::create(z, {"a.txt": "halo ✓", "dir/b.bin": [0, 255, 7], "dir/": ""}))
    wok(zip::list(z))
    wok(zip::read_text(z, "a.txt"), zip::read(z, "dir/b.bin"), zip::read(z, "a.txt"))
    wok(zip::read(z, "hilang"), zip::read_text(z, "dir/"), zip::read_text(z, "dir/b.bin"))
    fs::write(fs::join(d, "bukan.zip"), "bukan arsip")
    wok(bersih(zip::list(fs::join(d, "bukan.zip"))), bersih(zip::read(fs::join(d, "tidak-ada.zip"), "a")))
    for _, t in ["a.tar", "a.tar.gz"] {
        let p = fs::join(d, t)
        wok(tar::create(p, {"a.txt": "halo tar", "dir/b.bin": [1, 2, 255]}))
        wok(tar::list(p))
        wok(tar::read_text(p, "a.txt"), tar::read(p, "dir/b.bin"), tar::read(p, "dir"))
        wok(tar::read(p, "hilang"), tar::read_text(p, "dir/b.bin"))
    }
    wok(bersih(tar::list(fs::join(d, "bukan.zip"))), bersih(tar::list(d)))
    fs::delete(d)
}
"#),
    // Fase AMAN-28 (#906): `semver::` — awalan `v`, nol di depan, versi telanjang dan spasi di rentang jadi `Err`.
    ("semver::parse/compare/satisfies dan bentuk ambigunya", r#"package main
fn main() {
    let v = semver::parse("1.2.3-rc.10+linux.01").unwrap()
    wok(v)
    wok(v.pra[1] + 1, typeof(v.pra[0]))
    for _, p in [["1.0.0-alpha", "1.0.0-alpha.1"], ["1.0.0-beta.11", "1.0.0-beta.2"], ["1.0.0", "1.0.0-rc.1"], ["1.0.0+a", "1.0.0+b"]] {
        wok(p[0], p[1], semver::compare(p[0], p[1]).unwrap())
    }
    for _, r in [["1.9.0", "^1.2.3"], ["2.0.0", "^1.2.3"], ["0.3.0", "^0.2.3"], ["1.2.9", "~1.2.3"], ["1.3.0", ">1.2"],
                 ["2.0.0-rc.1", "<2.0.0"], ["1.3.0-beta", "^1.2.3"], ["1.2.3-beta.2", "^1.2.3-beta.1"], ["3.1.0", "<1 || >=3, <4"]] {
        wok(r[0], r[1], semver::satisfies(r[0], r[1]).unwrap())
    }
    for _, s in ["v1.2.3", "01.2.3", "1.2", "1.2.3-01", "1.2.3-a..b", "9223372036854775808.0.0", " 1.2.3"] {
        wok(semver::parse(s).unwrap_err())
    }
    for _, r in ["1.2.3", ">= 1.2 <2", "1.2.3 - 2.0.0", "1.x", ">=1,", ""] {
        wok(semver::satisfies("1.2.3", r).unwrap_err())
    }
    wok(semver::compare("1.0.0", "v1").unwrap_err())
}"#),
    // Fase AMAN-26 (#904): `toml::` — kunci/tabel kembar, tabel diperluas, bilangan di luar 64 bit jadi `Err`.
    ("toml::parse/stringify dan bentuk ambigunya", r#"package main
fn main() {
    let d = toml::parse("judul = \"jrg\"\nversi.utama = 1\n[paket]\nnama = 'x'\nangka = [1, 2.5, 0xff, -inf]\nw = 2024-02-29T10:00:00+07:00\n[[dep]]\nn = \"a\"\n[[dep]]\nn = \"b\"\n").unwrap()
    wok(d)
    wok(d.paket.angka, d.dep[1].n, typeof(d.paket.w))
    wok(toml::stringify(d).unwrap())
    for _, s in ["a = 1\na = 2", "[t]\n[t]", "a.b = 1\n[a]", "a = {b = 1}\na.c = 2", "a = [1]\n[[a]]",
                 "a = 9223372036854775808", "a = 012", "a = 1__0", "a = \"\\x41\"", "a = \"\\uD800\"",
                 "a = 1\rb = 2", "a = 2023-02-29", "a = {b = 1,}", "a = abc"] {
        wok(toml::parse(s).unwrap_err())
    }
    wok(toml::stringify(dict { a: (1, 2) }).unwrap_err())
    wok(toml::stringify([1]).unwrap_err())
    wok(toml::stringify({"a b": "\"\n", "c": [dict { d: 1 }], "e": dict {}}).unwrap())
}"#),
    // Fase AMAN-25 (#903): kepala `Host` dicocokkan dengan daftar izin; `Host` cacat dan kembar jadi `Err`.
    ("dok::host_check", r#"package main
fn req(hs) {
    return dict { headers: hs, body: "" }
}
fn main() {
    let izin = ["contoh.id", ".jrg.web.id", "127.0.0.1:8080", "[::1]:8080"]
    for _, h in ["contoh.id", "CONTOH.id.", "a.jrg.web.id:443", "jrg.web.id", "evil-jrg.web.id", "127.0.0.1:8080",
                 "127.0.0.1:9090", "localhost", "[0::1]:8080", "0x7f.0.0.1:8080", "contoh.id@evil", "contoh.id:"] {
        wok(h, dok::host_check(req([("Host", h)]), izin))
    }
    wok(dok::host_check(req([]), izin))
    wok(dok::host_check(req([("host", "contoh.id"), ("Host", "evil")]), izin))
    wok(dok::host_check(req([("X-Forwarded-Host", "contoh.id"), ("Host", "evil")]), izin))
}
"#),
    // Fase AMAN-24 (#902): badan formulir dan multipart diurai ketat, pengalihan cuma ke jalur lokal.
    ("dok::form, dok::multipart, dok::safe_redirect", r##"package main
fn req(ct, body) {
    return dict { headers: [("content-type", ct)], body: body }
}
fn main() {
    let f = dok::form(req("application/x-www-form-urlencoded; charset=UTF-8", "a=1&b=x+y&a=%C3%A9&;c=2"))
    wok(f)
    wok(dok::form(req("text/plain", "a=1")).unwrap_err())
    wok(dok::form(req("multipart/form-data; boundary=x", "")).unwrap_err())
    wok(dok::form(req("application/x-www-form-urlencoded", "a=%zz")).is_err())
    let b = "--B\r\nContent-Disposition: form-data; name=\"teks\"\r\n\r\nhalo\r\n--B\r\nContent-Disposition: form-data; name=\"f\"; filename=\"../../etc/passwd\"\r\nContent-Type: text/plain\r\n\r\nisi\r\n--B--\r\n"
    let m = dok::multipart(req("multipart/form-data; boundary=B", b)).unwrap()
    wok(len(m), m[0]["nama"], m[0]["isi"], m[1]["berkas"], m[1]["tipe"])
    wok(dok::berkas_aman(m[1]["berkas"]), dok::berkas_aman(".."), dok::berkas_aman("NUL.txt"))
    let dua = "--B\r\nContent-Disposition: form-data; name=\"a\"; filename=\"x\"; filename*=UTF-8''y\r\n\r\nz\r\n--B--"
    wok(dok::multipart(req("multipart/form-data; boundary=B", dua)).unwrap_err())
    wok(dok::multipart(req("multipart/form-data; boundary=B", "--B\r\nContent-Disposition: form-data; name=a\r\n\r\nz")).unwrap_err())
    wok(dok::multipart(req("multipart/form-data", "")).unwrap_err())
    for _, t in ["/akun", "//evil.com", "/\\evil.com", "https://evil.com", "/..//evil", "/a/../b?x=1"] {
        let r = dok::safe_redirect(t, "/")
        wok(t, dok::header_get(r.headers, "Location"))
    }
}
"##),
    // Fase AMAN-23 (#901): satu pengurai URL; URL yang dibaca lain oleh pengurai lain jadi `Err`.
    ("url:: dan URL ambigu", r##"package main
pub fn main() {
    let u = url::parse("HTTPS://Pak:rahasia@Contoh.ID/a/./b/../c?x=1&x=2#f").unwrap()
    wok(u.skema, u.host, u.port, u.jalur, u.query, u.fragmen, u.pengguna, u.sandi)
    wok(dict::has(url::parse("http://h/").unwrap(), "query"), url::parse("http://[0::1]:8080/%2e%2E/x").unwrap().host)
    for _, r in ["g", "../g", "/g", "//q/r", "?y", "#s", "", "../../../g", "HTTPS://X"] {
        wok(url::join("http://a/b/c/d;p?q", r).unwrap())
    }
    for _, s in [" http://a/", "http://a/\tb", "http://a\\@b/", "http://a@b@c/", "http:a", "/rel", "http://0x7f.1/",
                 "http://2130706433/", "http://0177.0.0.1/", "http://%31.2.3.4/", "http://ä.id/", "http://a:0/",
                 "http://[fe80::1%25e]/", "http://a/%zz", "http:///x"] {
        wok(url::parse(s).unwrap_err())
    }
    wok(url::build(dict { skema: "https", host: "a.id", port: 8443, jalur: "/x", query: "q=1" }).unwrap())
    wok(url::build(dict { skema: "https", host: "a.id/@evil" }).unwrap_err())
    wok(url::build(dict { skema: "https", host: "a.id", jalur: "x" }).unwrap_err())
    wok(url::query_parse("?a=1&a=2;b=3&&c&d=x+y%2B%C3%A9").unwrap())
    wok(url::query_parse("a=%ff").unwrap_err())
    wok(url::query_build([["a b", "x&y=z"], ["k", "é+"]]), url::query_build(dict { b: 2, a: "1" }))
    let p = url::query_build([["a", "1&admin=1"]])
    wok(p, url::query_parse(p).unwrap())
    wok(str::contains(http::get("http://u:p@127.0.0.1:1/").unwrap_err(), "kredensial"))
}
"##),
    // Fase AMAN-20 (#895–#898): penjaga SSRF menilai alamat hasil DNS, juga ejaan angka dan IPv6 pembungkus.
    ("http::hanya_publik menolak alamat internal", r#"package main
pub fn main() {
    wok(str::contains(http::get("http://127.0.0.1:1/").unwrap_err(), "sambungan ditolak"))
    http::hanya_publik(true)
    for _, u in ["http://127.0.0.1:1/", "http://localhost:1/", "http://[::1]:1/", "http://[::ffff:169.254.169.254]/",
                 "http://169.254.169.254/latest", "http://10.0.0.1/"] {
        wok(str::contains(http::get(u).unwrap_err(), "hanya_publik(true)"))
    }
    // Ejaan angka IPv4 tak baku ditolak pengurai `url::` sebelum sampai ke DNS (Fase AMAN-23).
    wok(str::contains(http::get("http://0x7f.1:1/").unwrap_err(), "tak baku"), str::contains(http::get("http://2130706433:1/").unwrap_err(), "tak baku"))
    wok(dok::http_get("http://127.0.0.1:1/").unwrap_err())
    wok(http::unduh("http://192.168.0.1/x", "x.bin").is_err())
    http::hanya_publik(false)
    wok(str::contains(http::get("http://[::1]:1/").unwrap_err(), "sambungan ditolak"))
}
"#),
    // Fase AMAN-19 (#893–#894): token CSRF terikat sesi; sandi panjang tidak dihash tiap putaran.
    ("dok::csrf_token terikat sesi, sandi panjang", r#"package main

fn main() {
    let r = "rahasia-yang-panjangnya-32-byte!"
    let t = dok::csrf_token(r, "sesi-a")
    wok(len(str::split(t, ".")), dok::csrf_verify(t, r, "sesi-a", 60))
    wok(dok::csrf_verify(t, r, "sesi-b"), dok::csrf_verify(t + "x", r, "sesi-a"))
    wok(dok::csrf_verify(t, "rahasia-lain-yang-juga-32-byte!!", "sesi-a"), dok::csrf_verify("", r, "sesi-a"))
    wok(dok::csrf_verify("1.AAAAAAAAAAAAAAAAAAAAAA.x", r, "sesi-a"))
    let h = dok::password_hash("a" * 100000, 1000)
    wok(dok::password_verify("a" * 100000, h), dok::password_verify("a" * 99999, h))
}
"#),
    // Fase 9 E3 (#1379): loop yang memanggil lewat nilai fungsi. Closure yang menulis tangkapannya membuat penjaga
    // program menolak pemulihan, jadi teks tangkapan tetap utuh (di bawah `JRG_ARENA_RACUN` ia jadi sampah kalau tidak).
    ("arena: nilai fungsi dan closure penulis tangkapan", r#"package main
struct K { pub n: int, pub s: string, pub f: fn(int) -> int }
fn dua(x: int) -> int { return x * 2 }
fn pakai(f: fn(int) -> int, n: int) -> int {
    var t = 0
    for i in 0..n { t = t + f(i) }
    return t
}
fn putar(k: K, n: int) -> K {
    var h = k
    let f = h.f
    for i in 0..n {
        h.s = "x" + str(f(i))
        h.n = h.n + len(h.s)
    }
    return h
}
pub fn main() {
    var log = ""
    let catat = |x| { log = log + str(x) + ","; x + 1 }
    wok(pakai(catat, 5), log)
    wok(pakai(dua, 4))
    let k = putar(K { n: 0, s: "", f: dua }, 50)
    wok(k.n, k.s)
}
"#),
    // Fase 9 D (#1377): `jwt::`/`dok::` web lewat inti bersama `web_inti` (jembatan mini runtime); klaim dan data
    // berisi struct tetap lewat penyandi `jrgc`, escape atas wadah lewat penampilnya.
    ("jwt dan dok web lewat inti bersama", r#"package main
struct Titik { pub x: int, pub y: int }
pub fn main() {
    let k = "rahasia-yang-panjangnya-32-byte!"
    wok(jwt::sign({"a": [1, 2.5, true, nil], "b": {"z": "é\n\"", "a": -3}}, k)?)
    wok(jwt::sign({"p": Titik { x: 1, y: 2 }}, k)?)
    wok(jwt::sign({"n": 0.0 / 0.0}, k))
    wok(typeof(jwt::verify(jwt::sign({"d": {"e": 1}}, k)?, k)?.d))
    wok(dok::escape_html("<a href='x'>&\"</a>"), dok::escape_html(42), dok::escape_html(1.5), dok::escape_html(nil))
    wok(dok::escape_html(["<b>", 1]))
    let h = dok::password_hash("sandi", 1000)
    wok(str::starts_with(h, "pbkdf2$sha256$1000$"), dok::password_verify("sandi", h), dok::password_verify("Sandi", h))
    wok(dok::password_needs_rehash(h, 1000), dok::password_needs_rehash(h), dok::password_needs_rehash("x$y"))
    wok(dok::password_verify("sandi", "pbkdf2$sha256$1000$AAAA$AAAA"))
    let r = "rahasia-sesi-yang-panjang"
    let s = dok::session_encode({"id": 7, "nama": "ani"}, r)
    wok(dok::session_decode(s, r)?.nama, dok::session_decode(s, r, 100)?.id)
    wok(dok::session_decode(s + "x", r))
    let s2 = dok::session_encode({"t": Titik { x: 3, y: 4 }}, r)
    wok(dok::session_decode(s2, r)?.t.y)
    let c = dok::csrf_token(k, "sesi")
    wok(dok::csrf_verify(c, k, "sesi"), dok::csrf_verify(c, k, "lain"))
}
"#),
    // Fase AMAN-18 (#892): `dok::render` menempatkan nilai menurut konteks HTML — URL berskema berbahaya
    // diganti penanda, nilai di `<script>`, atribut `on*` dan atribut tanpa kutip ditolak.
    ("dok::render menurut konteks HTML", r#"package main
pub fn main() {
    let d = {"u": "javascript:alert(1)", "ok": "/cari?q=a&b=1", "t": "x onclick=y"}
    wok(dok::render("<a href=\"{{u}}\">{{t}}</a><a href='{{ok}}'>", d)?)
    wok(dok::render("<a href=\"{{u}}\">", {"u": "JaVa\tScRiPt:x"})?)
    wok(dok::render("<script>let s = '{{t}}'</script>", d))
    wok(dok::render("<p title={{t}}>", d))
    wok(dok::render("<b onclick=\"f('{{t}}')\">", d))
    wok(dok::render("<textarea>{{t}}</textarea><script>{{{ t }}}</script>", d)?)
}
"#),
    // Fase AMAN-17 (#891): JWT HS256 dipatok — `alg: none` dan rahasia lain ditolak, `exp` diperiksa.
    ("jwt::sign/verify dan alg none", r#"package main
pub fn main() {
    let k = "rahasia-yang-panjangnya-32-byte!"
    let t = jwt::sign({"sub": "ani", "peran": "admin", "exp": 4102444800}, k)?
    wok(t)
    let klaim = jwt::verify(t, k)?
    wok(klaim.sub, klaim.peran, klaim.exp)
    wok(jwt::verify(t, "rahasia-lain-yang-juga-32-byte!!"))
    match jwt::verify(jwt::sign({"exp": 1000}, k)?, k) { Ok(_) => wok("BAHAYA"), Err(e) => wok(str::contains(e, "kedaluwarsa")) }
    wok(jwt::verify("eyJhbGciOiJub25lIn0.eyJhZG1pbiI6dHJ1ZX0.", k))
    wok(jwt::verify("a.b", k))
}
"#),
    // Fase AMAN-16 (#889–#890): `xml::` — DTD ditolak (XXE, ledakan entitas), atribut ganda, penulis tak bisa
    // disisipi; di LLVM juga akses bersarang atas nilai bertag (`doc.atribut.id`, `parse(..)?.atribut.t`).
    ("xml::parse/stringify/escape dan serangan klasiknya", r#"package main
fn teks_semua(n) -> string {
    var hasil = ""
    for _, a in n.anak { hasil += typeof(a) == "string" $ a : teks_semua(a) }
    return hasil
}
pub fn main() {
    let doc = xml::parse("<?xml version='1.0'?><buku id='7' judul=\"Jawa &amp; Rust\"><bab n='1'>Halo <b>dunia</b></bab><![CDATA[<mentah>]]></buku>")?
    wok(doc.nama, doc.atribut.id, doc.atribut.judul, len(doc.anak))
    wok(doc.anak[0].nama, doc.anak[0].atribut.n, teks_semua(doc))
    wok(xml::stringify(doc)?)
    wok(xml::stringify({"nama": "a", "atribut": {"t": "x\"y<z>&\n"}, "anak": ["1 < 2", {"nama": "b"}]})?)
    wok(xml::parse(xml::stringify({"nama": "a", "atribut": {"t": "x\"y\nz"}})?)?.atribut.t == "x\"y\nz")
    wok(xml::escape("<a href=\"x\">&</a>"))
    wok(xml::parse("<!DOCTYPE r [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><r>&x;</r>"))
    wok(xml::parse("<a>\n  <b x='1' x='2'/>\n</a>"))
    wok(xml::parse("<a><b></a>"))
    wok(xml::stringify({"nama": "a onload=alert(1)"}))
    wok(xml::stringify({"nama": "a", "atribut": {"x><script": "1"}}))
    wok(xml::stringify({"nama": "a", "anak": ["\u0001"]}))
}
"#),
    // Fase AMAN-14 (#884–#885): pembanding waktu-tetap lewat jembatan; initializer modul yang membuat lokal.
    ("crypto::compare_digest dan initializer modul berlokal", r#"package main
let KUNCI = env::get("JRG_TIDAK_PERNAH_DISET_XYZ") ?? "bawaan"
let N = match Some(3) { Some(v) => v * 2, None => 0 }
const B = { let a = 2; a * 3 }
var C = if true { let z = 1; z + 1 } else { 0 }
pub fn main() { C += 1
    wok(KUNCI, N, B, C)
    let tanda = crypto::hmac_sha256("kunci", "pesan")
    wok(crypto::compare_digest(tanda, crypto::hmac_sha256("kunci", "pesan")))
    wok(crypto::compare_digest(tanda, crypto::hmac_sha256("kunci", "pesan!")))
    wok(crypto::compare_digest("abc", "abcd"), crypto::compare_digest("", ""))
    wok(crypto::compare_digest([1, 2, 255], [1, 2, 255]), crypto::compare_digest([1, 2], "\u0001\u0002"))
}
"#),
    // Fase AMAN-12 (#879): nama non-ASCII yang sah jadi simbol native seperti nama ASCII.
    ("nama non-ASCII yang sah", r#"package main
fn luas(Δx, Δy) { Δx * Δy }
struct Titik { pub 名前: string, pub café: int }
pub fn main() {
    let имя = "Иван"
    let 日本語 = 3
    let a日b = 4
    let σ_x = 0.5
    let t = Titik { 名前: "x", café: 7 }
    wok(имя, 日本語 + a日b, σ_x, luas(2, 3), t.名前, t.café)
    wok("pаypal", len("café"), "аdmin" == "admin")
}
"#),
    // Fase AMAN-11 (#877): `len(c)` atas channel dulu ditolak LLVM ("tidak punya panjang").
    ("len atas channel", r#"package main
fn isi(c: chan int) -> int { len(c) }
pub fn main() {
    let c = make_chan(int, 4)
    wok(len(c), c.len())
    c <- 1
    c <- 2
    wok(len(c), isi(c), chan::len(c))
    let _ = <-c
    wok(len(c) + 10)
}
"#),
    // Fase AMAN-10 (#875): `kap * ukuran` dulu membungkus jadi 0 dan kiriman menulisi penunjuk kosong (SIGSEGV).
    ("channel berkapasitas raksasa tumbuh bertahap", r#"package main
pub fn main() {
    let c = make_chan(int, 2305843009213693952)
    for i in 0..5 { c <- i }
    wok(<-c, <-c, <-c)
    var i = 5
    while i < 40 { c <- i
        i = i + 1 }
    var s = 0
    for i in 0..37 { s = s + <-c }
    wok(s, chan::len(c))
    let k = make_chan(string, 3)
    k <- "a"
    k <- "b"
    wok(<-k)
    k <- "c"
    k <- "d"
    wok(<-k, <-k, <-k)
}
"#),
    // Fase REGEX-LINEAR (#841): mesin regex lama tidak pernah mundur ke dalam pengulangan.
    ("regex: mundur, malas, escape, kecocokan kosong", r#"package main
pub fn main() {
    wok(re::test("^.*x$", "abx"), re::test("a*a", "aaa"), re::test("^(a|ab)c$", "abc"), re::test("^[\\d]+0$", "100"))
    wok(re::find_all("a+?", "aaa"), re::find("\\bab\\b", "xab ab"))
    wok(re::replace_all("x*", "abc", "-"), re::split("\\s*,\\s*", "a , b,c"), re::test("a\nb", "a\nb"), re::test("a\\nb", "a\nb"))
}
"#),
    // Fase DICT-LITERAL (#839): `dict { .. }` dulu ditolak LLVM ("butuh tipe struct"), dan dict
    // kosong (`dict {}`, `dict::from_pairs([])`) ditolak walau tempatnya menyebut tipenya.
    ("literal dict berfield, sebar, dan dict kosong", r#"package main
fn f(s: string, v: int) -> int { wok(s)
 v }
pub fn main() {
    let d = dict { a: 1, b: 2 }
    wok(d, d["a"], d == {"a": 1, "b": 2})
    let g = dict { b: f("b", 20), a: f("a", 9), ...d }
    wok(g, dict { ...d })
    var e: dict<string, int> = dict {}
    e["k"] = 4
    var h: dict<string, int> = dict::from_pairs([])
    h["z"] = 1
    var m = dict {}
    m["x"] = "teks"
    m["y"] = 2
    wok(e, h, m, len(dict {}))
    let c = dict { n: 1, s: "dua" }
    wok(c, c["s"])
}
"#),
    // Fase REKURSIF-LLVM (#837): tampil, `==` dan salin tipe yang memuat dirinya lewat slice dulu
    // diturunkan sebaris tanpa ujung — `jrgc` sendiri kehabisan stack saat kompilasi.
    ("tipe berulang lewat slice: tampil, sama, salin", r#"package main
struct N { pub v: int, pub anak: []N }
enum E { Daun(int), Cabang([]E) }
fn total(n: N) -> int { var s = n.v
 for _, a in n.anak { s += total(a) }
 s }
pub fn main() {
    let n = N { v: 1, anak: [N { v: 2, anak: [] }, N { v: 3, anak: [N { v: 4, anak: [] }] }] }
    wok(n, total(n))
    var m = n
    m.anak[0].v = 99
    wok(n.anak[0].v, m.anak[0].v, n == n, n == m)
    let e = E::Cabang([E::Daun(1), E::Cabang([E::Daun(2)])])
    let f = e
    wok(e, e == f, [e] == [f], str(n), «${e}»)
}"#),
    ("spec desimal atas nilai bertag", "package main\npub fn main() { let d = {\"a\": 1, \"b\": 2.5, \"c\": \"t\"}\n for _, k in [\"a\", \"b\"] { wok(str::format(\"{:.2}\", d[k])) } }"),
    // Fase POLIMORF: struct berbeda di satu tempat, method-nya dipilih saat jalan menurut tipe isinya —
    // default trait, method berargumen, dan method warisan.
    ("polimorfisme: method atas struct bertag", r#"package main
trait Bentuk {
    fn luas(self) -> float { return 0.0 }
    fn nama(self) -> string { return "bentuk" }
}
struct Lingkaran { r: float }
struct Persegi { s: float }
struct Hewan { pub nama_h: string = "x" }
struct Anjing: Hewan { pub ras: string = "kampung" }
impl Bentuk for Lingkaran {
    fn luas(self) -> float { return 3.0 * self.r * self.r }
    fn nama(self) -> string { return "lingkaran" }
}
impl Bentuk for Persegi {
    fn luas(self) -> float { return self.s * self.s }
}
impl Lingkaran { fn skala(self, k: float) -> float { return self.r * k } }
impl Persegi { fn skala(self, k: float) -> float { return self.s * k } }
impl Hewan { fn sapa(self) -> string { return "halo " + self.nama_h } }
fn cetak(b) { wok("-", b.nama(), b.luas(), b.skala(2.0)) }
pub fn main() {
    let xs = [Lingkaran { r: 1.0 }, Persegi { s: 3.0 }]
    for _, b in xs { cetak(b) }
    for i in xs { wok(xs[i].nama()) }
    let hs = [Anjing { nama_h: "rex" }, Hewan { nama_h: "kucing" }]
    for _, h in hs { wok(h.sapa()) }
}
"#),
    // Fase FUNGSI-JEMBATAN: fungsi JRG diserahkan ke builtin milik `jrgc` dan dipanggil balik.
    ("jembatan: closure ke ptr::update dan dok::num_solve", "package main\npub fn main() { let p = ptr::new(10)\n ptr::update(p, |n: int| n + 1)\n ptr::update(p, |n| n * 3)\n wok(ptr::get(p))\n wok(dok::num_solve(|x: float| x * x - 2.0, 0.0, 2.0)) }"),
    ("bertag: method bawaan teks dan array dipilih saat jalan", "package main\npub fn main() { let d = {\"a\": \"xyz\", \"b\": [3, 1, 2]}\n for _, k in [\"a\", \"b\"] { let v = d[k]\n wok(len(v), v.len(), v.contains(\"y\") || v.contains(1)) }\n let s = d[\"a\"]\n wok(str::len(s), s.upper()) }"),
    // Registry `jawa::` di LLVM milik runtime-nya; lewat jembatan ia dulu menjawab 0 tanpa pesan.
    ("extern C: fungsi sebagai argumen dijawab Err dari lapisan FFI", "package main\nextern \"C\" { fn atexit(f: fn()) -> i32 }\npub fn main() { let f = || 1; wok(atexit(f)) }"),
    ("ternary dan if bercabang dua separuh Result/Option tanpa anotasi", "package main\npub fn main() {\n    let r = 5 > 2 $ Result::Ok(1) : Result::Err(\"y\")\n    let s = 1 > 2 $ Result::Err(\"z\") : Result::Ok(2.5)\n    let o = 1 > 2 $ Option::Some(4) : Option::None\n    let p = 3 > 2 $ Option::None : Option::Some(\"a\")\n    wok(r, s, o, p)\n    match s { Ok(v) => wok(v * 2.0), Err(e) => wok(e + \"!\") }\n    wok(if 2 > 1 { Result::Ok([1, 2]) } else { Result::Err(5) })\n}"),
    ("dict::set dan json::set dengan nilai berjenis lain dari isinya", "package main\npub fn main() {\n    let d = {\"a\": 1}\n    wok(json::set(d, \"b\", \"teks\"), d)\n    let f = dict::set(d, \"c\", [1, 2])\n    wok(f, f[\"a\"], f[\"c\"], dict::set(d, \"z\", 9))\n}"),
    ("d[k] = v dan d.f = v berjenis lain atas dict bertipe", "package main\npub fn main() {\n    var d = {\"a\": 1}\n    d[\"b\"] = \"x\"\n    d.c = 2.5\n    wok(d, d[\"a\"] + 1)\n}"),
    ("menulis field atas nilai titipan jrgc: salinannya, bukan aslinya", "package main\npub fn main() {\n    let d = dok::json_decode(\"{\\\"a\\\": 1}\").unwrap()\n    var e = d\n    e.b = \"dua\"\n    e.a = 3\n    wok(d, e, e.b, d.a)\n}"),
    ("spread dan argumen bernama ke fungsi bernama, flatten datar, replace berpengganti bukan teks", r#"package main
fn tambah(a: int, b: int) -> int { return a + b }
fn sapa(nama: string, salam: string = "halo", tanda: string = "!") -> string { return salam + " " + nama + tanda }
fn n(x: int) -> int { wok("hitung", x); return x }
fn baca() -> []int { return [5, 6] }
pub fn main() {
    let xs = [3, 4]
    wok(tambah(...xs))
    wok(tambah(...baca()))
    wok(tambah(1, ...[2]))
    wok(terap(tambah, [1, 2]))
    var ys: []int = []
    ys = ys + [7]
    ys = ys + [8]
    wok(tambah(...ys))
    wok(sapa(...["ani"]))
    wok(sapa(...["ani", "hai"]))
    wok(sapa("budi", salam: "pagi"))
    wok(sapa("budi", tanda: "?", salam: "malam"))
    wok(sapa(nama: "cici"))
    wok(tambah(b: n(1), a: n(2)))
    wok(arr::flatten([1, 2, 3]), arr::flatten([[1], 2, [3, 4]]), arr::flatten([[1, 2], [3]]))
    wok([1, 2].flatten(), arr::flat_map([1, 2], |x| x * 10), [1, 2].flat_map(|x| [x, x]))
    wok(str::replace("a-b-c", "-", 1), "x.y".replace(".", true), "a.b".replace(".", [1, 2]))
}"#),
    ("goroutine tetap mendapat giliran selama main menunggu proses::", r#"package main
pub fn main() {
    let p = "/tmp/jrg-kor-" + str(rand::int(0, 1000000000))
    spawn { time::sleep_ms(30); fs::write(p, "x"); wok("ditulis") }
    let r = proses::keluaran("sh", ["-c", "for i in $(seq 500); do [ -f \"$1\" ] && break; sleep 0.01; done; [ -f \"$1\" ] && echo ada || echo tidak", "_", p])
    wok(r.unwrap().keluaran.trim())
    fs::delete(p)
}"#),
    ("method atas field nilai bertag", r#"package main
pub fn main() {
    let u = proses::keluaran("echo", ["hai"]).unwrap()
    wok(u.keluaran.trim(), u.keluaran.trim().len())
    let d = dok::json_decode("{\"a\": \" x \", \"b\": [1, 2]}").unwrap()
    wok(d.a.trim(), d.b.len(), dok::json_decode("{\"c\": \"q\"}").unwrap().c.upper())
}"#),
    ("d[k] = v berjenis lain atas var modul dan dict bersarang", r#"package main
var D = {"a": 1}
var E = {"n": 5}
fn isi() { D["b"] = [true] }
fn bayang() { var E = {"z": 1}; E["z"] = 2; wok(E) }
pub fn main() {
    isi()
    wok(D, D["a"])
    E["n"] = E["n"] + 1
    wok(E["n"] * 2)
    bayang()
    var e = {"p": {"q": 1}}
    e["p"]["r"] = "t"
    wok(e["p"]["q"], e["p"]["r"], len(e["p"]))
    for k, v in e["p"] { wok(k, v) }
}"#),
    ("jawa::stats dari registry biner sendiri", "package main\npub fn main() { let a = jawa::alloc(1)\n let b = jawa::array(3, 0)\n wok(jawa::stats().alive_total, jawa::stats())\n jawir::free(a)\n wok(jawa::stats().alive_total, typeof(jawa::stats()))\n jawir::free(b) }"),
    ("struct pengguna bernama Ptr/Task/DokRouter terpisah dari handle pustaka", r#"package main
struct Ptr { pub id: int, pub kind: string }
struct Task { pub id: int }
struct DokRouter { pub id: int }
pub fn main() {
    var p = Ptr { id: 7, kind: "single" }
    p.id = 8
    let asli = jawa::alloc(99)
    wok(p, p.id, typeof(p), jawa::get(asli), typeof(asli))
    jawir::free(asli)
    let t = Task { id: 3 }
    let h = Task::spawn(|| 42)
    wok(t.id, task::join(h))
    let r = DokRouter { id: 5 }
    wok(r.id, typeof(dok::router_new()))
}"#),
    ("var modul array didorong elemen berjenis lain dan penerima method dievaluasi sekali", r#"package main
var A = [1]
var H = 0
fn ubah() { A[0] = 55; return [8] }
fn buat() -> []int { H = H + 1; return [10, 20] }
pub fn main() {
    A = A + ubah()
    wok(A)
    A = A.push(ubah())
    wok(A)
    A = A.concat(ubah())
    wok(A)
    wok(buat().push(30), H)
}"#),
    ("lokal Result berganti jenis muatan Ok/Err jadi nilai bertag", r#"package main
pub fn main() {
    var r = Ok(1)
    r = Ok("s")
    wok(r, r.is_ok(), r.unwrap())
    var s = Ok(1)
    s = Ok(s)
    wok(s)
    match s { Ok(v) => wok(v), Err(e) => wok(e) }
    var e = Err(1)
    e = Err("gagal")
    wok(e, e.is_err(), e.unwrap_or(9))
}"#),
    ("kunci dict bertipe nil, array, tuple, struct, enum, dan dict", r#"package main
struct P { pub x: int }
enum E { A, B(int) }
pub fn main() {
    var d = {"awal": 0}
    d[nil] = 10
    d[[1, 2]] = 20
    d[(3, 4)] = 30
    d[P { x: 5 }] = 40
    d[E::B(6)] = 50
    wok(d[nil], d[[1, 2]], d[(3, 4)], d[P { x: 5 }], d[E::B(6)])
    wok(dict::has(d, [1, 2]), dict::get_or(d, nil, 0))
}"#),
    ("pola literal berjenis lain dan NaN mengikuti aturan ==", r#"package main
fn pecah_atas_bulat(v: int) -> string {
    match v {
        -5.0 => "min5",
        0.0 => "nol",
        2.0 => "dua",
        3 => "tiga",
        _ => "lain",
    }
}
fn bulat_atas_pecah(v: float) -> string {
    match v {
        -5 => "min5",
        0 => "nol",
        2 => "dua",
        2.5 => "setengah",
        _ => "lain",
    }
}
fn bulat_atas_f32(v: f32) -> string {
    match v {
        -5 => "min5",
        2 => "dua",
        _ => "lain",
    }
}
fn kelas(v) -> string {
    match v {
        -5.0 => "min5f",
        0 => "nol",
        2.0 => "dua",
        "a" => "str_a",
        'a' => "rune_a",
        true => "bool_t",
        nil => "nil",
        _ => "lain",
    }
}
fn bertag_campur(v) -> string {
    match v {
        -5 => "min5i",
        0.0 => "nol_f",
        2 => "dua_i",
        97 => "int_97",
        1 => "int_1",
        _ => "lain",
    }
}
fn u8_pola(x: u8) -> string {
    match x {
        -5 => "neg",
        300 => "besar",
        2.0 => "dua",
        5 => "lima",
        _ => "lain",
    }
}
pub fn main() {
    wok(pecah_atas_bulat(-5), pecah_atas_bulat(0), pecah_atas_bulat(2), pecah_atas_bulat(3), pecah_atas_bulat(5))
    wok(bulat_atas_pecah(-5.0), bulat_atas_pecah(-0.0), bulat_atas_pecah(2.0), bulat_atas_pecah(2.5), bulat_atas_pecah(math::NAN))
    wok(bulat_atas_f32(-5.0 as f32), bulat_atas_f32(2.0 as f32), bulat_atas_f32(1.5 as f32))
    wok(kelas(-5), kelas(-5.0), kelas(0.0), kelas(2), kelas(2.0), kelas("a"), kelas('a'), kelas(true), kelas(nil))
    wok(kelas(97), kelas(1), kelas(false), kelas(math::NAN))
    wok(bertag_campur(-5.0), bertag_campur(0), bertag_campur(2.0), bertag_campur('a'), bertag_campur(true), bertag_campur(math::NAN))
    wok(u8_pola(2 as u8), u8_pola(5 as u8), u8_pola(9 as u8))
    let m = (2, "x")
    wok(match m { (2.0, "x") => "ok", _ => "no" })
    let t = (1, 2)
    wok(match t { 2 => "a", _ => "b" })
    let x = 2
    wok(match x { 1.0 | 2.0 | 3.0 => "ya", _ => "tdk" })
    let nan = math::NAN
    wok(match nan { 0 | 0.0 | 2 | 2.0 => "cocok", _ => "tdk" })
}"#),
    // `const` lokal dan fungsi bernama di ekor blok: LLVM dulu membuang `const` lokal (pakai
    // `const` modul yang bernama sama), VM membaca fungsi modul dari ekor blok `for`/`if`/`{ }`.
    ("const lokal: membayangi const modul, cakupan blok, closure, fungsi bersarang, anotasi",
     "package main\nconst KOTA = \"jakarta\"\nconst K = 1\nfn tanpa_anotasi() { const K = 7; K * 2 }\nfn dalam() -> int { fn bantu() -> int { const Q = 3; Q + 1 }  bantu() }\npub fn main() {\n  const KOTA = \"bogor\"\n  wok(KOTA)\n  let n = 1\n  { const n = 2; wok(n) }\n  wok(n)\n  let f = |x| { const T = 10; x + T + K }\n  wok(f(5))\n  const S = \"luar\"\n  let g = || S\n  wok(g(), tanpa_anotasi(), dalam())\n  for i in 0..2 { const L = i * 10; wok(L) }\n  let m = match 2 { 2 => { const Q = \"lengan\"; Q }, _ => \"x\" }\n  const A: float = 2.5\n  wok(m, A + 1.0, K)\n}\n"),
    ("fungsi bernama di blok dipanggil dari ekor blok: blok polos, for, if, if bernilai, lengan match",
     "package main\nfn sapa() -> string { \"modul\" }\npub fn main() {\n  { fn a() -> int { b() + 1 }  fn b() -> int { 40 }  wok(a()) }\n  { fn sapa() -> string { \"blok\" }  wok(sapa()) }\n  for i in 0..1 { fn sapa() -> string { \"for\" } wok(sapa()) }\n  if true { fn sapa() -> string { \"if\" } wok(sapa()) }\n  while true { fn sapa() -> string { \"while\" }  wok(sapa()); break }\n  let v = if true { fn h() -> int { 9 } h() } else { 0 }\n  let m = match 2 { 2 => { fn j() -> string { \"lengan\" } j() }, _ => \"x\" }\n  wok(v, m, sapa())\n}\n"),
    ("fungsi bernama di blok polos sebagai ekor main",
     "package main\nfn sapa() -> string { \"modul\" }\npub fn main() { { fn sapa() -> string { \"blok\" }  wok(sapa()) } }\n"),
    // Pola varian atas nilai yang pasti bukan enum tidak pernah cocok — LLVM dulu menurunkan badannya dan
    // menolak "`n` tidak ditemukan"; `json::` baca atas struct dulu gagal di dalam `<lapis>`.
    ("pola varian atas dict/bulat/teks/array: lengannya dilewati, juga if let, alternatif, @",
     "fn cek(v) { if let Some(n) = v { return n } else { return 0 } }\nfn bagian(x) { match x { Some(a) | Ok(a) => a, n @ Some(_) => 1, _ => 9 } }\npub fn main() {\n  let d = {\"a\": 2}\n  wok(match d { Some(n) => n, _ => -1 })\n  let x = 5\n  wok(match x { Some(n) => n, Ok(k) => k, _ => -2 })\n  wok(match \"t\" { Some(n) => n + \"!\", _ => \"lain\" })\n  wok(match [1] { None => \"kosong\", _ => \"isi\" })\n  wok(cek(\"t\"), cek(3), bagian([1]))\n}\n"),
    ("json::keys/values/has/get atas struct membaca field-nya",
     "struct P { pub z: int, pub a: int, pub m: string = \"s\" }\npub fn main() {\n  let p = P { z: 1, a: 2 }\n  wok(json::keys(p), json::keys({\"b\": 1, \"a\": 2}))\n  wok(json::values(p), json::has(p, \"a\"), json::has(p, \"q\"), json::get(p, \"z\"), json::get(p, \"q\"))\n}\n"),
    // Antrean B butir 4: `let b = a` atas lokal polos berbagi penyangga sampai salah satunya menulis — tiap bentuk
    // tulis (indeks, `+=`, tumbuh, push, pop berbagi, `:=`, rantai, saling tukar) memisahkan dulu.
    ("salin-saat-tulis lokal: tulisan lewat nama mana pun tidak terlihat nama lain", r#"package main
fn ubah(x: []int) -> []int {
    var y = x
    y[0] = 100
    return y
}
pub fn main() {
    var a = [1, 2, 3]
    var b = a
    b[0] = 9
    wok(a, b)
    let c = a
    a += [4]
    wok(a, c)
    var d = c
    d = d + [5]
    wok(c, d)
    e := a
    e[1] = 7
    wok(a, e)
    var f = a
    f = arr::push(f, 6)
    wok(a, f)
    var g = a
    let r = arr::pop(g)
    g = r[0]
    g += [8, 8]
    wok(a, g)
    var h = a
    for i in 0..3 { h[i] = h[i] * 2 }
    wok(a, h)
    wok(ubah(a), a)
    var k = a
    var m = k
    k = [0]
    m[0] = -1
    wok(a, k, m)
    var p = a
    a = p
    p[0] = 55
    wok(a, p)
}
"#),
    ("tangkap: galat saat jalan jadi Err(Galat)", r#"package main
fn dalam(n: int) -> int {
    defer wok("defer dalam jalan")
    let a = [1, 2]
    return a[n]
}
fn bagi(a: int, b: int) -> int { return a / b }
pub fn main() {
    wok(tangkap(|| dalam(1)))
    match tangkap(|| dalam(5)) {
        Ok(v) => wok("tidak mungkin", v),
        Err(g) => wok(g.pesan, str::ends_with(g.berkas, ".jrg"), g.baris, g.kolom),
    }
    match tangkap(|| panik("sengaja")) { Err(g) => wok(g.pesan, g.baris, g.kolom), Ok(_) => wok("?") }
    match tangkap(|| { let d = {"a": 1}
        d["b"] }) { Err(g) => wok(g.baris, g.pesan), Ok(_) => wok("?") }
    match tangkap(|| bagi(1, 0)) { Err(g) => wok(g.baris), Ok(_) => wok("?") }
    var n = 0
    let r = tangkap(|| { n = 5
        panik("x") })
    wok(n, r.is_err())
    match tangkap(|| tangkap(|| panik("dalam"))) { Ok(Err(g)) => wok("bersarang:", g.pesan), _ => wok("?") }
    match tangkap(|| 40 + 2) { Ok(x) => wok(x), Err(_) => wok("?") }
    let p = tangkap(|| assert_eq(1, 2))
    wok(p.is_err(), typeof(p))
}
"#),
    // Antrean B butir 4, langkah 2: lokal bersarang (`[][]int`, dict, tuple) dan literal berisi lokal (`[a, a]`,
    // `(a, 5)`) berbagi penyangga; tulisan lewat nama mana pun memisahkan dulu, sampai ke dalam.
    ("salin-saat-tulis bersarang dan lewat literal", r#"package main
pub fn main() {
    var a = [1, 2, 3]
    let t = [a, a]
    var u = t
    u[0][1] = 99
    wok(a, t, u)
    var t2 = [a, [7]]
    t2[1] += [8]
    t2[0][0] = -1
    wok(a, t2)
    a[2] = 30
    wok(a, t, t2)
    var p = (a, 5)
    p.0[0] = 11
    wok(a, p)
    var m: [][]int = [[1], [2]]
    var n = m
    n[0] += [5]
    m[1][0] = 9
    wok(m, n)
    var d = {"x": [1]}
    var e = d
    e["x"] = [2]
    d["y"] = [3]
    wok(d, e)
    var q = [a]
    q = q + [[4]]
    wok(a, q)
    let r = [a]
    a = [0]
    wok(a, r)
}
"#),
    ("penugasan banyak sasaran: tempat `[..]`/`.f` dicari sesudah semua sisi kanan (AGI-20261120-21)", r#"
struct P { pub x: int, pub y: string }
fn main() {
    var arr = [1, 2]
    var i = 0
    arr[i], arr[i] = { i = 1; 10 }, 20
    wok(arr, i)
    var j = 0
    var b = [0, 0, 0]
    j, b[j] = 2, 7
    wok(b, j)
    var p = P { x: 1, y: "a" }
    var d = {"k": 1}
    p.x, p.y, d["k"] = p.x + 5, "b" + p.y, d["k"] * 3
    wok(p.x, p.y, d)
    var a = [1, 2, 3]
    a[0], a[2] = a[2], a[0]
    wok(a)
}
"#),
    ("JSON dan jembatan atas nilai bersarang 20 ribu tingkat (AGI-20261118-04)", r#"
pub fn main() {
    var a = json::parse("1")
    var i = 0
    while i < 20000 { a = [a]; i = i + 1 }
    wok(len(json::stringify(a)), len(json::pretty(a, 0)), len(dok::json_encode(a)))
    var d = {"x": [1, {"y": "z"}], "k": 2.5}
    wok(json::pretty(d, 2), json::stringify([d, []]))
}
"#),
    ("JSON dan jembatan atas nilai bersarang 8 ribu tingkat di goroutine (AGI-20261118-04)", r#"
pub fn main() {
    let ch = make_chan(int, 1)
    spawn |ch: chan int| {
        var b = json::parse("1")
        var j = 0
        while j < 8000 { b = [b]; j = j + 1 }
        ch <- len(json::stringify(b)) + len(dok::json_encode(b)) + len(dok::escape_html(b))
    }
    wok(<- ch)
}
"#),
    ("fs::ls/fs::walk atas nama berkas berbaris baru (AGI-20261119-29)", r#"
fn main() {
    let d = fs::join(fs::temp_dir(), "jrg_nl_" + str(rand::int(0, 1000000000)))
    fs::mkdir(d + "/sub")
    fs::write(d + "/sub/a\n..", "x")
    fs::write(d + "/sub/b\nx.txt", "y")
    fs::write(d + "/sub/biasa.txt", "z")
    let isi = fs::ls(d + "/sub")
    wok(len(isi), len(fs::walk(d + "/sub")), arr::contains(isi, "a\n.."))
    for _, n in isi { fs::delete(d + "/sub/" + n) }
    fs::rmdir(d + "/sub")
    fs::rmdir(d)
}
"#),
    ("memo jumlah karakter fungsi dibuang saat arena putaran dipulihkan (AGI-20261119-50)", r#"
fn test_utf8_lalu_ascii() {
    var i = 0
    while i < 2 {
        let s = if i == 0 { "a" + "日" } else { "ab" + "cd" }
        wok("utf8_first:", i, "s:", s, "len:", len(s))
        i = i + 1
    }
}

fn test_ascii_lalu_utf8() {
    var j = 0
    while j < 2 {
        let s = if j == 0 { "ab" + "cd" } else { "a" + "日" }
        let n = len(s)
        let c1 = int(s[1])
        let c2 = if n > 2 { int(s[2]) } else { -1 }
        let c3 = if n > 3 { int(s[3]) } else { -1 }
        wok("ascii_first:", j, "s:", s, "len:", n, "c1:", c1, "c2:", c2, "c3:", c3)
        j = j + 1
    }
}
fn main() { test_utf8_lalu_ascii()
 test_ascii_lalu_utf8() }
"#),
    ("indeks hash dict yang lahir di putaran berarena tidak ikut dilepas (AGI-20261119-28)", r#"
fn main() {
    let d = {
        "k0": 0, "k1": 1, "k2": 2, "k3": 3, "k4": 4,
        "k5": 5, "k6": 6, "k7": 7, "k8": 8, "k9": 9
    }
    var sum = 0
    for i in 0..3 {
        if i == 1 {
            let spray = str::repeat("A", 512)
            sum = sum + str::len(spray)
        }
        sum = sum + d["k5"]
    }
    wok("sum:", sum)
}
"#),
    ("for ..= sampai batas atas tipe, indeks rentang sempit, konversi atas struct bertag (AGI-20261119-47)", r#"
struct T { pub a: int }
fn coba(f) { match tangkap(f) { Ok(v) => wok("ok", v), Err(g) => wok("err", g.pesan) } }
fn main() {
    var n = 0
    for i, v in (250 as u8)..=(255 as u8) { n = n + 1 }
    wok(n)
    var m = 0
    for v in 9223372036854775805..=9223372036854775807 { m = m + 1 }
    wok(m)
    var akhir = 0
    for i, v in (-100 as i8)..(100 as i8) { akhir = i }
    wok(akhir, typeof(akhir))
    for i, v in 3..=5 { wok(i, v) }
    let xs = [T { a: 1 }, 5]
    coba(|| int(xs[0]))
    coba(|| float(xs[0]))
}
"#),
    ("i128 MIN / -1, {:.N} atas bulat lebar, geseran tak bertanda yang besar (AGI-20261119-49)", r#"
fn coba(f) { match tangkap(f) { Ok(v) => wok("ok", v), Err(g) => wok("err", g.pesan) } }
fn main() {
    let m: i128 = (-9223372036854775807 as i128) - 1
    let besar: i128 = (9223372036854775807 as i128) * 16
    let n1: i128 = -1 as i128
    coba(|| m / n1)
    coba(|| (3 as u8) ** (4 as u8))
    coba(|| str::format("{:.2}", besar))
    coba(|| str::format("{:.1}", (9223372036854775807 as u64) * 2 + 1))
    coba(|| (8 as u64) >> ((9223372036854775807 as u64) + 1))
    coba(|| (8 as u8) >> (200 as u8))
}
"#),
    ("pola menyebut tipenya, batas rentang di luar jangkauan tipe, any/all berhenti di jawaban pasti (AGI-20261120-01)", r#"
struct A { pub x: int }
struct B { pub x: int }
struct C: A { pub y: int = 0 }
enum EA { Foo(int) }
enum EB { Foo(int) }
fn main() {
    wok(match (A { x: 42 }) { B { x } => "WRONG_B:" + str(x), A { x } => "A:" + str(x) })
    wok(match EA::Foo(77) { EB::Foo(x) => "WRONG_EB:" + str(x), EA::Foo(x) => "EA:" + str(x) })
    wok(match (C { x: 1 }) { A { x } => "induk " + str(x), _ => "bukan" })
    wok(match (250 as u8) { -10..=-1 => "negatif", _ => "lain" })
    wok(match (5 as u8) { 0..=300 => "dalam", _ => "lain" })
    wok(match -5.5 { -10..=-1 => "dalam", _ => "lain" })
    wok(match (-3 as i8) { -5..=-1 => "neg", _ => "lain" })
    wok([1, 0].any(|x: int| (10 / x) > 0), [0, 1].all(|x: int| if x == 0 { false } else { (10 / (x - 1)) > 0 }))
}
"#),
    ("callback HOF menerima salinan, sort u64 tak bertanda, take di atas 64 bit, get_or eager (AGI-20261120-02)", r#"
package main
fn coba(f) { match tangkap(f) { Ok(v) => wok("ok", v), Err(g) => wok("err", g.pesan) } }
var JEJAK = 0
fn cadang() { JEJAK = JEJAK + 1; return 0 }
pub fn main() {
    let rows = [[1, 2, 3]]
    rows.each(|mut r: []int| { r[0] = 999 })
    let rows2 = rows.map(|mut r: []int| { r[1] = 888; return r })
    wok(rows, rows2)
    let dicts = [{"a": 1}, {"a": 2}]
    dicts.each(|mut d| { d["a"] = 777 })
    wok(dicts)
    let besar = (9223372036854775807 as u64) * 2 + 1
    wok(arr::sort([1 as u64, besar, 2 as u64]))
    let jauh = (9223372036854775807 as i128) * 4
    coba(|| arr::take([1, 2, 3], jauh))
    coba(|| arr::take([1, 2, 3], besar))
    wok(arr::get_or([10, 20], 0, cadang()), JEJAK)
}
"#),
    ("hasil closure/fungsi yang menyebut tangkapan atau var modul disalin, dict::remove kunci tak ada menjawab dict baru (AGI-20261120-04)", r#"
package main
var g_dict = {"a": 1}
fn ambil_g(flag) {
    let nol = {"a": 0}
    return if flag { g_dict } else { nol }
}
pub fn main() {
    let cap_d = {"a": 1}
    let cap_s = [1, 2]
    let f1 = || cap_d
    let f_s = || cap_s
    let fg = || g_dict
    var d1 = f1()
    d1["a"] = 111
    var cs = f_s()
    cs[0] = 444
    var gd = fg()
    gd["a"] = 222
    let cap_d2 = {"a": 5}
    let f2 = || { return cap_d2 }
    var d2 = f2()
    d2["a"] = 333
    var g3 = ambil_g(true)
    g3["a"] = 555
    let d5 = {"a": 1}
    var r5 = dict::remove(d5, "tidak")
    r5["a"] = 666
    wok(cap_d, cap_s, g_dict, cap_d2, d5)
    wok(d1, cs, gd, d2, g3, r5)
}
"#),
    ("math::clamp batas terbalik dan NaN, math::sign tak bertanda, str::is_empty atas array, pesan assert_eq eager (AGI-20261120-05)", r#"
package main
var JEJAK = 0
fn pesan() { JEJAK = JEJAK + 1; return "m" }
fn coba(f) { match tangkap(f) { Ok(v) => wok("ok", v), Err(g) => wok("err", g.pesan) } }
pub fn main() {
    coba(|| math::clamp(5, 10, 0))
    coba(|| math::clamp(2.5, 3.0, 1.0))
    coba(|| math::is_nan(math::clamp(math::NAN, 0.0, 1.0)))
    coba(|| math::clamp(-1.0, 0.0, 1.0))
    coba(|| math::clamp(7, 0, 5))
    let besar = (9223372036854775807 as u64) * 2 + 1
    coba(|| math::sign(besar))
    coba(|| math::sign(-7 as i8))
    coba(|| str::is_empty([1, 2]))
    assert_eq(1, 1, pesan())
    wok(JEJAK)
}
"#),
    ("enum program bervarian Ok/Err/Some/None bukan Option/Result (AGI-20261120-09)", r#"
enum Status { Ok, Err(string) }
enum Choice { Some(int), None }
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn main() {
    coba(|| typeof(Status::Err("bad")))
    coba(|| typeof(Choice::Some(42)))
    coba(|| Status::Ok.is_ok())
    coba(|| Status::Ok.unwrap(1, 2, 3))
    coba(|| Status::Ok.map(|x| x))
    coba(|| Choice::Some(42).map(|x| x + 1))
    coba(|| Choice::Some(42).unwrap())
    coba(|| Status::Ok.foo())
}
"#),
    ("struct program bernama Ptr bukan pegangan pustaka lewat jembatan (AGI-20261120-10)", r#"
package main
struct Ptr { pub id: int }
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
pub fn main() {
    let p = ptr::new(5)
    coba(|| ptr::get(Ptr { id: 1 }))
    coba(|| ptr::get(p))
}
"#),
    ("panik milik program tidak menyimpang, kunci literal kembar yang terakhir menang (AGI-20261120-14)", r#"
package main
fn panik(m) { wok("panik saya:", m) }
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
pub fn main() {
    let x = 5
    if typeof(x) == "int" { panik("x") }
    wok("lanjut")
    let a = [10, 20, 30]
    let d = {"a": 1, "a": "hello"}
    wok(d["a"], d)
}
"#),
    ("panik per korutin lewat defer+tangkap, tenggat timeout jenuh, aritas method atas konstruktor (AGI-20261120-08)", r#"
package main
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.baris, g.pesan) } }
fn bersih() {
    coba(|| panik("DALAM"))
}
fn luar() {
    defer bersih()
    panik("LUAR")
}
pub fn main() {
    coba(|| luar())
    let f = Future::new(|| { time::sleep_ms(50); return 42 })
    wok(future::timeout(f, 9223372036854775))
    coba(|| Some(5).unwrap(7))
    coba(|| (if true { Some(5) } else { None }).is_some(1))
}
"#),
    ("i128: rentang, pangkat, literal lebar (fase 7)", r#"
package main
fn f(x: i128) -> i128 { x * x }
pub fn main() {
    let a: i128 = 18446744073709551616
    for i, v in a..(a + 3) { wok(i, v) }
    let b: i128 = 3
    let m: i128 = -2
    wok(b ** 70, b ** 0, m ** 127, (m + 1) ** 7)
    let g: i128 = (9223372036854775807 as i128) * 16
    wok(g ** (1 as i128))
    let c: i128 = 18446744073709551616 * 3 - 1
    let d: uint = 18446744073709551615 - 5
    let e: i32 = 2147483647 + 1 - 5
    wok(f(18446744073709551616 / 2), c, d, e)
}
"#),
    ("i128/i32: sort, ??, to_int, json, literal campur (fase 7c)", r#"
package main
fn f<T>(d: map[string]T) -> string {
    var s = ""
    for k, v in d { s += k + "=" + str(v) + " " }
    return s
}
pub fn main() {
    let xs: []i128 = [18446744073709551616, -3, 7, -170141183460469231731687303715884105728]
    let ys: []i32 = [3, -1, 2]
    let zs: []u8 = [200, 1, 9]
    wok(arr::sort(xs), arr::sort(ys), arr::sort(zs), arr::sort_desc(xs), xs.sort(), arr::max(ys))
    let o: Option<i128> = Some(18446744073709551616)
    let u: Option<uint> = Some(18446744073709551615)
    let p: Option<i32> = None
    wok(o ?? 0, u ?? 0, p ?? -5, o.unwrap() + 1)
    let s = "18446744073709551616"
    let a: i128 = s.to_int()
    let b: i128 = str::to_int("-170141183460469231731687303715884105728")
    wok(a, b)
    let w: uint = 18446744073709551615
    var d: map[string]i128 = dict::new()
    d["a"] = 18446744073709551616
    wok(json::stringify(xs), json::stringify([w]), json::stringify([w, 3]), json::stringify(d))
    wok(json::pretty(xs))
    wok(json::pretty(d, 3))
    wok(f(d), [w, 3], [b, 1, -2])
}
"#),
    ("i128: geser, sort_by, reduce (fase 7c)", r#"
package main
pub fn main() {
    let a: i128 = 1
    wok(a << 100, (a << 127) >> 120, -a >> 1, (a + 2) << 127)
    let b: i128 = -18446744073709551616
    let n = 3
    let k: u8 = 2
    let c: i32 = -8
    let u: uint = 18446744073709551615
    wok(b >> n, b << k, c >> a, c << n, n << a, u >> n, n << k)
    let xs: []i128 = [18446744073709551616, -1, 5]
    wok(arr::sort_by(xs, |p, q| q - p), xs.sort_by(|p, q| p - q), xs.map(|x| x / 2), xs.filter(|x| x > 0))
    wok(arr::reduce(xs, |p, q| p + q, 0), xs.fold(0, |p, q| p + q))
    let ys: []uint = [18446744073709551615, 1]
    wok(arr::reduce(ys, |p, q| p + q, 0))
    let ch: chan i128 = Chan::new(2)
    spawn { ch <- b * 2 }
    let v: i128 = <-ch
    wok(v)
}
"#),
    ("fungsi lewat nilai bertag dipanggil langsung dan sebagai callback (C2)", r#"
package main
fn pakai(h, xs) { return h(xs, |x| x * 10) }
fn m(xs, f) { return arr::map(xs, f) }
fn terap1(g, x) { return g(x) }
fn lewat(h) { return h(|n| n + 1, 41) }
fn d(n) { return n * 2 }
pub fn main() {
    wok(pakai(m, [1, 2]))
    wok(lewat(terap1))
    wok(pakai(m, [1.5, 2.25]))
    wok(m([3, 4], d))
}
"#),
    ("truthiness nilai bertag, bawaan HOF dan `terap` sebagai nilai, var berganti jenis di closure (fase 9)", r#"
package main
fn f(x) { if x { return "y" } return "n" }
fn pakai(h, xs) { return h(xs, |x| x * 10) }
fn tambah(a, b) { return a + b }
fn g(h, v) { return h(...v) }
pub fn main() {
    for _, v in [1, "x", 0, "", 0.0, nil, [1]] { wok(f(v), v && true) }
    wok(pakai(arr::map, [1, 2]), pakai(arr::filter, [1, 0, 2]))
    let c = arr::count
    wok(c([1, 2, 3], |x| x > 1))
    let t = terap
    wok(t(tambah, [1, 1]), terap(|x| x * 3, [7]), g(tambah, [2, 3]))
    var b = [1, 2, 3]
    let r = tangkap(|| { b = b.reverse()[99] })
    var e = [1, 2, 3]
    e = e.reverse()[0]
    var m = [[1], [1]]
    m[1] = m[1].push([5])
    wok(b, e, m, r.is_err())
}
"#),
    ("anotasi yang diisi golongan lain jadi bertag: parameter dan field struct (fase 9)", r#"
package main
struct P { pub xs: []int, pub s: string }
fn cek(b: bool) -> string { return b $ "T" : "F" }
fn tiga(k: []bool) { return len(k) }
pub fn main() {
    var n: f64 = math::NAN
    wok(cek(true), cek(0), cek(-1), cek(0.0), cek(n), cek(""), cek("0"))
    wok(tiga([1, 2, 3]), tiga([true]))
    var p = P { xs: [1], s: "a" }
    p.s = p.s + 5
    p.xs = p.xs + [1.5] + [2]
    wok(p, typeof(p.xs[1]))
}
"#),
    ("literal struct yang mengisi field beranotasi dengan golongan lain (fase 9)", r#"
package main
struct T { pub a: int, pub b: string, pub c: []int }
fn buat(x) { return T { a: x, b: "b", c: [1] } }
fn ubah(t: T) -> T { return T { a: t.a, b: 5, c: ["x"] } }
pub fn main() {
    let u = ubah(buat(1))
    wok(u, typeof(u.b), u.c[0] + "y")
    wok([T { a: true, b: "q", c: [] }][0].a)
}
"#),
    ("sebar membawa field berjenis lain dari sasarannya (fase 9, dulu BELUM_DIDUKUNG_LLVM)", r#"
package main
struct A { pub x: int, pub y: string }
struct B { pub x: int, pub y: int }
pub fn main() {
    let b = B { x: 1, y: 2 }
    let a = A { x: 5, ...b }
    wok(a.y)
    wok(typeof(a.y))
}
"#),
    ("cast ke pointer mentah: alamat, `nil` untuk nol, tampil, typeof, ==, field (fase 9)", r#"
package main
struct K { pub p: *const int, n: int }
fn alamat(n: int) { return n as *const int }
pub fn main() {
    wok(5 as *const int, 0 as *mut int, typeof(5 as raw<int>), 18446744073709551615 as *const int)
    let p = 255 as *const int
    let q = alamat(255)
    let z = alamat(0)
    wok(p, q, z, typeof(q), typeof(z))
    wok(p == q, p == 5 as *const int, p == 1, z == nil, q != p)
    wok(p as int, q as int + 1, p as u16, [p, 16 as *mut u8], str(p), «${p}»)
    if q { wok("q truthy") }
    if z { wok("z?") } else { wok("z falsy") }
    wok(K { p: 8 as *const int, n: 1 })
}
"#),
    ("sebar dari parameter: field default basis berjenis lain jadi bertag di sasaran (fase 9)", r#"
package main
struct A { pub x: int, pub y: string }
struct B { pub x: int, pub y: int = 9 }
struct C { pub y: float }
fn buat(b: B) -> A { return A { x: 5, ...b } }
fn buat2(c: C) = A { x: 7, ...c }
pub fn main() {
    let a = buat(B { x: 1 })
    wok(a.y, typeof(a.y))
    let c = buat2(C { y: 1.5 })
    wok(c.y, typeof(c.y), A { x: 1, y: "s" }.y)
}
"#),
    ("cast nilai bertag ke pointer mentah dipilih dari tagnya (fase 9)", r#"
package main
pub fn main() {
    let xs = [0, 4096, nil, 5 as *const int]
    for _, x in xs {
        let p = x as *const int
        wok(p, typeof(p), p == nil)
    }
}
"#),
    ("sebar dict berjenis lain ke field struct (fase 9, dulu BELUM_DIDUKUNG_LLVM)", r#"
package main
struct P { pub a: int, pub b: int = 2 }
pub fn main() {
    let d = {"a": "x"}
    wok(P { ...d })
    let e = {"a": 1, "b": "t"}
    let q = P { ...e }
    wok(q, typeof(q.b))
}
"#),
    ("dict campur: kunci yang ditimpa jenis lain dibaca lewat indeks, field dan variabel (fase 9, dulu BELUM_DIDUKUNG_LLVM)", r#"
package main
pub fn main() {
    var d = {"a": 1, "b": "teks"}
    d["a"] = "rahasia"
    wok(d["a"], d.b)
    var g = {"a": "hello", "b": 1}
    g.a = [65, 66]
    wok(g.a, g["b"] + 1)
    var e = {"a": 1, "b": "x"}
    let k = "b"
    e[k] = 3
    e = dict::set(e, "a", 2.5)
    wok(e, e["b"], e.a)
    var h = {"a": 1, "b": "teks"}
    h["a"] = 5
    let n: int = h["a"]
    wok(n + 1, h)
}
"#),
    ("`Ok`/`Err` di luar posisi kembali fungsi tanpa anotasi", r#"
package main
fn a() {
    let x = Ok(1)
    wok(x, Result::unwrap(Result::Ok(2)), Ok(3).unwrap())
}
fn b() {
    let x = Ok(1)
    wok(x.is_ok())
    return
}
fn c() {
    wok(Ok(1))
}
fn d(n) {
    if n > 0 {
        let t = Ok(9)
        wok(t)
        Ok(n)
    } else { Err("neg") }
}
fn e(xs) {
    wok(xs.map(|x| Ok(x)))
}
pub fn main() {
    a()
    b()
    c()
    wok(d(1), d(-1))
    e([1, 2])
}
"#),
    ("bulat lebar sebagai indeks/jumlah dijenuhkan (fase 8b)", r#"
package main
pub fn main() {
    let x: i128 = 18446744073709551616
    let n: i128 = -18446744073709551616
    let u: uint = 18446744073709551615
    wok(arr::get([1, 2, 3], x), arr::get([1, 2, 3], n), arr::get_or([1, 2, 3], u, 9), [1, 2, 3].get(x))
    wok(arr::chunks([1, 2, 3], x), arr::windows([1, 2, 3], u), arr::take([1, 2, 3], x), arr::drop([1, 2, 3], x))
    wok(arr::skip([1, 2, 3], u), arr::sample([1, 2, 3], x).len(), str::substr("abcdef", 2, x), "abcdef".substr(1, u))
    let b = (9223372036854775807 as u64) * 2 + 1
    wok(math::gcd(x, 6), math::lcm(x, 6), math::gcd(n, x), math::gcd(b, 3), math::lcm(u, 0), typeof(math::gcd(x, 6)))
    let e: []int = []
    wok(arr::rotate([1, 2, 3], x), arr::rotate([1, 2, 3, 4], n), [1, 2, 3].rotate(u), arr::rotate(e, x))
    wok(math::clamp(x, 0, 10), math::clamp(n, -5, 5), math::clamp(u, -5, u), math::clamp(3, n, x))
}
"#),
    ("bulat lebar di nilai bertag (fase 7c)", r#"
package main
pub fn main() {
    let a: i128 = 18446744073709551616
    let u: u64 = 18446744073709551615
    let xs = [a, "x", 5]
    wok(xs, [u, 1.5], typeof(xs[0]), [-a, true])
    let b: i128 = xs[0]
    let c: i128 = xs[2]
    let w: uint = [u, "y"][0]
    wok(b + c, b * 2, w - 1)
    wok(xs[0] + 1, xs[0] * xs[2], xs[0] - xs[0], xs[0] > xs[2], xs[2] < xs[0], xs[0] == a, [a, "x"] == [a, "x"], [a, "x"] == [a + 1, "x"])
    var d = dict::new()
    d["a"] = a
    d["b"] = "t"
    let v: i128 = d["a"]
    wok(d, v - 1, str(xs[0]), «${xs[0]}»)
    wok(json::stringify(xs), json::stringify([u, 3]))
    wok(json::pretty(d))
    let c2 = Chan::new(2)
    spawn { c2 <- a * 2 }
    let r: i128 = <-c2
    wok(r)
    let f = Future::new(|| a * 3)
    let g: i128 = future::await(f)
    wok(g, [5 as i128, "kecil"], typeof([5 as i128, "k"][0]))
    wok(xs[0] + 1.5, 0.5 * xs[0], xs[0] < 2.5, xs[0] > 1.0e19, xs[2] + 0.5)
    let fl = 18446744073709551616.0
    wok(xs[0] == fl, fl == xs[0], xs[0] == 1.5, xs[0] != fl, [a, "x"] == [fl, "x"], xs[0] == 0.0 / 0.0)
}
"#),
    ("contains dan index_of beda tanda (fase 6b)", r#"
package main
pub fn main() {
    let xs: []uint = [18446744073709551615, 5]
    let n = -1
    let m = 5
    wok(arr::contains(xs, n), arr::contains(xs, m), arr::index_of(xs, n), arr::index_of(xs, m), xs.contains(n))
    let ys = [-1, 5]
    let b: uint = 18446744073709551615
    wok(arr::contains(ys, b), arr::index_of(ys, b))
}
"#),
    ("json atas bulat selain int (fase 6b)", r#"
package main
pub fn main() {
    let a: uint = 18446744073709551615
    let b: i128 = -170141183460469231731687303715884105728
    let x: i32 = -4
    wok(json::stringify(a), json::stringify(b), json::pretty(x))
    let xs: []i32 = [1, 2]
    let ys: []uint = [3, 9223372036854775807]
    var e: map[string]i32 = dict::new()
    e["a"] = 3
    let d: map[string]uint = dict::new()
    wok(json::stringify(xs), json::stringify(ys), json::stringify(e), json::pretty(e), json::stringify(d))
}
"#),
    ("larik uint dibanding larik int (fase 6b)", r#"
package main
pub fn main() {
    let a: uint = 18446744073709551615
    let b: uint = 5
    let n = -1
    let m = 5
    let xs: []uint = [b, a]
    let ys = [5, n]
    wok(xs == ys, xs > ys, [b] == [5], xs != [b, a], [b] == [n], [b] == [m], [b] < [m])
}
"#),
    ("uint dipangkat dan literal lebar di cast (fase 6b)", r#"
package main
pub fn main() {
    let a: uint = 2
    let b: uint = 3
    let n = 40
    wok(a ** 63, b ** n, a ** 0, (0 as uint) ** 5, (1 as uint) ** 9)
    var x: uint = 7
    x = x ** 2
    wok(x, 18446744073709551615 as uint, 9223372036854775808 as u64, (18446744073709551615 as uint) ** 1)
    wok(170141183460469231731687303715884105727 as i128)
}
"#),
    ("uint dibanding literal negatif (fase 6a)", r#"
package main
pub fn main() {
    let a: uint = 5
    let b: uint = 18446744073709551615
    wok(a > -1, a == -1, -1 < a, b > -9223372036854775808, b != -1)
    let n = -1
    wok(math::min(b, n), math::max(n, b), math::min(a, 7), b == n, b > n)
}
"#),
    ("future::timeout bertenggat raksasa tidak membungkus (AGI-20261203-11)", r#"
package main
pub fn main() {
    let f = Future::new(|| 7)
    wok(future::timeout(f, 9223372036854776))
    let g = Future::new(|| { time::sleep_ms(20); return 8 })
    wok(future::timeout(g, 9223372036854775807))
}
"#),
    ("for atas batas bertipe beda, slice yang ditulis badannya, indeks var modul bertag (AGI-20261120-13)", r#"
package main
var g = 0
pub fn main() {
    var cnt = 0
    for i in (0 as u8)..(300 as i64) { cnt += 1 }
    wok("cnt", cnt)
    var xs: []int = [10, 20, 30]
    var seen = []
    for i, v in xs {
        if i == 0 { xs[1] = 999 }
        seen = arr::push(seen, v)
    }
    wok(seen, xs)
    g = [1, "x"]
    g[0] = 99
    wok(g)
}
"#),
    ("== atas titipan jrgc membandingkan isi, () tidak punya urutan (AGI-20261120-20)", r#"
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn main() {
    wok(dok::json_decode("{\"x\": 1}").unwrap() == dok::json_decode("{\"x\": 1}").unwrap())
    wok(dok::json_decode("{\"x\": 1}").unwrap() == dok::json_decode("{\"x\": 2}").unwrap())
    wok(wokwok::array([1, 2]) == wokwok::array([1, 2]))
    coba(|| ((), 1) < ((), 2))
}
"#),
    ("argumen dievaluasi sekali dan urut tulis, expect berpesan bukan teks (AGI-20261120-07)", r#"
package main
var N = 0
fn tick(s, v) { N = N + 1; wok("tick", s, N); return v }
struct S { pub a: int }
impl S { pub fn make(x) { return S { a: x } } }
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
pub fn main() {
    let s = S::make(tick("static", 7))
    wok(s.a, N)
    let o: Option<int> = None
    coba(|| o.expect(123))
    let r: Result<int, string> = Err("boom")
    coba(|| r.expect(456))
    kedua()
}
fn free_mix(a: int, b) { return a + b }
impl S { pub fn mix(self, a: int, b) { return a + b + self.a } }
fn kedua() {
    wok(free_mix(tick("free_1", 1), tick("free_2", 2)))
    let s = S { a: 0 }
    wok(s.mix(tick("meth_1", 10), tick("meth_2", 20)))
}
"#),
    ("nama fungsi yang dibayangi closure lokal tidak dianggap murni (AGI-20261120-23)", r#"
package main
var g = [10, 20]
fn murni() { return [30] }
pub fn main() {
    let murni = || { g[0] = 99
        return [30] }
    let h = g + murni()
    wok(h, g)
}
"#),
    ("sebar array atas nilai bertag (AGI-20261120-23)", r#"
fn main() {
 var x = 0
 x = [1, "a"]
 wok([0, ...x, 30])
}
"#),
    ("method leluhur menang atas default trait, pengumpul method dikemas (AGI-20261120-22)", r#"
struct Induk { pub a: int = 1 }
impl Induk { pub fn sapa(self) -> string { return "dari Induk" } }
trait Sapa { fn sapa(self) -> string { return "dari trait Sapa" } }
struct Anak : Induk { pub b: int = 2 }
impl Sapa for Anak {}
struct H { pub a: int }
impl H { pub fn jumlah(self, xs...) -> int { return self.a + len(xs) } }
fn main() {
    wok(Anak {}.sapa())
    let h = H { a: 10 }
    wok(h.jumlah([10, 20, 30]), h.jumlah(), h.jumlah(1, 2, 3))
}
"#),
    ("str::sub/substring/slice atas nilai bertag (AGI-20261120-24)", r#"
fn main() {
 var x = 0
 x = "halo dunia"
 wok(str::sub(x, 0, 4), str::substring(x, 5), str::slice(x, 1, 3))
}
"#),
    ("lapis: rotate negatif, sleep_ms NaN, tahun negatif, rand::int rentang lebar (AGI-20261119-43)", r#"
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn main() {
 coba(|| arr::rotate_left([1, 2, 3], -1))
 coba(|| arr::rotate_right([1, 2, 3], -1))
 coba(|| time::sleep_ms(0.0 / 0.0))
 coba(|| time::format(-62167219200000 - 86400000, "%Y-%m-%d"))
 let r = rand::int(0, 9223372036854775807)
 let s = rand::int(-5000000000000000000, 5000000000000000000)
 wok(r >= 0, s >= -5000000000000000000 && s <= 5000000000000000000)
}
"#),
    ("is_numeric satu definisi, sort satu NaN, jangkauan cap waktu (AGI-20261119-51)", r#"
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn main() {
    wok(" ".is_numeric(), "1.2.3".is_numeric(), "-".is_numeric(), "-3.5".is_numeric(), " 42 ".is_numeric())
    wok(str::is_numeric(" "), str::is_numeric("1.2.3"), str::is_numeric("-"))
    wok(arr::sort([0.0 / 0.0]))
    coba(|| time::year(9000000000000000))
    coba(|| time::format(9000000000000000, "%Y"))
    coba(|| time::hour(-9000000000000000))
    wok(time::hour(3600000), time::year(8640000000000000))
}
"#),
    ("select: penugasan menulis variabel luar, satu case bertemu select lain, kanal tertutup (AGI-20261119-52)", r#"
fn tugas() {
    let ch = Chan::new(1)
    ch <- 99
    var x = 0
    select {
        case x = <-ch: { wok("di dalam", x) }
    }
    wok(x)
    let d = Chan::new(1)
    d <- "teks"
    var s = "awal"
    var n = 0
    for i in 0..3 {
        select {
            case s = <-d: { n += 1 }
            default: { n += 10 }
        }
    }
    wok(s, n)
}

fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn a() { let ch = Chan::new(1); ch.close(); select { case v := <-ch: { return v } } }
fn b() { let ch = Chan::new(1); ch.close(); let v = <-ch; return v }
fn c() { let ch = Chan::new(1); ch.close(); select { case ch <- 1: { return 1 } } }
fn d() { let ch = Chan::new(1); ch.close(); ch <- 1; return 1 }
fn tutup() { coba(a); coba(b); coba(c); coba(d) }

fn main() {
    tugas()
    tutup()
    let ch = Chan::new(0)
    let selesai = Chan::new(0)
    spawn {
        select { case ch <- 42: {} }
        selesai <- "kirim lewat select"
    }
    select { case v := <-ch: { wok("terima", v) } }
    wok(<-selesai)
    let a = Chan::new(0)
    let b = Chan::new(0)
    spawn { b <- 7 }
    for i in 0..1 {
        select {
            case v := <-a: { wok("a", v) }
            case w := <-b: { wok("b", w) }
        }
    }
}
"#),
    ("ptr::update ulang dari aktor yang sama ditolak, update serentak sah (AGI-20261120-17)", r#"
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn sibuk() {
    let p = ptr::new(1)
    coba(|| ptr::update(p, |x| ptr::get(p)))
    coba(|| ptr::update(p, |x| ptr::update(p, |y| y + 1)))
    coba(|| ptr::update(p, |x| x + 10))
    wok(ptr::get(p))
}

fn main() {
    sibuk()
    let p = ptr::new(0)
    let selesai = Chan::new(4)
    for i in 0..4 { spawn { for j in 0..50 { ptr::update(p, |x| x + 1) }; selesai <- true } }
    for i in 0..4 { <-selesai }
    wok(ptr::get(p))
}
"#),
    ("tangkap memegang kunci pemanggil (AGI-20261119-13)", r#"
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn main() {
    let m = Mutex::new()
    m.lock()
    coba(|| m.lock())
    m.unlock()
    coba(|| { m.lock(); return 42 })
    m.unlock()
    wok("lepas di luar berhasil")
    coba(|| m.unlock())
}
"#),
    ("await/join/timeout serentak atas tugas yang sama: satu dapat, yang lain gagal sudah diambil (AGI-20261119-38)", r#"
fn ganda() {
    let f = Future::new(|| { time::sleep_ms(30); return 42 })
    let done = Chan::new(2)
    go { let r = tangkap(|| future::await(f)); done.send(r.is_ok()) }
    go { let r = tangkap(|| future::await(f)); done.send(r.is_ok()) }
    let a = done.recv()
    let b = done.recv()
    wok(a != b)
    let t = Task::spawn(|| { time::sleep_ms(30); return 7 })
    go { let r = tangkap(|| task::join(t)); done.send(r.is_ok()) }
    go { let r = tangkap(|| task::join(t)); done.send(r.is_ok()) }
    let c = done.recv()
    let d = done.recv()
    wok(c != d)
}

fn main() {
    ganda()
    let f = Future::new(|| { time::sleep_ms(30); return 42 })
    let done = Chan::new(2)
    go { let r = tangkap(|| future::await(f)); done.send("await " + str(r.is_ok())) }
    go { let r = tangkap(|| future::timeout(f, 2000)); done.send("timeout " + str(r.is_ok())) }
    let a = done.recv()
    let b = done.recv()
    wok(a != b)
}
"#),
    ("future::race atas tugas yang sudah diambil dan array kosong, Chan::new negatif (AGI-20261119-12)", r#"
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn main() {
    let f = Future::new(|| 1)
    wok(future::await(f))
    coba(|| future::race([f]))
    coba(|| future::race([]))
    coba(|| Chan::new(-5))
}
"#),
    ("defer di let/penugasan/return/larik, defer atas closure var modul, salin nilai bertag bersarang dalam (AGI-20261119-15)", r#"
package main
var cb = || wok("awal")
fn pakai() {
    defer cb()
    cb = || wok("akhir")
    wok("badan")
}
fn nilai() -> int {
    let x = { defer wok("tunda di let"); 42 }
    var y = 0
    y = { defer wok("tunda di penugasan"); 7 }
    return x + y + { defer wok("tunda di return"); 1 }
}
fn dalam() {
    var x = json::parse("[1]")
    var i = 0
    while i < 100000 { x = [x]; i = i + 1 }
    var y = x
    wok("salin dalam", len(y))
}
pub fn main() {
    dalam()
    pakai()
    wok(nilai())
    wok([1, { defer wok("tunda di larik"); 2 }])
}
"#),
    ("kanvas: sudut raksasa, garis/segitiga/lingkaran/grid raksasa tidak panik atau macet, clip jenuh (AGI-20261119-09)", r#"
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok"), Result::Err(g) => wok("err", g.pesan) } }
fn main() {
    let c = Canvas::new(4, 4, "uji")
    coba(|| c.draw_arc(2.0, 2.0, 2.0, 0.0, 1e30, 0xFFFFFF))
    coba(|| c.draw_arc(2.0, 2.0, 2.0, 0.0, 1e40, 0xFFFFFF))
    coba(|| c.line_aa(16777216.0, 0.0, 16777220.0, 0.0, 0xFFFFFF))
    coba(|| c.draw_line(0, 0, -2147483648, 1, 0xFFFFFF))
    coba(|| c.clip(2, 2, 2147483647, 2147483647))
    c.draw_pixel(3, 3, 0xFF0000)
    wok(c.get_pixel(3, 3))
    c.clip_reset()
    coba(|| c.fill_triangle(0, -2147483648, 2, 0, 4, 2147483647, 0xFFFFFF))
    coba(|| c.fill_circle(0, 0, 2000000000, 0x00FF00))
    coba(|| c.draw_circle(0, 0, 2000000000, 0x00FF00))
    coba(|| c.draw_grid(100000000, 1, 100, 1, 0xFFFFFF))
    coba(|| c.draw_grid(-3, -3, 0, 0, 0xFFFFFF))
    wok(c.get_pixel(1, 1))
}
"#),
    ("kanvas native tanpa jembatan: ukuran, warna, MousePos, update, kalimat argumen, blit, ekspor, tampilan pegangan", r#"
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn main() {
    let c = Canvas::new(8, 6, "Uji Kanvas")
    wok(c.width(), c.height(), c.is_open(), c.frame())
    wok(typeof(c))
    wok(c)
    c.clear(0x102030)
    c.fill_rect(1, 1, 3, 2, Warna { r: 200, g: 10, b: 30 })
    wok(c.get_pixel(2, 2))
    wok(canvas::get_pixel(c, 0, 0))
    c.draw_line(0, 5, 7, 0, 0xFFFFFF)
    c.fill_poly([[0, 0], [4, 0], [2, 3]], 0x80FF00FF)
    c.line_aa(0.5, 0.5, 7.5, 5.5, 0x40FFFF00)
    wok(c.get_pixel(2, 1), c.get_pixel(5, 3))
    wok(c.update(), c.frame())
    wok(c.key_pressed("space"), c.key_held("Left"))
    wok(c.get_mouse_pos())
    wok(c.jumlah_sentuhan(), canvas::nama_tombol("esc"))
    coba(|| c.key_pressed("Spase"))
    coba(|| c.fill_rect(0, 0, 1, 1, "merah"))
    coba(|| c.fill_rect(0, 0, 1, 1, Warna { r: 300, g: 0, b: 0 }))
    coba(|| c.draw_rect(0, 0, 1, 1e40, 0xFFFFFF))
    coba(|| c.pop())
    coba(|| c.sentuhan(0))
    coba(|| c.fill_poly([[0, 0], [1]], 0xFFFFFF))
    coba(|| c.get_mouse_button(5))
    coba(|| c.draw_text_scaled(0, 0, "a", 0, 0xFFFFFF))
    coba(|| Canvas::new(0, 2))
    coba(|| Canvas::new(2, 2, "x", "layar"))
    coba(|| c.save_png("/tidak/ada/x.png"))
    coba(|| c.save_png(""))
    let d = Canvas::new(2, 2)
    d.clear(0x00FF00)
    c.blit(d, 5, 3)
    wok(c.get_pixel(6, 4))
    c.blit(c, 0, 0)
    c.draw_text(0, 0, [1, 2], 0xFFFFFF)
    wok(c.save_ppm("/dev/null"), c.save_bmp("/dev/null"))
    let campur = [c, 5]
    wok(typeof(campur[0]))
    c.set_title(42)
    wok(c)
    c.close()
    wok(c.is_open(), c.update())
}
"#),
    ("fn bersarang terlihat dari closure dan go, indeks penugasan dihitung kiri ke kanan (AGI-20261120-03)", r#"
package main
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
var hitung = 0
fn berikut() -> int { hitung += 1; return hitung - 1 }
fn bersarang() {
    fn kali2(x) { return x * 2 }
    coba(|| kali2(21))
    wok(arr::map([1, 2, 3], |x| kali2(x)))
    let ch = Chan::new(1)
    go { ch <- kali2(7) }
    wok(<-ch)
}
pub fn main() {
    bersarang()
    var grid = [[0, 0], [0, 0]]
    grid[berikut()][berikut()] = 9
    wok(grid)
}
"#),
    ("dua select banyak case berhadapan di kanal tanpa penyangga bertemu lewat tawaran (AGI-20261119-52)", r#"
fn main() {
    let data = Chan::new(0)
    let quit = Chan::new(0)
    let selesai = Chan::new(0)
    spawn {
        var n = 0
        var jalan = true
        while jalan {
            select {
                case data <- n: { n += 1 }
                case <-quit: { jalan = false }
            }
        }
        selesai <- n
    }
    var jumlah = 0
    for i in 0..50 {
        select {
            case v := <-data: { jumlah += v }
            case <-selesai: { wok("tidak boleh") }
        }
    }
    quit <- true
    wok(jumlah, <-selesai)
}
"#),
    ("urutan atas tipe tanpa urutan gagal saat jalan dengan kalimat acuan; tuple yang putus sebelumnya menjawab", r#"
struct P { x: int }
enum E { A, B }
fn pesan(r: Result<bool, Galat>) -> string {
    match r { Ok(v) => str(v), Err(g) => g.pesan }
}
fn main() {
    wok("awal")
    let e: []Option<int> = []
    wok(e < e)
    wok(pesan(tangkap(|| Some(1) < Some(2))))
    wok(pesan(tangkap(|| [E::A] < [E::B])))
    wok(pesan(tangkap(|| P { x: 1 } < P { x: 2 })))
    wok(pesan(tangkap(|| (0, Some(2)) < (1, Some(3)))))
    wok(pesan(tangkap(|| (1, Some(2)) >= (1, Some(3)))))
}
"#),
    ("method Option atas None telanjang dengan closure berisi Option<int> (adaptor fungsi mengotakkan isinya)", r#"
fn main() {
  wok(None.or_else(|| Some(9)))
  wok(Some(2).or_else(|| Some(9)))
  let o = None
  wok(o.or_else(|| Some("x")))
  wok(None.map(|x| x + 1))
  wok(None.and_then(|x| Some(x * 2)))
  wok(Some(4).and_then(|x| Some(x * 2)))
  wok(None.unwrap_or_else(|| 7))
}
"#),
    ("var struct/enum/Option tanpa nilai awal yang terbukti diisi sebelum disebut (semua cabang if/else, lalu closure)", r#"
struct D { pub x: int }
enum Warna { Merah, Hijau }
fn main() {
  var d: D
  var w: Warna
  var o: Option<string>
  let n = len("abc")
  if n > 5 {
    d = D { x: 1 }
    w = Warna::Merah
  } else if n > 2 {
    d = D { x: 2 }
    w = Warna::Hijau
  } else {
    d = D { x: 3 }
    w = Warna::Merah
  }
  o = Some("z")
  let f = || d.x * 10
  wok(f(), w, o)
  d = D { x: 7 }
  wok(d.x)
}
"#),
    ("crypto:: sidik dan pengodean di lapis (tanpa jembatan): sha256/sha1/md5/crc32/hex/base64 atas teks dan array byte", r#"
fn main() {
  var s = ""
  for n in 0..200 {
    if n < 5 || (n > 50 && n < 70) || (n > 110 && n < 130) || n % 37 == 0 {
      wok(n, crypto::sha256(s), crypto::sha1(s), crypto::md5(s), crypto::crc32(s), crypto::hex_encode(s), crypto::base64_encode(s))
    }
    s = s + str(rune(97 + n % 26))
    if n % 9 == 0 { s = s + "é" }
  }
  var b: []int = []
  for n in 0..130 {
    b = arr::push(b, (n * 37) % 256)
    if n % 13 == 0 { wok(crypto::sha256(b), crypto::sha1(b), crypto::md5(b), crypto::crc32(b), crypto::base64_encode(b)) }
  }
  wok(crypto::md5(""), crypto::sha1("abc"), crypto::sha256([]))
}
"#),
    ("range_inclusive di ujung 64 bit, len dict campur, list dan literal array atas tuple campur (AGI-20261120-05)", r#"
fn main() {
  wok(range_inclusive(9223372036854775807, 9223372036854775807))
  wok(range_inclusive(-9223372036854775807 - 1, -9223372036854775807 - 1))
  wok(range_inclusive(9223372036854775805, 9223372036854775807), range_inclusive(3, 1))
  let t = (1, "a", 2.5)
  let l = list(t)
  wok(l, typeof(l), len(l), l[1])
  wok(list((3, 4)), [t[0], t[1], t[2]], [t[2], t[0]])
  var d = {"a": 1}
  d["b"] = "x"
  wok(len(d))
}
"#),
    ("re:: di lapis (mesin Pike yang sama di runtime, tanpa jembatan): hasil, offset byte, kalimat gagal", r#"
fn kedua() {
    let r = re::compile("[0-9]+")
    wok(re::find_all(r, "a1 b22 漢333 é4"))
    wok(re::split(r, "x1y22z"), re::split("", "ab"), re::split(",", ""))
    wok(re::replace_all(r, "a1b22", "<$0>"), re::replace_all("", "漢é", "-"))
    var t = ""
    for i in 0..2000 { t = t + "é1" }
    wok(len(re::find_all(r, t)), len(re::replace_all(r, t, "")))
    let g = tangkap(|| re::replace_all("", str::repeat("a", 1000), str::repeat("x", 300000))).map_err(|e| e.pesan)
    wok(g)
    wok(tangkap(|| re::test(r, 5)).map_err(|e| e.pesan))
    wok(tangkap(|| re::compile(5)).map_err(|e| e.pesan))
    wok(tangkap(|| re::replace(r, "a", 5)).map_err(|e| e.pesan))
    wok(tangkap(|| re::match_str(r, "a")).map_err(|e| e.pesan))
    let d = {"pattern": "b"}
    wok(tangkap(|| re::test(d, "abc")).map_err(|e| e.pesan))
}

fn main() {
    kedua()
    let r = re::compile("a(b+)")
    wok(r, typeof(r))
    wok(re::test(r, "xabbb"), re::test("^é+$", "éé"))
    wok(re::find(r, "zzabbc"), re::find("q", "abc"))
    wok(re::find_all("a*", "baaac"))
    wok(re::find_all("é", "aéé"))
    wok(re::replace("a", "banana", "o"), re::replace_all("a", "banana", "o"), re::replace_all("x*", "ab", "-"))
    wok(re::split(",\\s*", "a, b,c"), re::split("z", "abc"))
    wok(re::match_str("^[0-9]+$", "123"))
    let g = tangkap(|| re::test("(", "x")).map_err(|e| e.pesan)
    wok(g)
    let h = tangkap(|| re::compile("a{2,1}")).map_err(|e| e.pesan)
    wok(h)
    let k = tangkap(|| re::find(5, "x")).map_err(|e| e.pesan)
    wok(k)
}
"#),
    ("crypto:: sisanya di lapis (inti Rust yang sama di runtime, tanpa jembatan): sha512, hmac, base64/hex, aes, seal", r#"
fn p<T>(r: Result<T, Galat>) { match r { Ok(v) => wok("ok", v), Err(e) => wok("galat", e.pesan) } }
fn main() {
    wok(crypto::sha512("abc"))
    wok(crypto::sha512([1, 2, 255]), crypto::hash("x"))
    wok(crypto::hmac_sha256("kunci", "pesan"), crypto::hmac_sha256(str::repeat("k", 100), [0, 1]))
    wok(crypto::compare_digest("abc", "abc"), crypto::compare_digest("abc", "abd"), crypto::compare_digest([1], "ab"))
    wok(crypto::base64url_encode([251, 255]), crypto::base64url_encode("hi"), crypto::base64url_encode(""))
    wok(crypto::base64_decode("aGk="), crypto::base64_decode("aGk=aGk="), crypto::base64_decode("/w=="))
    wok(crypto::base64_decode_bytes("/w=="), crypto::base64url_decode("aGk"), crypto::base64url_decode("aGk="))
    wok(crypto::base64url_decode_bytes("-_8"), crypto::hex_decode("6869"), crypto::hex_decode("6g"), crypto::hex_decode("ff"))
    wok(crypto::hex_decode_bytes("00ff10"), crypto::hex_decode_bytes("abc"))
    let k = str::repeat("0f", 32)
    let iv = str::repeat("a1", 16)
    let c = crypto::aes_encrypt("rahasia", k, iv).unwrap()
    wok(c, crypto::aes_decrypt(c, k, iv), crypto::aes_decrypt_bytes(c, k, iv))
    wok(crypto::aes_decrypt(c, str::repeat("1f", 32), iv), crypto::aes_encrypt("x", "zz", iv), crypto::aes_encrypt("x", k, "00"))
    let s = crypto::seal("isi kotak", k).unwrap()
    wok(len(s), crypto::unseal(s, k), crypto::unseal_bytes(s, k), crypto::unseal(s, str::repeat("1f", 32)))
    wok(crypto::unseal("aGk=", k), crypto::seal("x", "pendek"))
    wok(len(crypto::aes_gen_key()), len(crypto::aes_gen_iv()))
    var ok = true
    for i in 0..200 { let r = crypto::random_int(-3, 4); if r < -3 || r > 4 { ok = false } }
    wok(ok, crypto::random_int(7, 7))
    p(tangkap(|| crypto::random_int(5, 1)))
    p(tangkap(|| crypto::random_int(1.5, 2)))
    p(tangkap(|| crypto::sha512(5)))
    p(tangkap(|| crypto::hmac_sha256("k", [300])))
    p(tangkap(|| crypto::base64_decode(5)))
    p(tangkap(|| crypto::aes_encrypt("x", 5, iv)))
}
"#),
    ("json:: atas struct/enum/tuple native (kait @jrg_buram_ke_json, tanpa jembatan), field privat ikut", r#"
struct Kosong {}
struct FF { f: fn(int) -> int }
enum E { Dua(int, string), Rek { a: int, b: Option<int> }, U }
fn kedua() {
    wok(json::stringify(E::Dua(1, "x")), json::stringify(E::Rek { a: 1, b: None }), json::stringify(E::U))
    wok(json::stringify(Kosong {}), json::stringify([(1, 2.5), (3, 4.0)]), json::stringify(((1, 2), "a")))
    wok(json::stringify({"k": [Some(1), None]}))
    let g = tangkap(|| json::stringify(FF { f: |x| x }))
    match g { Ok(v) => wok(v), Err(e) => wok(e.pesan) }
    let h = tangkap(|| json::stringify([Future::new(|| 1)]))
    match h { Ok(v) => wok(v), Err(e) => wok(e.pesan) }
}

struct Titik { pub x: int, pub y: float, pub nama: string }
struct Kotak { pub a: Titik, pub isi: []Titik, pub tanda: Option<int> }
enum Bentuk { Bulat(float), Persegi { s: int }, Kosong }
fn main() {
    kedua()
    let t = Titik { x: 1, y: 2.5, nama: "a\"b" }
    wok(json::stringify(t))
    wok(json::stringify(Kotak { a: t, isi: [t, t], tanda: Some(3) }))
    wok(json::stringify(Kotak { a: t, isi: [], tanda: None }))
    wok(json::stringify((1, "x", true)))
    wok(json::stringify([Bentuk::Bulat(1.5), Bentuk::Persegi { s: 2 }, Bentuk::Kosong]))
    wok(json::pretty(t, 2))
    wok(json::stringify(Ok(5)), json::stringify(Err("e")))
    let d = {"p": t}
    wok(json::stringify(d))
}
"#),
    ("ptr:: native tanpa jembatan: salinan masuk dan keluar, update menahan pembaca lain, handle jawa:: ditolak", r#"
struct Wadah { pub p: Ptr, pub n: int }
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn buat(v) { ptr::new(v) }
fn main() {
    let p = ptr::new([1, 2])
    wok(p, typeof(p), ptr::addr(p) > 0, ptr::is_null(p), ptr::is_null(ptr::null()), p == p, p == ptr::new([1, 2]))
    let a = arr::push(ptr::get(p), 3)
    wok(a, ptr::get(p), ptr::deref(p))
    var v = [7]
    ptr::set(p, v)
    v = arr::push(v, 8)
    wok(v, ptr::get(p))
    let q = buat(5)
    wok(ptr::inc(q), ptr::dec(q), ptr::update(q, |x| x * 10), ptr::update(q, |n: int| n + 1), ptr::get(q))
    let r = ptr::new(1.5)
    wok(ptr::inc(r), ptr::get(r))
    coba(|| ptr::inc(ptr::new("a")))
    let w = Wadah { p: q, n: 1 }
    ptr::set(w.p, "lewat field")
    let xs: []Ptr = [q, ptr::new(4)]
    wok(ptr::get(q), ptr::get(xs[1]), typeof(xs[0]))
    ptr::free(q)
    coba(|| ptr::get(q))
    coba(|| ptr::set(ptr::null(), 1))
    coba(|| ptr::get(5))
    coba(|| ptr::get(jawa::alloc(3)))
    coba(|| jawa::get(p))
    coba(|| json::stringify(p))
    coba(|| ptr::update(p, |x| panik("di dalam")))
    coba(|| ptr::update(p, |x| ptr::get(p)))
    wok(ptr::update(p, |x| "lepas lagi"))
    let m = Mutex::new()
    coba(|| mutex::with_lock(m, || panik("kunci")))
    coba(|| mutex::with_lock(m, || 5))
    let s = ptr::new(1)
    let mulai = Chan::new(1)
    let selesai = Chan::new(1)
    spawn { <-mulai; selesai <- ptr::get(s) }
    ptr::update(s, |x| { mulai <- true; time::sleep(0.05); x + 1 })
    wok("pembaca menunggu update:", <-selesai)
}
"#),
    ("json:: atas wadah campur berisi larik buram bersarang tanpa jembatan, dibuka kembali; pretty atas tuple berindentasi", r#"
struct T { pub x: int }
fn main() {
    let d = {"a": 1, "k": [[Some(1)], [None]]}
    wok(json::stringify(d))
    var e = dict::new()
    e["t"] = {"u": [T { x: 1 }]}
    e["n"] = 3
    wok(json::stringify(e), e)
    let xs = [1, "a"]
    wok(json::stringify([xs, [[T { x: 2 }]]]))
    bolak()
    tuple_rapi()
}
fn bolak() {
    var d = dict::new()
    d["k"] = [[Some(1)], [None]]
    d["m"] = {"p": [T { x: 9 }]}
    d["n"] = 2
    wok(d)
    let k: [][]Option<int> = d["k"]
    wok(k, k[0][0])
    let m: dict<[]T> = d["m"]
    wok(m["p"][0].x)
    wok(d == d, json::pretty(d))
    let xs: [][]Option<int> = [[Some(3)]]
    var e = dict::new()
    e["a"] = xs
    e["b"] = "z"
    wok(e)
}
fn tuple_rapi() {
    wok(json::pretty([(1, [3]), (2, [4])]))
    wok(json::pretty({"a": (1, 2)}))
}
"#),
    ("larik campur di arr::sum/product, larik dict beda isi, <-ch atas channel tanpa kiriman, == tuple bertag beda tipe (AGI-20261120-23/24)", r#"
fn main() {
    let a = [1, 2.5, 3]
    wok(arr::sum(a), arr::product(a), a.sum(), arr::sum([1, 2.0]), typeof(arr::sum([1, 2.0])))
    match tangkap(|| arr::sum([1, "a"])) { Result::Ok(v) => wok(v), Result::Err(g) => wok(g.pesan) }
    match tangkap(|| arr::product([2, true])) { Result::Ok(v) => wok(v), Result::Err(g) => wok(g.pesan) }
    let d = [{"x": 1}, {"y": {"z": 2}}]
    let c = [{"a": 1}, {"a": "halo"}]
    wok(d, c, c[1]["a"], d[1]["y"], [["a", "b"], [1, 2]])
    let ch = Chan::new(1)
    let g = || { return <-ch }
    wok(typeof(g))
    let t = [1, (10, 20), (10.0, 20.0), (10, "a"), (1, 2, 3)]
    wok(t[1] == t[2], t[1] != t[2], t[1] == t[3], t[3] == t[1], t[1] == t[4], t[2] == t[2])
    let b = [1, (1, [2]), (1, [2.0]), (1, (2, 3)), (1, (2.0, 3))]
    wok(b[1] == b[2], b[3] == b[4])
    var u = nil
    var v = nil
    u = (1, 2)
    v = (1.0, 2.0)
    wok(u == v)
}
"#),
    ("tulis indeks majemuk atas lokal dan tangkapan bertag; method berparameter default/pengumpul langsung, statis dan lewat nilai bertag (AGI-20261120-07/15/22)", r#"
struct M { pub a: int }
impl M {
    pub fn with_def(x: int = 42) -> int { x + 1 }
    pub fn add_def(self, b: int = 10) -> int { self.a + b }
    pub fn jumlah(self, xs...) -> int { self.a + len(xs) }
    pub fn campur(self, b: int, c: int = 3, sisa...) -> int { self.a + b + c + len(sisa) }
}
fn metode() {
    let s = M { a: 1 }
    wok(M::with_def(), M::with_def(5))
    wok(s.add_def(), s.add_def(2))
    wok(s.jumlah(), s.jumlah(10, 20, 30), s.jumlah([10, 20, 30]))
    wok(s.campur(1), s.campur(1, 2), s.campur(1, 2, 7, 8))
    let xs = [1, s]
    wok(xs[1].add_def(), xs[1].jumlah(1, 2), xs[1].jumlah())
}
struct S { pub a: int }
impl S {
    pub fn add_def(self, b: int = 10) -> int { self.a + b }
    pub fn wajib(self, b: int, c: int = 1) -> int { self.a + b + c }
}
fn coba2(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
fn aritas() {
    let s = S { a: 1 }
    let xs = [1, s]
    coba2(|| xs[1].add_def(1, 2))
    coba2(|| xs[1].wajib())
    coba2(|| xs[1].wajib(5))
}
fn main() {
    metode()
    aritas()
    var a = 0
    a = [10, 20]
    a[0] += 5
    a[1] *= 2
    let i = 1
    a[i] -= 1
    wok(a)
    var c = 0
    let f = || c
    c = [10, 20]
    c[0] = 99
    wok(c[0], c, f())
    var d = nil
    d = {"k": 1}
    d["k"] += 41
    wok(d)
    var s = nil
    s = ["a"]
    s[0] += "b"
    wok(s)
}
"#),
    ("struct turunan ke anotasi/parameter induk tetap tipe aslinya; UFCS atas turunan dan instans generik (AGI-20261120-22)", r#"
struct Induk { pub x: int }
struct Anak: Induk { pub y: int }
impl Induk {
    pub fn sapa(self) -> string { "induk " + str(self.x) }
    pub fn nilai(self) -> int { self.x }
}
impl Anak {
    pub fn sapa(self) -> string { "anak " + str(self.y) }
}
fn proses(p: Induk) -> string { p.sapa() + " " + str(p.x) }
struct Kotak<T> { pub isi: T }
impl<T> Kotak<T> {
    pub fn ambil(self) -> T { self.isi }
}
fn main() {
    let a = Anak { x: 5, y: 7 }
    let p: Induk = a
    wok(p.sapa(), proses(a), proses(Induk { x: 1 }))
    wok(Induk::nilai(a), Anak::sapa(a))
    let k = Kotak { isi: 3 }
    wok(Kotak::ambil(k), k.ambil())
}
"#),
    ("make_chan dan Chan::new berkapasitas negatif atau pecahan: kalimat kapasitas_chan saat jalan", r#"
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", typeof(v)), Result::Err(g) => wok("err", g.pesan) } }
fn main() {
    let n = -3
    coba(|| make_chan(int, n))
    let x = 2.5
    coba(|| make_chan(int, x))
    coba(|| Chan::new(n))
    coba(|| make_chan(int, 2))
}
"#),
    ("nilai bertag bersarang lebih dari 6 lapis: tampil, ==, dibuka kembali, json (AGI-20261120-20)", r#"
fn main() {
    var x = nil
    x = [[[[[[[1]]]]]]]
    wok(x, str(x), x == x, x == [[[[[[[2]]]]]]])
    var y = nil
    y = [[[[[[[[["a", "b"]]]]]]]]]
    wok(y, len(y))
    let z: [][][][][][][]int = x
    wok(z[0][0][0][0][0][0][0])
    var d = nil
    d = {"a": [[[[[[{"k": 1}]]]]]]}
    wok(d, json::stringify(d))
}
"#),
    ("dict pemakai berpenanda struct tetap dict lewat jembatan; struct/enum/tuple tetap menyeberang (AGI-20261120-10)", r#"
struct Titik { pub x: int, pub y: int }
struct Garis { pub a: Titik, pub b: Titik }
enum Bentuk { Kosong, Dua(int, string), Rek { s: int } }
fn main() {
    let palsu = json::parse("{\"\\u0001struct\": \"Titik\", \"x\": 1, \"y\": 2}")
    let d = dok::json_encode(palsu)
    wok(d)
    let k = dok::json_decode(dok::json_encode(Titik { x: 3, y: 4 }))
    wok(k)
    wok(dok::json_encode(Garis { a: Titik { x: 1, y: 2 }, b: Titik { x: 5, y: 6 } }))
    wok(dok::json_encode([Bentuk::Kosong, Bentuk::Dua(1, "a"), Bentuk::Rek { s: 3 }]))
    wok(dok::json_encode((1, "t")))
}
"#),
    ("UFCS versi induk atas turunan yang menimpa method itu: salinan per tipe penerima, self tetap turunannya (AGI-20261120-22)", r#"
struct Induk { pub x: int }
struct Anak: Induk { pub y: int }
impl Induk {
    pub fn sapa(self) -> string { "induk " + str(self.x) + " " + self.nama() }
    pub fn nama(self) -> string { "I" }
}
impl Anak {
    pub fn sapa(self) -> string { "anak " + str(self.y) }
    pub fn nama(self) -> string { "A" }
}
fn main() {
    let a = Anak { x: 1, y: 2 }
    let i = Induk { x: 9 }
    wok(Induk::sapa(a), Anak::sapa(a), a.sapa(), Induk::sapa(i), i.sapa())
}
"#),
    // #1300: spread ke fungsi bernama berparameter pengumpul, panjang dari variabel; `terap` atas bawaan bernamespace.
    ("spread ke fungsi berparameter pengumpul", r#"package main
fn banyak(a, sisa...) { return a + arr::sum(sisa) }
fn g(a, b = 2, sisa...) { return [a, b, len(sisa)] }
fn bacaan() { return [7, 8, 9] }
pub fn main() {
    var w = [5]
    let v = [2, 3]
    wok(banyak(1, ...v), banyak(...v), banyak(...[1, 2, 3, 4]), banyak(...[], 5))
    let d = bacaan()
    wok(banyak(...d), g(...d), g(...w), g(...[1]))
    w = arr::push(w, 6)
    wok(g(...w))
    wok(terap(arr::fold, [[1, 2, 3], 0, |a, b| a + b]))
    let m = Mutex::new()
    wok(terap(mutex::with_lock, [m, || 4]))
}
"#),
    // #1301: `or`/`and`/`xor` Option/Result atas bukan keluarganya gagal SAAT JALAN dengan kalimat prelude;
    // `None.m(..)` di closure tak beranotasi tersimpulkan.
    ("or/and/xor atas bukan keluarganya lewat tangkap", r#"package main
fn coba(f) { match tangkap(f) { Result::Ok(v) => wok("ok", v), Result::Err(g) => wok("err", g.pesan) } }
pub fn main() {
    coba(|| Some(1).xor(42))
    coba(|| None.xor(42))
    coba(|| None.or(42))
    coba(|| Some(1).and(42))
    coba(|| Err(1).or(42))
    coba(|| Ok(1).and(42))
    coba(|| Some(1).or(None))
    coba(|| Ok(1).and(Ok(2)))
    let f = || None.or(Some(3))
    wok(f())
}
"#),
    // #1302: anotasi `map[K]V` gaya Go dan pasangan tuple di `dict::from_pairs`.
    ("anotasi map dan pasangan tuple", r#"package main
fn f(m: map[string]float) -> float { return m["p"] }
pub fn main() {
    let d: map[string]int = {"a": 1}
    var e: map[string][]int = dict::new()
    e["x"] = [1]
    wok(d, e, f(dict::from_pairs([("p", 2.5)])))
    wok(dict::from_pairs([("x", 1), ["y", 2]]))
}
"#),
    // #1303: payload `nil` di JSON (`{"Some":null}`).
    ("JSON enum berpayload nil", r#"package main
enum B { Kotak { p: int, l: int } }
pub fn main() {
    wok(json::stringify(Option::Some(nil)))
    wok(json::stringify([Option::Some(nil), Option::None]))
    wok(json::stringify(Result::Ok(nil)))
    wok(json::pretty({"b": B::Kotak { p: 1, l: 2 }}))
}
"#),
    // #1304: sebar dict ke literal struct (field yang tidak ditulis dari dict, sisanya default).
    ("sebar dict ke literal struct", r#"package main
struct P { pub a: int, pub b: int = 2 }
struct A { pub x: int = 7 }
struct B: A { pub y: int = 8 }
struct S { pub a: int, rahasia: int = 3 }
impl S { fn r(self) { return self.rahasia } }
pub fn main() {
    wok(P { a: 1, ...{"a": 9} }, P { ...{"a": 4, "b": 9} })
    let d = {"a": 4, "b": 5}
    wok(P { b: 1, ...d }, B { y: 1, ...{"y": 0} }, B { ...{"x": 3} })
    wok(S { a: 1, ...{"a": 2} }.r(), S { a: 1, ...{"rahasia": 2} }.r())
}
"#),
    // #1305: tipe kembalian disimpulkan dari badan ekspresi (`fn f() = e`, juga method dan default trait) dan
    // dari `var x = None` yang diisi `Some(..)` belakangan.
    ("tipe kembalian dari badan ekspresi dan var None", r#"package main
struct A { pub a: int }
impl A { fn dua(self) = self.a * 2 }
trait H { fn f(self) = self.a + 1
          fn g(self) = 42 }
impl H for A { }
fn g() = 42
fn h(x) = x + 1
fn s(x: string) = x + "!"
fn akhir(xs) {
    var hasil = Option::None
    for _, x in xs { if x > 1 { hasil = Option::Some(x) } }
    return hasil
}
fn teks(xs: []string) {
    var hasil = None
    for _, x in xs { hasil = Some(x) }
    return hasil
}
pub fn main() {
    let a = A { a: 4 }
    wok(a.dua(), a.f(), a.g(), g(), h(2), s("a"), typeof(g()))
    wok(akhir([1, 2, 3]), akhir([0]), teks(["a", "b"]).unwrap() + "!", teks([]))
}
"#),
    // #1307: larik berelemen jenis lain dibandingkan per elemen (`[2] > [1.5]`), juga bersarang dan lewat variabel.
    ("banding larik berelemen jenis lain", r#"package main
pub fn main() {
    let a = [2, 3]
    let b = [1.5]
    let c: []int = []
    wok(a > b, b < a, a == b, c == [], [] == c, a != [], [[1]] < [[1.5]], ["a"] == [1])
    wok([true] < [false], [1, 2] > [1], [] >= [], [1] > [1, 0], [2] > [1.5], ["a"] < ["b"], [1] == [1.0])
}
"#),
    // #1308: closure `var` yang saling memanggil, dan lengan divergen tidak menggugurkan tipe hasil.
    ("closure var saling memanggil", r#"package main
fn pilih(n) {
    if n > 0 { return "positif" } else if n == 0 { return "nol" } else { panik("negatif") }
}
pub fn main() {
    var genap = nil
    var ganjil = nil
    genap = |n| if n == 0 { true } else { ganjil(n - 1) }
    ganjil = |n| if n == 0 { false } else { genap(n - 1) }
    var g2 = nil
    var j2 = nil
    g2 = |n| n == 0 $ true : j2(n - 1)
    j2 = |n| n == 0 $ false : g2(n - 1)
    var f = nil
    f = |n| if n == 0 { 1 } else { n * f(n - 1) }
    wok(genap(10), genap(7), g2(4), f(5), pilih(3), pilih(0))
}
"#),
    // #1309: `var x: T` tanpa nilai nol yang diisi di satu cabang saja (dulu ditolak LLVM saat kompilasi).
    ("var tanpa nilai awal diisi di cabang", r#"package main
struct D { pub x: int }
pub fn main() {
    var a: D
    if len("ab") < 5 { a = D { x: 1 } }
    wok(a.x, a)
    a = D { x: a.x + 1 }
    a.x = a.x * 10
    var o: Option<int>
    for i in 0..3 { if i == 2 { o = Some(i) } }
    var d: dict
    if true { d = dict::new() }
    d["k"] = 2
    wok(a, o, d)
}
"#),
    // AGI-20261201-01 (#1310): field privat lewat wadah campur — sah dari method tipenya sendiri dan turunannya.
    ("field privat lewat wadah campur dari method sendiri", r#"package main
struct S { pub n: int, x: int = 7 }
impl S { fn f(self) { let w = [self, 1]
    return w[0].x } }
struct T: S { pub m: int }
impl T { fn g(self) { let w = [self, "a"]
    return w[0].x + w[0].m } }
pub fn main() { wok(S { n: 1 }.f(), T { n: 1, m: 2 }.g(), [S { n: 3 }, 1][0].n) }
"#),
    // AGI-20261201-08 (#1315): kebuntuan menunggu sel `ptr::` di dalam `tangkap` jadi `Err`-nya, bukan mematikan proses.
    ("kebuntuan atas sel ptr di dalam tangkap", r#"package main
pub fn main() {
    let p = ptr::new(1)
    let ch = make_chan(int)
    spawn {
        ptr::update(p, fn(v: int) -> int {
            let _ = <-ch
            return v
        })
    }
    time::sleep_ms(50)
    match tangkap(|| ptr::get(p)) {
        Result::Ok(v) => wok("ok", v),
        Result::Err(g) => wok("tertangkap", g.baris, g.pesan),
    }
    ch <- 1
    wok("selesai", ptr::get(p))
}
"#),
    // #1331: bentuk method `a.fill(v)`/`starts_with`/`ends_with` atas larik — dulu LLVM menurunkan `fill` ke `arr::fill(a, v)`.
    ("method fill starts_with ends_with atas larik", r#"package main
pub fn main() {
    let a = [4, 5]
    wok(a.fill(0), a.fill("x"), [1, 2, 3].fill(9), len([1, 2, 3].fill(|x| x)), arr::fill(1, 2))
    wok([1, 2, 3].starts_with([1, 2]), [1, 2, 3].ends_with([3]), [1].ends_with([1, 1]), [1.5, 2.0].ends_with([2]))
    wok("12".parse_int(), "1.5".parse_float())
}
"#),
    // #1332: sebar varian enum ber-field ke literal struct, variannya dipilih saat jalan.
    ("sebar varian enum ke literal struct", r#"package main
enum E { V { a: int, b: int }, W { z: int }, U, X { c: int } }
struct P { pub a: int, pub b: int = 2, pub c: int = 3 }
fn lapor(r) { match r { Ok(p) => wok(p), Err(g) => wok(g.baris, g.pesan) } }
fn coba(e: E) { lapor(tangkap(|| P { a: 5, ...e })) }
pub fn main() {
    coba(E::V { a: 1, b: 20 })
    coba(E::W { z: 1 })
    coba(E::U)
    coba(E::X { c: 7 })
    lapor(tangkap(|| P { ...E::X { c: 7 } }))
    wok(P { ...E::V { a: 1, b: 2 } })
}
"#),
    // AGI-20261201-24: `|>` diturunkan parser jadi `{ let $pipa = a; f($pipa, ..) }` — kiri dulu, bernama/sebar ikut.
    ("pipa: argumen, urutan, bernama, sebar", r#"package main
fn tambah(a: int, b: int) -> int { return a + b }
fn jumlah(a: int, b: int, c: int) -> int { return a + b + c }
var log = ""
fn kiri() -> int {
    log += "L"
    return 10
}
pub fn main() {
    let fs = [|x: int| x + 1]
    let res = kiri() |> fs[{ log += "R"; 0 }]
    wok(res, log, 10 |> tambah(5), 10 |> tambah(b: 5), 10 |> jumlah(...[2, 3]), 3 |> str)
    let r = tangkap(|| { return 10 |> tambah(b: 5) })
    wok(r)
}
"#),
    // AGI-20261201-22/25: `:=` ganda membaca nilai lama; pola sisa menyalin elemen berpenyangga.
    ("deklarasi ganda dan pola sisa tidak beralias", r#"package main
pub fn main() {
    x := 1
    x, y := 10, x
    wok(x, y)
    let a = [dict { k: 1 }, dict { k: 2 }]
    match a {
        [_, ...sisa] => { sisa[0]["k"] = 99 }
        _ => {}
    }
    var r = [1, 2]
    r = r + [3]
    let m = [r, [4, 5]]
    match m {
        [_, ...sisa] => { sisa[0][0] = 99 }
        _ => {}
    }
    wok(a, m)
}
"#),
    // #1333/#1341: builtin jembatan sebagai nilai, closure-nya lewat nilai bertag ke jembatan sebagai kotak fungsi.
    ("builtin jembatan sebagai nilai dengan callback", r#"package main
pub fn main() {
    let h = dok::num_is_prime
    wok(h(7))
    let g = dok::num_solve
    wok(g(|x| x - 3.0, 1.0, 5.0))
}
"#),
    // AGI-20261202-02: `defer` dengan argumen bernama/sebar dan atas `fn` bersarang.
    ("defer bernama, sebar, fn bersarang", r#"package main
fn cetak(a: int, b: int) { wok("cetak:", a, b) }
var log = ""
fn uji() {
    fn inc() { log += "inc;" }
    inc()
    defer inc()
    log += "body;"
}
pub fn main() {
    var x = 5
    defer cetak(b: x, a: 1)
    defer cetak(...[3, x])
    let xs = [7, 8]
    defer cetak(...xs)
    x = 99
    uji()
    wok("log:", log)
}
"#),
    // AGI-20261202-04: `for` atas `var` modul yang ditulis fungsi lain membaca salinan awal.
    ("for atas var modul yang ditulis tidak langsung", r#"package main
var g = [10, 20, 30]
fn ubah() { g[1] = 999 }
pub fn main() {
    var seen = []
    for _, v in g {
        seen += [v]
        ubah()
    }
    wok(seen, g)
}
"#),
    // AGI-20261202-05: `fn` bersarang yang membayangi bawaan murni membuat loop tidak lagi memulihkan arena.
    ("fn bersarang membayangi bawaan di loop", r#"package main
var simpan = ""
pub fn main() {
    fn len(s: string) -> int {
        simpan = s
        return 1
    }
    var total = 0
    for i in 0..5 {
        let t = "rahasia-" + str(i) + "-ABCDEFGHIJKLMN"
        total += len(t)
    }
    let timpa = "CORRUPT-" + "XXXXXXXXXXXX-YYYYYYYYYYYY"
    wok(simpan, timpa, total)
}
"#),
    // AGI-20261202-14: pengikat pola alternasi yang ditangkap closure yang lolos tinggal di heap.
    ("pola alternasi ditangkap closure yang lolos", r#"package main
fn buat(p: (int, int)) -> fn() -> int {
    match p {
        (1, a) | (a, 5) => { return || a }
        _ => return || 0
    }
}
fn timpa(n: int) -> int {
    let x1 = n + 111111
    let x2 = n + 222222
    if n > 0 { return timpa(n - 1) + x1 + x2 }
    return x1 + x2
}
pub fn main() {
    let f = buat((1, 42))
    let g = buat((7, 5))
    let _ = timpa(10)
    wok(f(), g())
}
"#),
    ("cow var membayangi (AGI-20261202-06)", r#"package main
pub fn main() {
    var a = [1, 2, 3]
    a = a + [4]
    var simpan = [0]
    simpan = simpan + [0]
    {
        var a = a
        simpan = a
    }
    a[0] = 999
    wok(a, simpan)
}
"#),
    ("for atas lokal yang ditulis closure dan larik bersarang (AGI-20261202-07)", r#"package main
pub fn main() {
    var a = [10, 20, 30]
    a = a + [40]
    let ubah = || { a[1] = 999 }
    var h1 = []
    for i, v in a {
        if i == 0 { ubah() }
        h1 = h1 + [v]
    }
    var b = [[1, 2], [3, 4]]
    b = b + [[5, 6]]
    var h2 = []
    for i, v in b {
        if i == 0 { b[1][0] = 888 }
        h2 = h2 + [v[0]]
    }
    wok(h1, h2, a, b)
}
"#),
    ("defer sebar atas var modul berisi fungsi (AGI-20261202-08)", r#"package main
fn satu(a: int) { wok("satu", a) }
fn dua(a: int) { wok("dua", a) }
var f = satu
fn uji() {
    let args = [42]
    defer f(...args)
    f = dua
}
pub fn main() { uji() }
"#),
    ("fn panik lokal di if statis (AGI-20261202-10)", r#"package main
pub fn main() {
    let n = 1
    if typeof(n) == "int" {
        fn panik(s: string) { wok("bukan panik:", s) }
        panik("halo")
    }
    wok("sesudah if")
}
"#),
    ("komplemen bit atas tak bertanda (AGI-20261202-13)", r#"package main
pub fn main() {
    let a = 0 as u8
    let b = 5 as u32
    let c = 7 as u64
    wok(~a, ~b, ~c, typeof(~a))
}
"#),
    ("literal tuple dan struct atas var modul yang ditulis sesudahnya (AGI-20261202-16)", r#"package main
struct B { pub xs: []int, pub n: int }
var g = [1, 2, 3]
fn ubah() -> int {
    g[0] = 999
    return 1
}
pub fn main() {
    let t = (g, ubah())
    g = [1, 2, 3]
    let b = B { xs: g, n: ubah() }
    wok(t, b)
}
"#),
    ("var modul berisi fungsi membayangi bawaan (AGI-20261202-17)", r#"package main
fn kustom(x: string) -> int { return 777 }
var len = kustom
pub fn main() { wok(len("abc")) }
"#),
    // Keputusan pemilik 2026-12-02: serialisasi menghormati visibilitas — field privat tidak bocor, tidak dibuang diam.
    ("json::stringify menolak struct berfield privat", r#"package main
struct Akun { pub nama: string, sandi: string }
impl Akun { fn ke_json(self) -> string { return json::stringify(dict { nama: self.nama }) } }
struct Titik { pub x: int, pub y: int }
fn pesan(r) { match r { Err(g) => wok("ditolak:", g.pesan), Ok(v) => wok("lolos:", v) } }
pub fn main() {
    let a = Akun { nama: "bayu", sandi: "rahasia" }
    wok(json::stringify(Titik { x: 1, y: 2 }), a.ke_json())
    pesan(tangkap(|| json::stringify(a)))
    pesan(tangkap(|| json::pretty([a])))
    pesan(tangkap(|| dok::json_encode(dict { isi: a })))
}
"#),
    // Keputusan pemilik 2026-12-02: `Option` berurutan seperti Rust (`None` < `Some`, lalu isinya).
    ("urutan Option", r#"package main
fn cari(xs: []int, n: int) -> Option<int> {
    for i, x in xs { if x == n { return Some(i) } }
    return None
}
fn pesan(r) { match r { Err(g) => wok("ditolak:", g.pesan), Ok(v) => wok("ok:", v) } }
pub fn main() {
    let a: Option<int> = None
    wok(Some(1) < Some(2), Some(2) <= Some(2), None < Some(0), Some(0) > a, a >= a, Some(5) > Some(3), a < a)
    wok(Some("b") > Some("a"), Some((1, 2)) < Some((1, 3)))
    let xs = [5, 7, 9]
    var hasil = [cari(xs, 9), cari(xs, 1), cari(xs, 5), cari(xs, 7)]
    wok(hasil.sort(), arr::max(hasil), arr::min(hasil))
    wok(hasil.sort_desc())
    pesan(tangkap(|| Some(0.0 / 0.0) < Some(1.0)))
}
"#),
    // Langkah 5 int bawaan: `int ** int` dihitung di IR (`@jrg.ipow`, kuadrat-dan-kali); nilai di tepi 64 bit.
    ("pangkat bulat di IR: tepi 64 bit, basis 0/1/-1, eksponen besar", r#"package main
pub fn main() {
    let bs = [0, 1, -1, 2, -2, 3, -7, 10]
    for _, b in bs {
        var baris = []
        for e in 0..12 { baris = baris + [b ** e] }
        wok(b, baris)
    }
    let besar = 1000000000000
    wok((-2) ** 63, 2 ** 62, 3 ** 39, (-3) ** 39, 1 ** besar, (-1) ** besar, (-1) ** (besar + 1), 0 ** besar, 0 ** 0)
    wok(3037000499 ** 2, (-3037000499) ** 2, 7 ** 22, (-7) ** 22, 10 ** 18)
}
"#),
    // Langkah 5c int bawaan: karakter non-ASCII lewat kursor UTF-8 di IR — maju, mundur, ulang, selang-seling, di loop.
    ("karakter non-ASCII lewat kursor IR", r#"package main
fn kode(s: str, i: int) -> int { return str::char_at(s, i) as int }
pub fn main() {
    let a = "héllo wörld ☃ 𝔘 çà"
    let b = "𝔘𝔘é☃x"
    var t = []
    for i in 0..len(a) { t = t + [kode(a, i)] }
    wok(t)
    var u = []
    var i = len(a) - 1
    while i >= 0 { u = u + [a[i] as int]; i = i - 2 }
    wok(u)
    var v = []
    for j in 0..len(b) { v = v + [a[j] as int, b[j] as int, a[len(a) - 1 - j] as int] }
    wok(v)
    wok(a[-1], b[-2], a[3], a[0], b[0], b[4])
    var h = 0
    for k in 0..50 {
        let s = "ä" + str(k) + "☃" + str(k * 7) + "𝔘"
        var x = 0
        for m in 0..len(s) { x = x * 31 % 1000003 + (s[m] as int) }
        let w = "ö" + str(k)
        h = (h + x + (w[1] as int) + (s[len(s) - 1] as int)) % 1000000007
    }
    wok(h)
    let c = "aé"
    wok(c[1], c[0], c[1], str::char_at(c, -1))
}
"#),
    // Langkah 5d int bawaan: jumlah karakter dihitung di IR delapan bita sekali; panjang 0..160 bita, 1–4 bita per karakter.
    ("jumlah karakter di IR, semua posisi tepi blok", r#"package main
pub fn main() {
    let unsur = ["a", "é", "☃", "𝔘", "Z", "ö", "ÿ", "中"]
    var total = 0
    for awal in 0..8 {
        var s = ""
        for k in 0..41 {
            let n = len(s)
            total = total * 7 % 1000000007 + n
            if k % 5 == 0 { wok(awal, k, n, len(s + "")) }
            s = s + unsur[(awal + k * 3) % 8]
        }
    }
    wok(total)
    let kosong = ""
    wok(len(kosong), len("x"), len("12345678"), len("123456789"), len("éééééééé"), len("aaaaaaa𝔘"))
}
"#),
    // Langkah 5e int bawaan: str::replace di IR (hitung, satu alokasi, salin); pola kosong lewat runtime.
    ("str::replace di IR, pola dan pengganti beragam", r#"package main
pub fn main() {
    let teks = ["", "a", "aaa", "abcabc", "aaaa", "xyz", "héllo wörld", "漢字漢字", "ab", "ba", "aXbXc", "𝔘a𝔘"]
    let pola = ["a", "aa", "abc", "X", "ö", "漢", "z", "𝔘", "tidak", "abcd"]
    let ganti = ["", "-", "<>", "panjang sekali", "é", "漢字"]
    var h = 0
    for _, s in teks {
        for _, p in pola {
            for _, g in ganti {
                let r = str::replace(s, p, g)
                let m = s.replace(p, g)
                h = (h * 31 + len(r) + len(m)) % 1000000007
                if r != m { wok("BEDA", s, p, g) }
                if len(s) < 6 && len(g) < 3 { wok("[" + s + "|" + p + "|" + g + "] " + r) }
            }
        }
    }
    wok(h)
    wok(str::replace("aé漢", "", "-"))
    var b = "ab"
    for i in 0..12 { b = str::replace(b, "a", "aa") }
    wok(len(b), b.replace("aaaa", "x"))
}
"#),
    // Langkah 5f int bawaan: rantai sambungan teks di IR (lebar bulat tanpa bagi, arena diperpanjang di tempat).
    ("sambungan teks di IR, bulat tepi dan rantai berulang", r#"package main
pub fn main() {
    let angka = [0, 1, -1, 9, 10, -10, 99, 100, -100, 999, 1000, 123456789, -987654321, 999999999999999999, 1000000000000000000, -1000000000000000000, 9223372036854775807, -9223372036854775807 - 1]
    for _, a in angka {
        let t = "[" + str(a) + "|" + str(a / 7) + "]"
        wok(t, len(t))
    }
    var p = 1
    for i in 0..19 {
        wok("p" + str(p) + ":" + str(p - 1) + ":" + str(0 - p))
        if i < 18 { p = p * 10 }
    }
    var s = ""
    for i in 0..40 { s = s + "é" + str(i - 20) + "," }
    wok(s, len(s))
    let kosong = ""
    wok(kosong + "" + str(5) + kosong + "漢字" + "")
    wok(str(42) + "a" + str(-7))
    let n = 77
    wok(str(n % 10) + str(n) + "x" + n)
    var u = "awal"
    for i in 0..5 { u = u + "-" + str(i * 1111) + "+" + u }
    wok(len(u), u.substr(0, 40))
}
"#),
    // Langkah 5g int bawaan: mencetak bulat lewat digit IR dan jrg_print_bita, tanpa fmt.
    ("cetak bulat di IR, tepi 64 bit", r#"package main
pub fn main() {
    let a = [0, 1, -1, 9, 10, -10, 99, 100, -100, 12345, -98765, 999999999999999999, 1000000000000000000, 9223372036854775807, -9223372036854775807 - 1]
    for _, x in a { wok(x) }
    for _, x in a { wok_(x) wok_(" ") }
    wok("")
    var p = 1
    for i in 0..19 { wok(p, p - 1, 0 - p) if i < 18 { p = p * 10 } }
    let t = (1, -2)
    wok(t, [3, -4], 5 as i32, -6 as i8)
}
"#),
    // #1383: `?` meneruskan `Err` berjenis lain dari sisi `Err` anotasi — anotasi cuma dokumentasi, jadi sisi `Err`
    // kembaliannya bertag (dulu ditolak saat kompilasi, sebelum #1083 SIGSEGV).
    ("? meneruskan Err berjenis lain dari anotasinya", r#"package main
fn a(n: int) -> Result<int, int> { if n > 2 { return Err(n * 10) } return Ok(n) }
fn b(n: int) -> Result<int, string> {
    if n == 0 { return Err("nol") }
    let v = a(n)?
    return Ok(v + 1)
}
pub fn main() {
    wok(b(1), b(0), b(5))
    match b(7) { Ok(v) => wok("ok", v), Err(e) => wok("err", e, typeof(e)) }
    match b(0) { Ok(v) => wok("ok", v), Err(e) => wok("err", e + "!", typeof(e)) }
}
"#),
    // #1383: method warisan beranotasi kembalian induk atas field yang dibayangi anak dengan tipe lain — hasil instans
    // warisannya bertag (dulu ditolak saat kompilasi). Method milik anak dan instans induk tetap bertipe anotasinya.
    ("method warisan atas field yang dibayangi tipe lain", r#"package main
struct Induk { pub x: int }
impl Induk {
    pub fn baca(self) -> int { self.x + 1 }
    pub fn dua(self) -> int { self.baca() }
}
struct Anak : Induk { pub x: string }
impl Anak { pub fn panjang(self) -> int { len(self.x) } }
pub fn main() {
    let a = Anak { x: "halo" }
    wok(a.baca(), a.dua(), a.panjang(), typeof(a.baca()))
    let i = Induk { x: 4 }
    wok(i.baca(), i.dua(), typeof(i.baca()))
}
"#),
    // #1384: registri `jawa::` bertag per program — `alloc()` tanpa nilai, elemen `jawa::array(n)` yang belum diisi
    // (`nil`), rune/teks/larik/bool sebagai isi; dulu tiga entri `BELUM_DIDUKUNG_LLVM`.
    ("jawa:: menyimpan nilai apa pun", r#"package main
pub fn main() {
    let p = jawa::alloc()
    wok(jawa::get(p), typeof(jawa::get(p)))
    jawa::set(p, 'a')
    wok(jawa::get(p), typeof(jawa::get(p)))
    jawa::set(p, [1, 2])
    wok(jawa::get(p))
    let q = jawa::alloc("teks")
    wok(jawa::get(q) + "!")
    let a = jawa::array(3)
    wok(jawa::array_get(a, 1))
    jawa::array_set(a, 0, 5)
    jawa::array_set(a, 2, true)
    jawa::array_push(a, "x")
    wok(jawa::array_to_list(a), jawa::array_len(a))
    wok(jawa::array_pop(a), jawa::array_len(a))
    let b = jawa::array(2, 7)
    wok(jawa::array_get(b, 0) + 1)
    jawir::free(p)
    wok(jawa::is_valid(p), jawa::is_valid(q))
    wok(jawa::stats())
}
"#),
    // #1386: `x = E::V(.., x, ..)` memindahkan `x` — salinan yang dibuat SEBELUMNYA tidak ikut berubah, argumen lain
    // tetap disalin (larik yang ditulis sesudahnya tidak terlihat dari dalam).
    ("konstruktor varian memindahkan argumennya sendiri", r#"package main
enum L { Isi(int, L), Kosong }
enum T { Daun([]int), Simpul(T, []int, T) }
fn jumlah(l: L) -> int { return match l { L::Isi(x, r) => x + jumlah(r), L::Kosong => 0 } }
pub fn main() {
    var d = L::Kosong
    for i in 0..5 { d = L::Isi(i, d) }
    let salinan = d
    d = L::Isi(100, d)
    wok(jumlah(salinan), jumlah(d))
    var xs = [1, 2]
    var t = T::Daun(xs)
    t = T::Simpul(t, xs, T::Daun([7]))
    xs[0] = 50
    wok(t, xs)
}
"#),
    // #1386: pemindahan lewat `Some(..)` di literal struct dan varian ber-field; default bernilai konstanta modul dan
    // larik yang ditulis sesudahnya tidak ikut berubah.
    ("literal struct dan varian ber-field memindahkan argumennya sendiri", r#"package main
const AWAL = [9, 9]
struct S { pub v: int, pub xs: []int = AWAL, pub next: Option<S> }
enum E { V { a: []int, b: E }, K }
fn panjang(s: S) -> int { return match s.next { Some(t) => 1 + panjang(t), None => 1 } }
pub fn main() {
    var n = S { v: 0, next: None }
    for i in 1..4 { n = S { v: i, next: Some(n) } }
    let lama = n
    n = S { v: 99, next: Some(n) }
    n.xs[0] = 5
    wok(panjang(lama), panjang(n), lama.v, n.v, n.xs, lama.xs, AWAL)
    var ys = [1]
    var d = E::K
    d = E::V { a: ys, b: d }
    d = E::V { a: [2], b: d }
    ys[0] = 7
    wok(d, ys)
}
"#),
    // #1390: pola yang mengikat ekor dan `c = r` di lengan yang sama memindahkan ekornya; rantai asal tetap utuh, bentuk
    // yang memakai `r` lagi tetap menyalin, `match` bersarang di lengan tidak menghapus penandanya.
    ("pola memindahkan ekor ke yang dicocokkan", r#"package main
enum L { Isi(int, L), Kosong }
fn jumlah(l: L) -> int { return match l { L::Isi(x, r) => x + jumlah(r), L::Kosong => 0 } }
pub fn main() {
    var d = L::Kosong
    for i in 0..6 { d = L::Isi(i, d) }
    var c = d
    var n = 0
    var jalan = true
    while jalan {
        match c {
            L::Isi(x, r) => { n = n + x
                c = r }
            L::Kosong => { jalan = false }
        }
    }
    wok(n, jumlah(d), jumlah(c))
    var e = d
    match e {
        L::Isi(_, r) => { e = r
            wok(jumlah(r), jumlah(e)) }
        L::Kosong => {}
    }
    var f = d
    var k = 0
    while k < 2 {
        match f {
            L::Isi(x, r) => {
                match r { L::Isi(y, _) => wok("dalam", x, y), L::Kosong => wok("habis") }
                f = r }
            L::Kosong => {}
        }
        k = k + 1
    }
    wok(jumlah(f), jumlah(d))
    var g = d
    var m = 0
    var terus = true
    while terus {
        match g {
            L::Isi(x, r) => {
                match x { 0 => { m = m + 100 }, _ => { m = m + x } }
                g = r }
            L::Kosong => { terus = false }
        }
    }
    wok(m, jumlah(g), jumlah(d))
}
"#),
    // Golongan C sapuan std/ (Yoga): `[]` ke parameter tanpa anotasi memakai jenis elemen situs lain di badan yang
    // sama, selain itu bertag (dulu `[]int`, badan `len(r)` ditolak); `var` modul `[]` yang diisi nilai bertipe tak
    // terbaca jadi bertag; literal dua array berisi jenis lain (`[kol, rupa]`) bertag walau tempatnya bertipe.
    ("[] ke parameter tanpa anotasi, var modul kosong, array berisi jenis lain", r#"
package main
var H = []
fn total(baris) {
    var n = 0
    for _, r in baris { n = n + len(r) }
    return n
}
fn sendiri(baris) {
    var n = 0
    for _, r in baris { n = n + len(r) }
    return n
}
fn isi(o) {
    match o { Option::Some(a) => { H = [a, a] }, Option::None => {} }
    return H
}
fn peta(s) {
    var kol = []
    var rupa = []
    for i, c in s { kol = kol + [i]; rupa = rupa + [str(c)] }
    return [kol, rupa]
}
pub fn main() {
    wok(total([["a", "b"], ["c"]]), total([]))
    wok(sendiri([]))
    wok(isi(Option::Some([1, 2])), len(isi(Option::None)))
    let p = peta("ab")
    wok(p, len(p[0]), p[1][1])
}
"#),
("cabang typeof pasti di lengan match, lengan panik, Option<Option<..>> lewat fungsi", r#"
package main
fn rata(o) {
    match o {
        Some(d) => if typeof(d) == "enum:Option" { d } else { panik("bukan") },
        None => None,
    }
}
fn rata2(o) {
    match o {
        Some(d) => { if typeof(d) == "enum:Option" { return d }
                     panik("bukan") }
        None => None,
    }
}
fn sia(o) { match o { Some(d) => panik("x"), None => None } }
fn id(o) { return o }
pub fn main() {
    wok(rata(Some(Some(5))), rata2(Some(Some("a"))), id(Some(Some(3))))
    wok(tangkap(|| rata(Some(5))).is_err(), tangkap(|| rata2(Some(5))).is_err())
    wok(sia(None), tangkap(|| sia(Some(1))).is_err())
}
"#),
("negasi atas nilai bertag: bulat, pecahan, f32, bukan angka gagal saat jalan", r#"
package main
pub fn main() {
    let a = [1, "x", 2.5, true, -0.0]
    wok(-a[0], -a[2], -a[4])
    let b: f32 = 1.5
    let c = [b, "y"]
    wok(-c[0], [3, 1, 2].map(|x| -x))
    wok(tangkap(|| -a[3]).is_err(), tangkap(|| -a[1]).is_err())
}
"#),
("larik literal dict { .. } berisi jenis lain", r#"
package main
fn f(xs) {
    var n = 0
    for _, d in xs { n = n + len(d) }
    return n
}
pub fn main() {
    let a = [dict { kota: "A", n: 1 }, dict { kota: "B" }]
    wok(a, f([dict { kota: "A", n: 1 }, dict { kota: "B" }]))
}
"#),
("let t = typeof(x) lalu t == \"int\" dilipat per instans", r#"
package main
struct U { pub unit: int }
fn dari(x) {
    let t = typeof(x)
    if t == "int" { return U { unit: x * 100 } }
    if t == "float" { return U { unit: math::round(x * 100.0) as int } }
    panik("bukan angka: " + t)
}
pub fn main() {
    wok(dari(3).unit, dari(1.25).unit)
    wok(tangkap(|| dari("x")).is_err())
}
"#),
("bukan fungsi ke parameter fungsi gagal saat jalan di penjaganya", r#"
package main
fn wajib(nama, v) {
    let t = typeof(v)
    if t != "function" && t != "closure" { panik(nama + ": harus fungsi, dapat `" + t + "`") }
    return true
}
fn terap(f: fn(int) -> int, x) {
    wajib("terap", f)
    return f(x)
}
fn buat(f) {
    wajib("buat", f)
    return |x| f(x) + 1
}
pub fn main() {
    wok(terap(|x| x * 2, 4), buat(|x| x)(1))
    wok(tangkap(|| terap(5, 1)).map_err(|e| (e.baris, e.kolom, e.pesan)))
    wok(tangkap(|| buat("f")).map_err(|e| (e.baris, e.kolom, e.pesan)))
}
"#),
("unwrap_or membaca penerima sebelum argumen yang menulis lokal tertangkap", r#"
package main
pub fn main() {
    var r: Result<string, int> = Ok("halo")
    let ubah = || {
        r = Err(0x41414141)
        return "cadangan"
    }
    wok(r.unwrap_or(ubah()), r)
    var o: Option<int> = Some(10)
    let ganti = || {
        o = None
        return 0
    }
    wok(o.unwrap_or(ganti()), o.unwrap_or(ganti()))
}
"#),
("var modul bertipe fungsi membayangi bawaan murni di loop", r#"
package main
var simpan: []string = []
fn tangkap(s: string) -> int {
    simpan = arr::push(simpan, s)
    return 0
}
var len: fn(string) -> int = tangkap
pub fn main() {
    for i in 0..40 {
        let t = "pesan-" + str(i) + "-abcdef"
        let _ = len(t)
    }
    wok(simpan[0], simpan[1], simpan[39])
}
"#),
("lokal tertangkap closure tidak dimutasi di tempat oleh method/fungsi yang membacanya lewat callback", r#"
package main
struct Box { pub xs: []int }
impl Box {
    fn ubah(self, baca: fn() -> int) -> Box {
        self.xs[0] = 999
        let lama = baca()
        self.xs[1] = lama
        return self
    }
    fn ubah_tuple(self, baca: fn() -> int) -> (Box, int) {
        self.xs[0] = 999
        let lama = baca()
        return (self, lama)
    }
}
fn ubah_fn(b: Box, baca: fn() -> int) -> Box {
    b.xs[0] = 777
    let lama = baca()
    b.xs[1] = lama
    return b
}
pub fn main() {
    var s = Box { xs: [10, 20] }
    let baca = || s.xs[0]
    let jalankan = || { s = s.ubah(baca) }
    jalankan()
    wok(s.xs)
    var t = Box { xs: [10, 20] }
    let baca2 = || t.xs[0]
    let dua = || {
        var n = 0
        t, n = t.ubah_tuple(baca2)
        wok(n)
        t = ubah_fn(t, baca2)
    }
    dua()
    wok(t.xs)
}
"#),
("d = dict::set(d, k, f()) dengan f yang menulis d: d lama disalin dulu", r#"
package main
var d = {"a": 1}
fn ubah() -> int {
    d = {"b": 2}
    return 99
}
pub fn main() {
    d = dict::set(d, "a", ubah())
    wok(dict::has(d, "b"), d["a"])
    var e = {"x": 1}
    let tulis = || {
        e = {"y": 2}
        return 5
    }
    e = dict::set(e, "x", tulis())
    wok(e)
}
"#),
("elemen literal disalin sebelum elemen sesudahnya menulis sumbernya", r#"
package main
var g: []int = [1, 2]
fn ubah_g() -> []int {
    g[0] = 999
    return [3, 4]
}
enum Pasangan {
    Dua([]int, []int),
}
pub fn main() {
    let a = [g, ubah_g()]
    wok(a[0])
    g = [10, 20]
    let d = {"a": g, "b": ubah_g()}
    wok(d["a"])
    var loc: []int = [5, 6]
    let ubah_loc = || {
        loc[0] = 888
        return [0]
    }
    let t = (loc, ubah_loc())
    wok(t.0, [loc, ubah_loc()][0])
    g = [7, 8]
    let e = Pasangan::Dua(g, ubah_g())
    match e {
        Pasangan::Dua(x, _) => wok(x),
    }
}
"#),
("ptr::new dan ptr::set menyalin struct berisi slice sampai ke dalam", r#"
package main
struct Box { pub xs: []int }
pub fn main() {
    var b = Box { xs: [1, 2] }
    let p = ptr::new(b)
    b.xs[0] = 999
    let b2: Box = ptr::get(p)
    wok(b2.xs)
    var arrb: []Box = [Box { xs: [3, 4] }]
    let p2 = ptr::new(arrb)
    arrb[0].xs[0] = 888
    let arrb2: []Box = ptr::get(p2)
    wok(arrb2[0].xs)
    var c = Box { xs: [5] }
    ptr::set(p, c)
    c.xs[0] = 0
    let c2: Box = ptr::get(p)
    wok(c2.xs)
}
"#),
("method tanpa anotasi yang return a, b, dan dibongkar", r#"
package main
struct K { pub n: int }
impl K {
    fn maju(self) { return K { n: self.n + 1 }, self.n }
}
fn f(x) { return x + 1, x * 2 }
pub fn main() {
    var k = K { n: 1 }
    var v = 0
    k, v = k.maju()
    a, b := f(3)
    wok(k.n, v, a, b)
}
"#),
("math::abs atas nilai bertag dipilih dari tagnya", r#"
package main
fn buat() { return dict { n: -4, rata: -2.5 } }
pub fn main() {
    let r = buat()
    wok(math::abs(r["rata"]), math::abs(r["n"]))
    let xs = [1, -2.5, "x"]
    wok(math::abs(xs[1]))
    wok(tangkap(|| math::abs(xs[2])).map_err(|e| e.pesan))
}
"#),
("tulis indeks bersarang lewat field array bertag", r#"
package main
struct M { pub isi: array }
pub fn main() {
    var m = M { isi: [[0, 0], [0, 0]] }
    m.isi[1][1] = 5
    let i = 0
    m.isi[i][1] = "x"
    wok(m.isi)
    var d = M { isi: [{"a": 1}] }
    d.isi[0]["b"] = 2
    wok(d.isi)
}
"#),
("rekursi diri di dalam ekspresi: tipe kembalian dari return lain", r#"
package main
struct K { pub n: int }
impl K {
    fn beda(self, a, b) {
        if a > b { return -self.beda(b, a) }
        return b - a
    }
}
fn beda(a, b) {
    if a > b { return -beda(b, a) }
    return b - a
}
fn beda2(a, b) {
    if a > b {
        let r = beda2(b, a)
        return -r
    }
    return b - a
}
pub fn main() {
    wok(beda(5, 2), beda2(5, 2), K { n: 0 }.beda(5, 2))
}
"#),
("while true tanpa break di ujung fungsi, dan a, k = f(..) atas var k = []", r#"
package main
struct G { pub s: int }
impl G {
    fn bulat(self, n) {
        var g = self
        while true {
            g = G { s: g.s + 1 }
            if g.s > n { return g, g.s }
        }
    }
}
fn f(n) {
    var i = 0
    while true {
        i = i + 1
        if i > n { return i }
    }
}
fn h(n) {
    var i = 0
    loop {
        i = i + 2
        if i > n { return i }
    }
}
fn bagi(xs) { return 1, xs }
pub fn main() {
    wok(f(3), h(3))
    var g = G { s: 0 }
    var u = 0
    g, u = g.bulat(4)
    wok(g.s, u)
    var k = []
    var a = 0
    a, k = bagi([1, 2, 3])
    wok(a, k)
}
"#),
("typeof nilai fungsi: keluarganya pasti, cabang dict/array untuk instans fungsi tidak diturunkan", r#"
package main
fn tulis(v) {
    let t = typeof(v)
    if t == "dict" && len(dict::keys(v)) > 0 { return "dict" }
    if t == "array" && len(v) > 0 { return "array" }
    if typeof(v) == "string" { return "teks " + v }
    return "lain"
}
pub fn main() {
    wok(tulis({"a": 1}), tulis([1]), tulis("x"), tulis(|x| x), tulis(len))
}
"#),
("indeks atas nilai bertag berisi teks, dan var v = nil yang diisi jenis lain", r#"
package main
fn peta(isi) {
    if isi[0] == '[' { return false }
    return str::contains(isi, ": ")
}
fn f(x) {
    var v = nil
    if x == 1 { v = "a" }
    else if x == 2 { v = 5 }
    return [v, x]
}
fn kumpul(n) {
    var hasil = []
    var i = 0
    while i < n {
        var v = nil
        if i % 2 == 0 { v = "g" } else { v = i }
        hasil = hasil + [v]
        i = i + 1
    }
    return hasil
}
pub fn main() {
    let xs = [1, "ab", [7, 8]]
    wok(xs[1][0], xs[2][1])
    let L = [[0, "a: 1", 1, []]]
    wok(peta(L[0][1]))
    wok(f(1), f(2), f(3))
    wok(kumpul(4))
}
"#),
("Result yang paruh Ok-nya berganti jenis antar-return", r#"
package main
struct M { pub isi: array }
fn g(n) {
    if n < 0 { return Err("negatif") }
    return Ok([1.0, 2.0])
}
fn f(n) {
    let h = g(n)
    if h.is_err() { return h }
    return Ok(M { isi: h.unwrap() })
}
pub fn main() {
    wok(f(1), f(-1))
    match f(2) {
        Ok(m) => wok(typeof(m), m.isi),
        Err(e) => wok("gagal", e),
    }
}
"#),
("instans yang pasti panik bertipe Never: pemakai hasilnya tetap terkompilasi", r#"
package main
fn rapat(s) {
    if typeof(s) != "string" { panik("butuh teks") }
    return str::replace(s, " ", "")
}
fn b(s0) {
    let s = str::upper(rapat(s0))
    return len(s)
}
pub fn main() {
    wok(b("a b"), tangkap(|| b(5)).is_err())
}
"#),
("fungsi bernama lewat adaptor tanda tangan tetap function", r#"
package main
fn tambah(x: int) -> int {
    return x + 1
}
pub fn main() {
    let fs = [tambah, |x: int| x + 2]
    wok(typeof(fs[0]), str(fs[0]), typeof(fs[1]))
    let f: fn(int) -> () = tambah
    wok(typeof(f), str(f))
    let g: fn(int) -> () = |x: int| x * 2
    wok(typeof(g), str(g))
}
"#),
("k = arr::concat(k, x) dengan x bertag dari larik campur", r#"
package main
fn ratakan(isi) {
    var keluar = []
    for _, x in isi {
        if typeof(x) == "array" { keluar = arr::concat(keluar, x) }
        else { keluar = arr::push(keluar, x) }
    }
    return keluar
}
pub fn main() {
    wok(ratakan([[1, 2], 3, [4]]), ratakan([1, 2]))
    let xs = [[1, 2], 3]
    var k = [xs[1]]
    k = arr::concat(k, xs[0])
    wok(k)
}
"#),
("literal larik campur dengan panggilan dan elemen tak terbaca", r#"
package main
fn angka(s) { return len(s) > 0 }
fn urai(teks) {
    var keluar = []
    for _, b in str::split(teks, "\n") {
        let k = str::split(b, "\t")
        if len(k) >= 4 && angka(k[1]) {
            keluar = keluar + [[k[0], str::to_int(k[1]), str::to_int(k[2]), arr::join(k[3:], " ")]]
        }
    }
    return keluar
}
fn di_baris(t, p) { return [1, 4] }
fn lapis(teks, kini, kol) {
    var lapisan = [[0, 1, "x"]]
    var temu = []
    for _, k in di_baris(teks, "a") {
        let l = (kini && k == kol) $ "kini" : "cocok"
        temu = temu + [[k, k + 2, l]]
    }
    lapisan = temu + lapisan
    return lapisan
}
pub fn main() {
    wok(urai("/a\t3\t7\tpesan satu\n"))
    let b = ["a", "3"]
    wok([arr::join(b, ":"), str::to_int(b[1])])
    wok(lapis("aa", true, 4))
}
"#),
("field dari nilai bertag berisi struct: indeks, potongan, method, tulis indeks", r#"
package main
struct P { pub baris: []string, pub br: int = 0, pub kol: int = 0, pub urung: array = [] }
struct E { pub berkas: []int, pub aktif: int }
fn rap(p) {
    var x = p
    let n = len(x.baris)
    if x.br >= n { x.br = n - 1 }
    let pj = str::len(x.baris[x.br])
    if x.kol > pj { x.kol = pj }
    x.urung = x.urung + [[x.br, x.kol]]
    if len(x.urung) > 1 { x.urung = x.urung[1:] }
    return x
}
fn ganti(e, p) {
    var x = e
    x.berkas[x.aktif] = p
    return x
}
fn cari(t, pola) { return pola }
pub fn main() {
    let ps = [P { baris: ["ab", "c"], br: 5, kol: 9 }, 1]
    wok(rap(ps[0]))
    let es = [E { berkas: [1, 2], aktif: 1 }, 0]
    wok(ganti(es[0], 9))
    let pola = [cari("x", "b"), 1]
    wok(str::find("abc", pola[0]))
    wok([["fn:k", "a:f"], ""])
}
"#),
("tulis field struct di dalam nilai bertag tetap struct yang sama", r#"
package main
struct P { pub n: int, pub nama: string = "" }
fn ubah(x) {
    var y = x
    y.n = 5
    y.nama = "baru"
    return y
}
fn pakai(p: P) -> int { return p.n * 2 }
pub fn main() {
    let xs = [P { n: 1 }, 0]
    let q = ubah(xs[0])
    wok(q, typeof(q), pakai(q))
}
"#),
("closure dipanggil dengan jenis argumen berbeda di situs berlainan", r#"
package main
fn bungkus(f) {
    return |x| f(x)
}
pub fn main() {
    let m = bungkus(|x| typeof(x))
    wok(m(1), m("1"))
    let n = |x| typeof(x)
    wok(n(1), n("a"), n(2.5))
}
"#),
    ("sepi: pegangan channel dikirim ke luar putaran", "package main\n// pegangan channel dikirim ke luar putaran: tidak boleh dipulihkan\npub fn main() {\n    let luar = make_chan(chan int, 4000)\n    for i in 0..3000 { let c = make_chan(int, 2)\n        c <- i\n        let s = str::repeat(\"q\", 900) + str(i)\n        if len(s) < 5 { wok(\"?\") }\n        luar <- c }\n    var t = 0\n    for _ in 0..3000 { let c = <-luar\n        t += <-c }\n    wok(t)\n}\n"),
    ("sepi: goroutine hidup melewati putarannya", "package main\n// goroutine yang hidup melewati putaran, menyimpan teks putarannya\npub fn main() {\n    let siap = make_chan(int, 100)\n    let tahan = make_chan(int, 0)\n    let hasil = make_chan(string, 100)\n    for i in 0..60 {\n        let s = \"isi-\" + str::repeat(str(i % 10), 40000)\n        spawn { siap <- 1\n            let _ = <-tahan\n            hasil <- str::substr(s, 0, 8) + str(len(s)) }\n        let _ = <-siap\n    }\n    for _ in 0..60 { tahan <- 1 }\n    var a: []string = []\n    for _ in 0..60 { a += [<-hasil] }\n    wok(a.sort())\n}\n"),
    ("sepi: goroutine menulis var modul", "package main\n// goroutine menulis var modul berpenyangga\nvar CATAT: []string = []\nvar D: dict<string, string> = dict::new()\nfn kerja(i: int) {\n    let s = make_chan(int, 1)\n    spawn { CATAT = CATAT + [\"k\" + str(i)]\n        if len(CATAT) > 30 { CATAT = CATAT[20:] }\n        D[\"k\" + str(i % 7)] = str::repeat(\"z\", 5000) + str(i)\n        s <- 1 }\n    let _ = <-s\n}\npub fn main() {\n    var luar = \"\"\n    for i in 0..1500 { kerja(i)\n        luar = CATAT[len(CATAT) - 1] + D[\"k\" + str(i % 7)] }\n    wok(CATAT, len(D), str::substr(luar, 0, 9), len(luar), str::substr(D[\"k3\"], 4998, 6))\n}\n"),
    ("sepi: goroutine masih bekerja sesudah hasilnya diambil", "package main\n// goroutine gagal dan goroutine yang menyusul tamat\nfn f(i: int) -> string { let c = make_chan(string, 0)\n    spawn { let t = str::repeat(\"a\", 3000) + str(i)\n        c <- t\n        let sisa = str::repeat(\"b\", 100) + t\n        if len(sisa) == 0 { wok(\"tidak mungkin\") } }\n    return <-c }\npub fn main() {\n    var akhir: []string = []\n    for i in 0..1500 { let r = f(i)\n        if i % 300 == 0 { akhir += [str::substr(r, 2998, 3)] } }\n    wok(akhir)\n}\n"),
    ("arr::insert membaca tulisan argumen sesudahnya", "package main\nvar A = [1, 2, 3]\nfn ubah() -> int { A[0] = 55; return 9 }\npub fn main() {\n wok(arr::insert(A, 1, ubah()))\n}\n"),
    ("arr::index_of membaca tulisan argumen sesudahnya", "package main\nvar A = [1, 2, 3]\nfn ubah() -> int { A[0] = 55; return 1 }\npub fn main() {\n wok(arr::index_of(A, ubah()))\n}\n"),
    ("dict::set membaca tulisan argumen sesudahnya", "package main\nvar D: dict<string, int> = dict::new()\nfn ubah() -> int { D[\"a\"] = 77; return 5 }\npub fn main() {\n D[\"a\"] = 1\n wok(dict::set(D, \"b\", ubah()))\n}\n"),
    ("dict::get_or membaca tulisan argumen sesudahnya", "package main\nvar D: dict<string, int> = dict::new()\nfn ubah() -> int { D[\"a\"] = 77; return 5 }\npub fn main() {\n D[\"a\"] = 1\n wok(dict::get_or(D, \"a\", ubah()))\n}\n"),
("SIMD load/store dengan indeks dekat i128::MAX ditolak, penanda ditulis bool, main dipanggil ulang", r#"
package main
var n = 0
fn panggil() {
    if n < 2 { main() }
}
fn main() {
    n += 1
    wok("n=", n)
    if n == 1 {
        let xs = [1.0 as f32, 2.0 as f32, 3.0 as f32, 4.0 as f32]
        let idx: i128 = 170141183460469231731687303715884105727
        wok(tangkap(|| f32x4::load(xs, idx - 3)).is_err())
        wok(tangkap(|| i32x4(10, 20, 30, 40).store([1, 2, 3, 4], idx)).is_err())
        var m = f32x4(1.0, 2.0, 3.0, 4.0).lanes_lt(f32x4(2.0, 2.0, 2.0, 2.0))
        m[1] = true
        m[0] = false
        wok(m)
    }
    panggil()
}
"#),
("u128 lawan f128 dibandingkan tepat", r#"
package main
pub fn main() {
    let big: u128 = ((1 as u128) << 120) + 1
    let f: f128 = ((1 as u128) << 120) as f128
    wok(big == f, big > f, f < big, f > big)
    let c: u128 = 5
    wok(c < (5.5 as f128), (5.5 as f128) > c, c == (5.0 as f128))
}
"#),
("argumen yang bisa ditulis argumen sesudahnya disalin dulu: builtin, method, fungsi milik program", r#"
package main
var A = [1, 2, 3]
var D: dict<string, int> = dict::new()
fn ubah() -> int { A[0] = 55; return 9 }
fn ubah_d() -> int { D["a"] = 77; return 5 }
pub fn main() {
    wok(arr::insert(A, 1, ubah()))
    A = [1, 2, 3]
    wok(arr::concat(A, [ubah()]))
    A = [1, 2, 3]
    wok(A.push(ubah()))
    A = [1, 2, 3]
    wok(arr::push(A, ubah()))
    A = [1, 2, 3]
    wok(arr::contains(A, ubah()), A)
    A = [1, 2, 3]
    wok(arr::index_of(A, ubah() - 8), A)
    D["a"] = 1
    wok(dict::set(D, "b", ubah_d()))
    D["a"] = 1
    wok(dict::get_or(D, "a", ubah_d()), D)
    var b = [1, 2]
    let f = || { b[0] = 99
        return 3 }
    wok(arr::push(b, f()), b)
    b = [1, 2]
    wok(arr::insert(b, 0, f()), b)
    b = [1, 2]
    b = b.push(f())
    wok(b)
}
"#),
("argumen ditulis sesudahnya: method atas tangkapan dan fungsi milik program", r#"
package main
var A = [1, 2, 3]
fn ubah() -> int { A[0] = 55; return 9 }
fn sisip(xs, x) { return arr::push(xs, x) }
fn baca(xs, n) { return xs[0] + n }
pub fn main() {
    var b = [1, 2]
    let f = || { b[0] = 99
        return 3 }
    wok(b.insert(0, f()), b)
    b = [1, 2]
    wok(b.push(f()), b)
    wok(sisip(A, ubah()))
    A = [1, 2, 3]
    wok(baca(A, ubah()), A)
}
"#),
("slot f128 dan vektor SIMD beralign 16 saat larik dievakuasi", r#"
struct Wadah {
    pub vs: []f128,
}

fn main() {
    var xs = [f32x4(1.0, 2.0, 3.0, 4.0)]
    var w = Wadah { vs: [1.0 as f128] }
    var tag: string = "1234567"
    let pad = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
    for i in 0..40000 {
        let tmp = pad + pad + pad + pad + str(i)
        if i % 97 == 0 {
            tag = "x" + str(i)
            xs = xs.push(f32x4(1.0, 2.0, 3.0, 4.0))
            w.vs = w.vs.push((i as f128) + 0.5)
        }
        let _ = len(tmp)
    }
    var acc = f32x4(0.0, 0.0, 0.0, 0.0)
    for v in xs { acc = acc + v }
    var sum128: f128 = 0.0
    for v in w.vs { sum128 = sum128 + v }
    wok("align_ok:", len(xs), len(w.vs), acc, sum128, len(tag))
}
"#),
("dict dari ekspresi berefek dihitung sekali: dict::get dan indeks bertingkat atas dict campur", r#"
package main
var C = 0
struct W { pub d: dict<string, int> }
fn f() -> dict<string, int> {
    C += 1
    return {"a": 1}
}
fn m() {
    C += 1
    return {"a": [1, 2], "b": "teks", "c": {"d": 7}}
}
pub fn main() {
    let n = 1
    wok(dict::get(n > 0 $ f() : {"b": 2}, "a"), C)
    wok(dict::get(W { d: f() }.d, "a"), C)
    wok(dict::get(Some(f()).unwrap(), "a"), C)
    wok(dict::get((f(), 1).0, "a"), C)
    wok(dict::get(m(), "b"), C)
    wok(m()["a"][1] + 1, C)
    wok(m()["c"]["d"], C)
    wok(m()["b"][0], C)
    wok((n > 0 $ m() : m())["a"][0], C)
}
"#),
("larik literal di Option/Result/dict: panjangnya bukan bagian tipe", r#"
fn ubah(n: int) -> dict<string, []int> {
    return {"a": [n, 2], "b": [3, 1].sort(), "c": []}
}
pub fn main() {
    let c = true
    wok(Some([1, 2]).unwrap_or([3, 4, 5]))
    wok(c $ Some([1]) : Some([2, 3]))
    wok([[1, 2, 3]].last().unwrap_or([9]))
    let g: Option<[]int> = Some([80])
    wok(Some([80]) == g, Some([80]) != g, Some([1, 2]) == Some([1]))
    let d: dict<string, []int> = {"a": [1, 2], "b": [3].sort()}
    wok(d, ubah(7))
    let t: [2]int = [5, 6]
    var o = Some(t)
    o = Some([1, 2, 3])
    match o { Some(xs) => { wok(xs, len(xs), xs[2]) }, None => { wok("kosong") } }
    let r = c $ Ok(["x"]) : Err([1, 2])
    wok(r)
    var xs = [1, 2]
    let e = {"p": [9], "q": xs}
    xs[0] = 100
    wok(e, xs)
}
"#),
("tangkap atas fungsi beranotasi Option/Result yang belum dipakai di tempat lain", r#"
fn f(n: int) -> Option<[]int> {
    if n > 1 { panik("besar") }
    if n > 0 { return Some([n, 2]) }
    return None
}
fn h(n: int) -> Result<[]string, string> { return n > 0 $ Ok(["a", "b"]) : Err("nol") }
pub fn main() {
    for _, n in [0, 1, 2] {
        match tangkap(|| f(n)) { Ok(v) => { wok(v) }, Err(g) => { wok("galat", g.pesan) } }
    }
    match tangkap(|| h(1)) { Ok(v) => { wok(v) }, Err(g) => { wok(g.pesan) } }
}
"#),
("wadah yang ditulis indeks atau batasnya sendiri dibaca sebelum ditulis", r#"
package main
var G = [1, 2, 3]
var D = {"a": 1}
var LAIN = 0
fn u() -> int {
    G[0] = G[0] + 8
    return 0
}
fn k() -> string {
    D["a"] = D["a"] + 5
    return "a"
}
fn lain() -> int {
    LAIN += 1
    return 0
}
pub fn main() {
    wok(G[u()], G)
    wok(G[u():2], G)
    wok(G[0:2 + u()], G)
    wok(D[k()], D)
    wok(G[lain()], arr::get_or(G, lain(), 5), LAIN)
    var v = [1, 2]
    wok(v[if true { v[0] = 9 0 } else { 0 }], v)
    var t = "abc"
    let ganti = || { t = "xyz"
        return 1 }
    wok(t[ganti()], t)
}
"#),
("sort_by/sort_by_key/himpunan: stabil, urutan panggilan pembanding, jalan cepat sama dengan ==", r#"
package main
pub fn main() {
    let a = [5, 3, 9, 1, 3, 7, 2, 8, 1]
    wok(arr::sort_by(a, |x, y| { wok_("(", x, ",", y, ")")
        return x - y }))
    var p: [](int, int) = []
    var b: []int = []
    var t: []string = []
    for i in 0..40 {
        p += [((i * 7919 + 13) % 7, i)]
        b += [(i * 31) % 12]
        t += ["k" + str((i * 17) % 9)]
    }
    wok(arr::sort_by(p, |x, y| x.0 - y.0))
    wok(arr::sort_by_key(p, |x| x.0))
    wok(arr::unique(b), arr::unique(t))
    wok(arr::union(b, [3, 99, 3]), arr::intersect(b, [5, 3, 77]), arr::difference(b, [5, 3, 77]))
    wok(arr::intersect(t, ["k1", "x"]), arr::difference(t, ["k1", "x"]))
    var c: []float = []
    for i in 0..20 { c += [(i % 3) as float] }
    wok(arr::unique(c), arr::unique([0.0, -0.0]))
    let kosong: []int = []
    wok(arr::sort_by(kosong, |x, y| x - y), arr::union(kosong, b), arr::difference(b, kosong))
}
"#),
("var modul ditulis tanpa disebut namanya: operator, tampilan, default, closure dan fungsi sebagai nilai, spawn", r#"
package main
var G = [1, 2]
struct P { x: int }
impl P {
    fn to_string(self) -> string {
        G[0] = 99
        return "p"
    }
    fn add(self, o: P) -> int {
        G[0] = 99
        return 0
    }
    fn neg(self) -> int {
        G[0] = 99
        return 0
    }
}
fn u() -> int {
    G[0] = 99
    return 0
}
fn satu(x: int) -> int { return u() }
fn bawaan(a = u()) -> int { return a }
fn hof(f: fn(int) -> int) -> int { return [1].map(f)[0] }
fn hof2(f: fn(int) -> int) -> int { return arr::map([1], f)[0] }
fn tidur() -> int {
    sleep(0.05)
    return 0
}
fn baca(a: []int, i: int) -> int { return a[0] + i }
fn tampil(a: []int, p: P) -> int {
    let s = "" + p
    return a[0]
}
fn panggil(a: []int, f: fn(int) -> int) -> int {
    let s = [1].map(f)
    return a[0]
}
fn tunggu(a: []int) -> int {
    sleep(0.05)
    return a[0]
}
fn segar() { G = [1, 2] }
pub fn main() {
    let p = P { x: 1 }
    let h = |x: int| {
        G[0] = 99
        return 0
    }
    let k = satu
    wok(baca(G, len("" + p) - 1))
    segar()
    wok(baca(G, p + p), baca(G, -p))
    segar()
    wok(baca(G, bawaan()))
    segar()
    wok(baca(G, hof(h)))
    segar()
    wok(baca(G, hof2(k)))
    segar()
    wok(baca(G, [1].map(k)[0]))
    segar()
    wok(G + [p + p], G)
    segar()
    wok(G[p + p], arr::get(G, 0))
    segar()
    wok(tampil(G, p), G)
    segar()
    wok(panggil(G, h), G)
    segar()
    wok(panggil(G, k), G)
    segar()
    spawn { u() }
    wok(baca(G, tidur()))
    segar()
    spawn { u() }
    wok(tunggu(G), G)
}
"#),
("var t = param / var t = self mewarisi isinya: pemanggil lain tetap punya salinannya; Option berisi larik campur", r#"
package main
struct T { pub isi: []int, pub j: int }
fn lewat(t0: T, i: int) -> T {
    var t = t0
    t.isi[i] = 7
    return t
}
fn urai(a: []int) -> []int {
    var b = a
    b[0] = 50
    b += [1]
    return b
}
fn dua(a: []int) -> ([]int, int) {
    var b = a
    b[0] = 60
    return (b, 1)
}
fn ganti(a: []int) -> []int {
    var b = a
    b = [9]
    return b
}
fn awal(a: []int) -> []int {
    if len(a) > 5 { return [] }
    var b = a
    b[0] = 70
    return b
}
impl T {
    fn m(self, i: int) -> T {
        var t = self
        t.isi[i] = 8
        t.j += 1
        return t
    }
    fn cabang(self, i: int) -> T {
        var t = self
        if i == 0 { return t }
        t.isi[0] = i
        return t
    }
    fn lain(self) -> T {
        var t = self
        t.isi[0] = 1
        if t.j > 100 { return T { isi: [], j: 0 } }
        return t
    }
}
pub fn main() {
    var x = T { isi: [1, 2, 3], j: 0 }
    let y = x
    let z = lewat(x, 0)
    wok(x, y, z)
    x = lewat(x, 1)
    wok(x, y, z)
    x = x.m(2)
    let w = x.m(0)
    wok(x, y, w)
    x = x.m(0).cabang(0).cabang(5)
    x = x.lain()
    wok(x, y, w)
    var a = [1, 2]
    let b = a
    let c = urai(a)
    a = urai(a)
    a, _ = dua(a)
    wok(a, b, c, ganti(a), awal(a), a)
    let campur = [1, "a", 2, 3]
    let angka = arr::filter(campur, |v| typeof(v) == "int")
    let v: Option<[]int> = arr::chunks(angka, 2).last()
    wok(v, v.unwrap_or([0]))
}
"#),
("closure atas lokal/parameter yang membayangi var modul: tipe hasilnya dari yang membayangi; push larik lain panjang", r#"
package main
var G: f32 = 0.5
var H = 0.5
var T = "modul"
fn z(H: int) -> []int { return [1].map(|v| v + H) }
fn t(T: int) -> int {
    let c = || T
    return c() + 1
}
struct K { x: int }
impl K {
    fn m(self, H: string) -> string {
        let c = |v: int| H
        return c(1)
    }
}
pub fn main() {
    let G: float = 0.123456789012
    let c = |v: int| G
    wok(c(1), c(1) == G, typeof(c(1)))
    wok([1].map(|v| G))
    wok(z(2), t(4), K { x: 1 }.m("a"), H, T)
    let b = true
    wok([[90, 84, 28]].push((b $ [86] : [71, 78])), arr::push([[1, 2]], (b $ [3, 4] : [5])))
}
"#),
("tuple berisi larik literal lawan var modul bertipe slice; dict campur diindeks tiga tingkat", r#"
package main
var G: (int, []int) = (1, [2])
fn campur(k: int) -> dict { return {"n": k, "d": {"x": [k, 7], "y": 2, "s": "ab"}} }
pub fn main() {
    wok((1, [2]) == G, G == (1, [2]), G < (1, [3]), (1, [2, 0]) > G, G != (1, [2, 3]))
    wok(campur(3)["d"]["x"][0], campur(3)["d"]["x"][-1], campur(3)["d"]["s"][1])
    let d = campur(4)
    wok(d["d"]["x"][0], d["d"]["y"])
    let l = {"n": 1, "d": {"x": [5], "y": 2, "z": {"a": 1, "b": "c"}}}
    wok(l["d"], l["d"]["x"], l["d"]["y"] + 1, l["d"]["x"][0] + 1, l["d"]["z"]["b"])
    let e = l["d"]
    wok(e["x"][0] + 1, typeof(e), len(e), l.d.y)
    var u = l
    u["d"]["y"] = "teks"
    wok(u["d"]["y"], u["d"], l["d"]["y"])
}
"#),
("argumen skalar berakar var modul dihitung sekali, sebelum argumen sesudahnya", r#"
package main
var G = [1, 2]
var N = 0
struct P { x: int }
impl P {
    fn add(self, o: P) -> int {
        N += 1
        G[0] = 99
        return 0
    }
}
fn u() -> int {
    N += 1
    G[0] = 99
    return 0
}
fn tiga(a: int, b: int, c: Option<int>) -> string { return str(a) + " " + str(b) + " " + str(c) }
pub fn main() {
    let p = P { x: 1 }
    wok(G[u()], arr::get(G, 0))
    wok(N)
    G = [1, 2]
    wok(G[p + p], arr::get(G, 0))
    wok(N)
    G = [1, 2]
    wok(tiga(N, G[u()], arr::get(G, 0)), N)
    G = [1, 2]
    wok(tiga(N, G[0], Some(u())), N)
}
"#),
    // Satu nama internal per variabel lokal (`src/llvm/nama_lokal.rs`): analisis per nama tidak lagi mencampur dua lokal.
    ("lokal yang membayangi lokal lain dengan tipe lain", r#"package main
fn l(a: []int) -> []int { return a }
pub fn main() {
 var v = l([1])
 if true { var v = 1
 v = 2
 wok(v) }
 wok(arr::insert(v, 0, 5))
}
"#),
    ("nama yang dibayangi di tiap posisi pengikat", r#"package main
var G: int = 7
var T: []string = ["a"]
const K = 3
struct S { pub n: int, pub f: float = 1.5 }
enum E { A, B(int), C { x: int } }
fn tambah(G: int, k: int = G + 1) -> int { return G * 10 + k }
fn bersarang(v: int) -> int {
  fn v2(v: int) -> int { return v * 2 }
  let v = v2(v) + 1
  { let v = "dalam"; wok(v) }
  return v
}
fn pola(e: E) -> string {
  let x = "luar"
  let r = match e { E::A => x, E::B(x) if x > 5 => str(x), E::B(x) => str(-x), E::C { x } => str(x * 100) }
  return r + x
}
fn atau(p: (int, int)) -> int { let a = 9
  return match p { (1, a) | (a, 1) => a, _ => a } }
pub fn main() {
  let v = 1
  let v = v + 1
  let v = str(v) + "!"
  wok(v)
  var G = "bayang"
  G += "an"
  wok(G, tambah(4), tambah(G: 5), tambah(k: 1, G: 2))
  wok(bersarang(5), pola(E::A), pola(E::B(9)), pola(E::B(2)), pola(E::C { x: 4 }), atau((1, 5)), atau((6, 1)), atau((3, 3)))
  let len = |a, b| a + b
  wok(len(2, 3), ::len("abcd"))
  for i in 0..2 { let i = i * 10; wok(i) }
  for i, v in ["p", "q"] { let i = str(i) + v; wok(i) }
  var fs = []
  for i, x in [1, 2, 3] { let x = x * 2; fs = arr::push(fs, |y: int| x + y) }
  for _, f in fs { wok(f(1)) }
  var a = 1
  let g = || { a += 1; let a = "tutup"; a }
  wok(g(), a)
  let S2 = S { n: a }
  let n = S2.n
  { let n = S2; wok(n.n, n.f) }
  wok(n)
  let kali = |G: int, a: int| G * a
  wok(kali(a: 3, G: 4))
  if let_ok(3) { let T = 5.5; wok(T) } else { let T = nil; wok(T) }
  wok(T, K)
  let K = 2
  var l: [2]int
  l[1] = 4
  wok(l, """${v} ${K} ${{ let v = 8; v + 1 }}""")
  var aa = 0
  let (a, b) = (b_awal(), "bb")
  a2, b2 := (a, b)
  wok(a, b, a2, b2)
  let [p, ...q] = [1, 2, 3] else { return }
  let q = q + [p]
  wok(p, q)
  c := make_chan(int, 2)
  c <- 5
  c <- 6
  select { case a := <-c: { wok(a + 1) } }
  var z = 0
  select { case z = <-c: { wok(z) } }
  wok(z, a)
  let hasil = make_chan(int, 3)
  for i in 0..3 { let i = i + 100
    spawn |i: int, hasil: chan int| { hasil <- i * 2; let i = "dalam" } }
  wok(<-hasil + <-hasil + <-hasil)
  defer wok("tunda", v)
  let v = 99
  while aa < 2 { aa += 1; let a = 1; wok(a) }
  let None_ = Some(3)
  match None_ { Some(v) => wok(v), None => wok("kosong") }
  wok(v)
}
fn let_ok(n: int) -> bool { return n > 2 }
fn b_awal() -> int { return -3 }
"#),
    ("bulat lawan pecahan dibandingkan tepat di semua lebar", r#"package main
pub fn main() {
  let f = 9007199254740992.0
  let i: int = 9007199254740993
  let a = 9007199254740993 as u64
  let b = 9007199254740993 as i128
  wok(i == f, a == f, b == f, a > f, b > f, a <= f, f < b, f != a)
  wok(arr::contains([f], i), arr::contains([i], f), arr::contains([a], f), arr::contains([f], b))
  wok(arr::index_of([a], f), arr::index_of([b], f), arr::contains([1, 2], 2.0), arr::contains([1.0, 2.5], 1))
  wok(arr::contains([math::NAN], 1), arr::contains([1.5 as f32], 1), arr::contains([2.0 as f32], 2))
  let k = -9007199254740993 as i128
  wok(k < -9007199254740992.0, k == -9007199254740992.0, k <= -9007199254740993.5, k >= math::NAN, k != math::NAN)
  let z = 0 as u64
  wok(z > -0.5, z == -0.0, z < 0.5, z > -1e300, z < math::INF, 18446744073709551615.0 > z)
}
"#),
    ("literal meminjam var modul yang ditulis field sesudahnya", r#"package main
struct K { pub a: int, pub ys: []int }
struct P { pub ys: []int, pub a: int }
enum E { V { ys: []int, a: int } }
var M: []int = [1, 2]
fn w() -> int { M[0] += 100
 return M[0] }
fn id(a: []int) -> []int { return a }
pub fn main() {
 let s1 = K { a: w(), ...K { a: 0, ys: M } }
 let b = P { ys: M, a: w() }
 let c = (M, w())
 let d = [M, [w()]]
 let e = {"x": M, "y": [w()]}
 let f = (Some(M), w())
 let g = E::V { ys: M, a: w() }
 let h = P { ys: id(M), a: w() }
 let i = K { a: w(), ...(true $ K { a: 0, ys: M } : s1) }
 let k = K { a: w(), ...K { a: 0, ys: id(M) } }
 wok(s1.ys, b.ys, c.0, d[0], e["x"], f.0, h.ys, i.ys, k.ys)
 wok(g)
 wok(M, w(), K { a: w(), ...K { a: 0, ys: M } }, (M, w()))
}
"#),
    ("nilai terbungkus dibaca sebelum argumen sesudahnya menulis asalnya", r#"package main
struct K { pub a: int, pub ys: []int }
struct Q { pub ys: []int, pub a: int = w() }
struct R { pub ys: [][]int, pub a: int }
var M: []int = [1, 2]
var D: dict<string, []int> = {"x": [1]}
fn w() -> int { M[0] += 100
 D["x"][0] += 100
 return M[0] }
fn dua(a: (int, []int), n: int) -> string { return str(a) }
fn tiga(a: [][]int, n: int) -> string { return str(a) }
pub fn main() {
 wok(1, dua((1, M), w()))
 wok(2, tiga([M], w()))
 wok(3, Q { ys: M })
 wok(4, (M[0:2], w()))
 wok(5, ({ M }, w()))
 wok(6, ((if true { M } else { [0] }), w()))
 wok(7, ((match 1 { 1 => M, _ => [0] }), w()))
 wok(8, (arr::take(M, 2), w()))
 wok(9, ([M].last(), w()))
 wok(10, dict { a: w(), ...D })
 wok(11, (D.get("x"), w()))
 wok(12, (Some(M).unwrap_or([0]), w()))
 wok(13, (dict::values(D), w()))
 wok(14, R { ys: [M], a: w() })
 wok(15, [[M], [[w()]]])
 wok(16, (1, M) == (1, [w(), 2]))
 wok(17, [M] + [[w()]])
 wok(18, arr::concat([M], [[w()]]))
 let t = |a: []int| (a, w())
 wok(19, t(M))
 wok(20, (M.map(|x| x), w()))
 let q = (1, M)
 M[0] = 5
 wok(21, q, [(M, w())], ((M, 3), w()))
 wok(22, (M |> arr::first, w()), (Some(M) ?? [0], w()))
 var loc = [1, 2]
 let g = || { loc[0] += 100
 loc[0] }
 wok(23, (Some(loc), g()), K { a: g(), ...K { a: 0, ys: loc } })
}
"#),
    ("nilai buram yang dikotakkan tidak berbagi isi dengan asalnya", r#"package main
struct K { pub ys: []int }
struct T { pub isi: K, pub n: int }
enum E { V([]int), N }
var M: []int = [1, 2]
var B: K = K { ys: [1, 2] }
fn l(a: []int) -> []int { return a }
fn f(q: []int) -> string { let a = [(q, 1), "z"]
 M[0] += 1
 return str(a) }
fn ubah(k: K) -> K { k.ys[0] = 555
 return k }
fn simpan(x) { let y = [x, "z"]
 return y }
pub fn main() {
 var q = l([3, 4])
 let lokal = [(q, 1), "z"]
 q[0] = 99
 wok("lokal", lokal)
 let a = [(M, 1), "z"]
 let b = [K { ys: M }, "z"]
 let c = [Some(M), "z"]
 let d = [B, "z"]
 let e = [E::V(M), "z"]
 let g = {"a": (M, 1), "b": 2}
 var h = {"a": 1, "b": "t"}
 h["c"] = (M, 7)
 var x = nil
 x = (M, 1)
 let s = simpan((M, 3))
 let t = [T { isi: B, n: 1 }, 5]
 let r = f(M)
 var sambung = [1, "a"]
 sambung = sambung + [(M, 1)]
 M[0] = 98
 B.ys[0] = 97
 wok("a", a)
 wok("b", b)
 wok("c", c)
 wok("d", d)
 wok("e", e)
 wok("g", g)
 wok("h", h)
 wok("x", x)
 wok("s", s, r)
 wok("t", t)
 wok("sambung", sambung)
 var k: K = d[0]
 k.ys[0] = 5
 let m = ubah(d[0])
 wok("buka", d, k, m)
 var salin = b
 salin[0] = K { ys: [7] }
 wok("salin", b, salin)
 let u = [(M, 1), "z"]
 wok("sama", u == [(M, 1), "z"], u[0] == (M, 1), a == u)
}
"#),
    ("nilai buram yang dibuka dari kotak lalu ditulis", r#"package main
struct K { pub ys: []int }
struct W { pub k: K }
enum E { V([]int), N }
var G: K = K { ys: [0] }
fn ubah(k: K) -> K { k.ys[0] = 555
 return k }
pub fn main() {
 let d = [K { ys: [1, 2] }, "z"]
 var k: K = d[0]
 k.ys[0] = 5
 wok("let", d, k)
 var k2 = K { ys: [] }
 k2 = d[0]
 k2.ys[0] = 6
 wok("tugas", d, k2)
 G = d[0]
 G.ys[0] = 7
 wok("modul", d, G)
 var w = W { k: d[0] }
 w.k.ys[0] = 8
 wok("field", d, w)
 var a: []K = [d[0]]
 a[0].ys[0] = 9
 wok("elemen", d, a)
 a = a.push(d[0])
 a[1].ys[0] = 10
 wok("push", d, a)
 let m = ubah(d[0])
 wok("arg", d, m)
 var t: (K, int) = (d[0], 1)
 t.0.ys[0] = 11
 wok("tup", d, t)
 var x = nil
 x = K { ys: [3] }
 var k3: K = x
 k3.ys[0] = 12
 wok("nil", x, k3)
 var z = d
 var k4: K = z[0]
 k4.ys = k4.ys.push(1)
 k4.ys[0] = 13
 wok("push2", d, z, k4)
 let c = |q: K| { q.ys[0] = 14
  q }
 wok("closure", c(d[0]), d)
}
"#),
    ("nilai buram dibuka lewat metode, pola, channel, dan for", r#"package main
struct K { pub ys: []int }
impl K { pub fn ganti(self, v: int) -> K { self.ys[0] = v
  return self } }
enum E { V([]int), N }
var A = [K { ys: [1, 2] }, "z"]
fn l(a: []int) -> []int { return a }
fn ambil() -> K { let d = A
 return d[0] }
pub fn main() {
 let d = [K { ys: [1, 2] }, "z"]
 let h = d[0].ganti(20)
 wok("metode", d, h)
 var k = ambil()
 k.ys[0] = 21
 wok("hasil", A, k)
 wok("rantai", ambil().ganti(22), A)
 let e = [E::V(l([1, 2])), "z"]
 var x: E = e[0]
 match x { E::V(ys) => { var zs = ys
   zs[0] = 23
   wok("pola", e, x, zs) }, _ => {} }
 let ada = [Some(l([1, 2])), "z"]
 match ada[0] { Some(ys) => { ys[0] = 24
   wok("pola2", ada, ys) }, _ => {} }
 let t = [(l([1, 2]), 1), "z"]
 var p: ([]int, int) = t[0]
 p.0[0] = 25
 wok("tup", t, p)
 let c = make_chan(K, 1)
 c <- d[0]
 var q = <-c
 q.ys[0] = 26
 wok("chan", d, q)
 let f = {"a": K { ys: [1] }, "b": 1}
 var g: K = f["a"]
 g.ys[0] = 27
 wok("dict", f, g)
 for i, v in d { if i == 0 { var w: K = v
   w.ys[0] = 28
   wok("for", d, w) } }
}
"#),
    ("potongan larik bersarang di dalam Some, Ok, dan Err", r#"
package main
struct S { pub xs: []int }
var U: S = S { xs: [1, 2] }
fn w() -> int { U.xs[0] += 100
 return U.xs[0] }
pub fn main() {
 let a = Some([[1, 2], [3, 4]][0:1])
 wok(a)
 wok(Some([[[1], [2]], [[3], [4]]][0:1]), (Some([[U], [U]][0:1]), w()))
 let b: Result<[][]int, [][]int> = Ok([[1, 2], [3, 4]][1:2])
 let c: Result<[][]int, [][]int> = Err([[5, 6], [7, 8]][0:1])
 wok(b, c, match a { Some(x) => x.push([9]), None => [] })
}
"#),
    ("fungsi tak bertipe dipanggil dengan Option dan Result berisi jenis lain", r#"
package main
fn pas(a, b) { return (a, b) }
fn buka(r) { return match r { Ok(v) => str(v), Err(e) => "galat " + str(e) } }
pub fn main() {
 wok(pas(Some(1), 1), pas(Some("x"), 1), pas(Some([[6]]), 1), pas(Some(Some([5])), 1), pas(Some(Some("y")), 1))
 wok(pas(Some([]), 1), pas(Some(None), 2))
 wok(pas(Ok(1), 1), pas(Err("a"), 1), pas(Ok([]), 1), pas(Ok(None), 1), pas(Err([]), 1), pas(Ok(Some([])), 1))
 wok(buka(Ok(1)), buka(Err("a")), buka(Ok("dua")), buka(Err(3)))
 let n = 4
 wok(buka(Err(n + 1)), buka(Ok(n * 2)), buka(Ok(2.5)), buka(Err([n, 1])), buka(Err(-n)))
}
"#),
    ("arena: indeks dict loop luar dibuat di loop dalam", r#"package main
pub fn main() {
    var total = 0
    for i in 0..300 {
        var d = {"awal": i}
        for k in 0..70 { d["k" + str(k)] = k + i }
        for j in 0..3 {
            let s = "tmp" + str(j)
            total = total + d["k" + str(j + 60)] + len(s)
        }
        total = total + d["k5"] + d["awal"]
    }
    wok(total)
}
"#),
    ("kunci: yang dipegang saat goroutine tamat, dan kunci sementara", r#"package main
pub fn main() {
    let luar = Mutex::new()
    var n = 0
    for i in 0..5000 {
        let m = Mutex::new()
        let s = "isi" + str(i)
        m.lock()
        n = n + len(s)
        if i % 3 != 0 { m.unlock() }
    }
    luar.lock()
    n = n + 1
    luar.unlock()
    let r = tangkap(|| { luar.lock()
        return panik("mati selagi memegang") })
    match r { Ok(_) => wok("ok"), Err(g) => wok(g.pesan) }
    // `tangkap` jalan di goroutine yang sama: kuncinya masih dipegang di sini.
    luar.unlock()
    luar.lock()
    wok("terkunci lagi", n)
    luar.unlock()
}
"#),
    ("ptr: isi struct, larik bertag, dan hitungan bertahan di loop", r#"package main
struct B { pub xs: []string, pub n: int }
fn tambah(p, i) { ptr::update(p, |v| { let b: B = v
  return B { xs: ["a" + str(i), "b" + str(b.n)], n: b.n + 1 } }) }
pub fn main() {
 let n = 30000
 let p = ptr::new(B { xs: ["awal"], n: 0 })
 let q = ptr::new([1, "dua", [3, "empat"]])
 let d = ptr::new(0)
 for i in 0..n { tambah(p, i)
  if i % 1000 == 0 { ptr::set(q, [i, "isi" + str(i), [i, "dalam" + str(i)]]) }
  ptr::inc(d)
  let s = "sampah" + str(i)
  if len(s) == 0 { wok(s) } }
 let b: B = ptr::get(p)
 wok(b.xs[0], b.xs[1], b.n, ptr::get(q), ptr::get(d))
}
"#),
    ("ptr: closure di dalam sel bertahan sesudah loop", r#"package main
struct K { pub f: fn(int) -> string, pub nama: string }
pub fn main() {
 let n = 30000
 let p = ptr::new(nil)
 var t = 0
 for i in 0..n { let k = "nilai-" + str(i)
  if i % 1000 == 7 { ptr::set(p, K { f: |x| k + str(x), nama: "k" + str(i) }) }
  t = t + len(k) }
 for i in 0..n { let k = "lain-" + str(i)
  t = t + len(k) }
 let s: K = ptr::get(p)
 wok(t, s.nama, (s.f)(5))
}
"#),
    ("ptr: sel di-free, di-update bersama, dan gagal di tengah", r#"package main
pub fn main() {
 let a = ptr::new("satu")
 var akhir = a
 for i in 0..5000 { let p = ptr::new([i, "x" + str(i)])
  if i % 2 == 0 { ptr::free(p) } else { akhir = p } }
 wok(ptr::get(a), ptr::get(akhir), ptr::addr(akhir))
 ptr::update(akhir, |v| { ptr::free(akhir)
  return 9 })
 let c = make_chan(int, 3)
 let s = ptr::new(0)
 for i in 0..3 { spawn { for _ in 0..100 { ptr::update(s, |v| { sleep(0)
     return v + 1 }) }
   c <- i } }
 for _ in 0..3 { let _ = <-c }
 wok(ptr::get(s))
 let r = tangkap(|| ptr::update(s, |v| panik("rusak")))
 match r { Ok(_) => wok("ok"), Err(g) => wok(g.pesan) }
 ptr::set(s, "pulih")
 wok(ptr::get(s))
 ptr::free(a)
 wok(ptr::addr(a))
}
"#),
    ("sepi: pegangan di dalam nilai bertag tidak disalin", r#"package main
struct S { pub n: int, pub a: Atomic, pub t: string }
fn baca(s: S) -> string { return s.t + ":" + str(s.a.get()) }
pub fn main() {
 var x = 0
 for i in 0..30000 { let s = S { n: i, a: Atomic::new(i), t: "isi-" + str(i) }
  if i % 10000 == 7 { x = s } }
 wok(baca(x))
}
"#),
    ("sepi: Future dan Task di loop, yang luar masih jalan", r#"package main
var LOG = ""
fn kerja(n: int) -> string { time::sleep(0.0001)
 return "hasil-" + str(n) + str::repeat("x", n % 50) }
pub fn main() {
 let luar = Future::new(kerja, 777)
 var simpan: []string = []
 for i in 0..600 { let f = Future::new(kerja, i)
  let g = Task::spawn(|| "tugas-" + str(i))
  let a = future::await(f)
  let b = task::join(g)
  if i % 300 == 0 { simpan = simpan.push(a + "/" + b)
   LOG = LOG + b } }
 wok(simpan)
 wok(LOG, future::await(luar))
}
"#),
    ("sepi: tangkap di loop, hasil dan galatnya disimpan", r#"package main
fn bagi(a: int, b: int) -> string { if b == 0 { panik("nol pada " + str(a)) }
 return str(a / b) }
pub fn main() {
 var pesan: []string = []
 var ok = ""
 for i in 0..4000 { match tangkap(|| bagi(i * 7, i % 5)) {
   Ok(v) => { if i % 999 == 1 { ok = ok + v + "," } }
   Err(g) => { if i % 1000 == 0 { pesan = pesan.push(g.pesan) } } } }
 wok(ok)
 wok(pesan)
}
"#),
    ("sepi: Mutex, Atomic dan closure di field struct di loop", r#"package main
struct K { pub f: fn(int) -> string, pub nama: string }
pub fn main() {
 let m = Mutex::new()
 let a = Atomic::new(0)
 var akhir = ""
 var fs = [K { f: |x| "awal" + str(x), nama: "n" }]
 for i in 0..3000 { let k = K { f: |x| str(x) + "-" + str(i), nama: "k" + str(i) }
  mutex::lock(m)
  a.add(1)
  mutex::unlock(m)
  let t = m.with_lock(|| "w" + str(i))
  if i % 700 == 3 { akhir = akhir + (k.f)(i) + t + ";"
   fs = fs.push(k) } }
 wok(akhir, a.get())
 for _, k in fs { wok(k.nama, (k.f)(1)) }
}
"#),
    ("larik literal beda panjang: banding dengan ternary, di dalam tuple, didorong ke larik bersarang", r#"
package main
pub fn main() {
    let b = true
    wok([58, 55] < (b $ [19, 5] : [20, 1, 35, 91]), (b $ [1] : [2, 3]) == [1], [1, 2] != (b $ [1, 2] : [3]))
    wok((4, [81, 35]) != (95, [61]), (1, [2]) == (1, [2, 3]), (1, [2]) < (1, [2, 3]), (1, ([1], "a")) == (1, ([1, 2], "a")))
    wok(Some([1, 2]) == Some([1]), [1, 2] < [1, 2, 0], [[1], [2, 3]] == [[1], [2]])
    match [[38]].push([36, 37, 86]).last() {
        Some(q) => { wok(arr::insert(q, 0, 1), len(q)) }
        None => {}
    }
    wok([[1, 2]].push([3]), arr::push([["a"]], ["b", "c"]))
}
"#),
    ("closure yang menulis tangkapannya: dibayangi, jadi nilai, move, dibuat di loop, di goroutine", r#"
package main
struct Titik { pub nama: string, pub isi: []string }
fn panggil(f: fn(int) -> int, n: int) -> int { return f(n) }
fn sampah(n: int) -> int { var t = 0; for k in 0..n { t += len(str::repeat("q", 3000) + str(k)) }; return t }
fn bayang(n: int) {
    var log = "luar"
    let catat = |x: int| { log = "b" + str(x) + str::repeat("z", 40) }
    var kumpul = "-"
    for i in 0..n {
        let log = "dalam" + str(i)
        catat(i)
        if i % 997 == 0 { kumpul = log }
    }
    wok("bayang", log, kumpul)
}
fn jadi_nilai(n: int) {
    var log = "awal"
    let f = |x: int| { log = "n" + str(x) + str::repeat("y", 40); len(log) }
    var t = 0
    for i in 0..n { t += panggil(f, i) }
    wok("nilai", log, t)
}
fn pindah(n: int) {
    var log = "awal"
    let f = move |x: int| { log = log[0:3] + str(x) + str::repeat("m", 40); log }
    var akhir = ""
    for i in 0..n { akhir = f(i) }
    wok("move", log, akhir)
}
fn dalam_loop(n: int) {
    var log = "awal"
    var t = 0
    for i in 0..n {
        let f = |x: int| { log = "d" + str(x) + str::repeat("w", 40) }
        f(i)
        var sini = "s"
        let g = |x: int| { sini = sini + str(x) }
        g(i); g(i + 1)
        t += len(sini) + len(log)
    }
    wok("dalam", log, t)
}
fn larik(n: int) {
    var isi: []string = []
    var peta = {"a": "0"}
    var tk = Titik { nama: "x", isi: [] }
    let tambah = |x: int| {
        isi = isi + ["s" + str(x)]
        if len(isi) > 50 { isi = isi[40:] }
        peta["k" + str(x % 9)] = "v" + str(x)
        tk.nama = "tk" + str(x)
        tk.isi = arr::push(tk.isi, "i" + str(x))
        if len(tk.isi) > 30 { tk.isi = [] }
    }
    for i in 0..n {
        tambah(i)
        isi = isi + ["l" + str(i)]
        if isi[len(isi) - 1] != "l" + str(i) || isi[len(isi) - 2] != "s" + str(i) { wok("SALAH", i, isi) }
    }
    wok("larik", isi, peta, tk.nama, tk.isi)
}
fn balik(n: int) {
    var akhir = "-"
    var kali = 0
    let f = |x: string| { let lama = akhir; akhir = x + str(kali); kali += 1; lama }
    var simpan: []string = []
    for i in 0..n { let s = f("isi" + str(i)); if i % 20011 == 0 { simpan = simpan + [s, akhir] } }
    wok("balik", simpan, kali)
}
fn sarang(n: int) {
    var log = "awal"
    let f = |x: int| { for k in 0..3 { log = "r" + str(x * k) + str::repeat("u", 20) } }
    let h = |x: int| { x + 1 }
    for i in 0..n { for j in 0..2 { f(i + j) }; f(h(i)) }
    let teks = log
    f(7)
    wok("sarang", log, teks)
}
fn param_sama(n: int) {
    var log = ""
    let f = |i: int| { log = "p" + str(i) }
    for i in 0..n { f(i) }
    wok("param", log)
}
fn gorutin(n: int) {
    let c = make_chan(string, 1)
    spawn {
        var log = "g"
        let f = |x: int| { log = "g" + str(x) + str::repeat("h", 30) }
        for i in 0..n { f(i) }
        c <- log
    }
    var log2 = "u"
    let g = |x: int| { log2 = "u" + str(x) + str::repeat("t", 30) }
    for i in 0..n { g(i); if i % 5000 == 0 { time::sleep_ms(0) } }
    wok("gorutin", <-c, log2)
}
pub fn main() {
    let n = 6000
    bayang(n); jadi_nilai(n); pindah(n); dalam_loop(n); larik(n); balik(n); sarang(n); param_sama(n); gorutin(n)
    wok(sampah(10))
}
"#),
    ("closure yang menulis tangkapannya dipanggil langsung: syarat while, di badan loop, larik yang sudah tumbuh, break, return, Option", r#"
package main
struct K { pub nama: string }
fn syarat(n: int) {
    var log = "s"
    var i = 0
    let lagi = |x: int| { log = "w" + str(x) + str::repeat("c", 30); x < n }
    while lagi(i) { i += 1; if len(log) < 30 { wok("SALAH") } }
    wok("syarat", log, i)
}
fn di_badan(n: int) {
    var hasil: []string = []
    for i in 0..n {
        var sini = "m" + str(i)
        var kum: []string = []
        let g = |x: int| { sini = "g" + str(x) + str::repeat("k", 10); kum = kum + [sini] }
        for j in 0..4 { g(i + j) }
        if sini != "g" + str(i + 3) + "kkkkkkkkkk" || len(kum) != 4 || kum[0] != "g" + str(i) + "kkkkkkkkkk" { wok("SALAH", i, sini, kum) }
        if i % 7001 == 0 { hasil = hasil + [sini, kum[1]] }
    }
    wok("badan", hasil)
}
fn dulu(n: int) {
    var isi: []string = []
    for i in 0..10 { isi = isi + ["d" + str(i)] }
    let tambah = |x: int| { isi = isi + ["s" + str(x)]; if len(isi) > 60 { isi = isi[50:] } }
    for i in 0..n { tambah(i) }
    for i in 0..10 { isi = isi + ["e" + str(i)] }
    for i in 0..n { isi = isi + ["f" + str(i)]; tambah(i); if isi[len(isi) - 1] != "s" + str(i) { wok("SALAH", i) } }
    wok("dulu", isi)
}
fn dua(n: int) {
    var a = "a"
    var b = K { nama: "b" }
    let pa = |x: int| { a = b.nama + str(x % 10) }
    let pb = |x: int| { b = K { nama: a[0:1] + str(x % 7) } }
    for i in 0..n { pa(i); if i % 3 == 0 { pb(i) }; if i % 11 == 0 { continue }; if i == n - 2 { break } }
    wok("dua", a, b)
}
fn pulang(n: int) -> string {
    var a = "a"
    let pa = |x: int| { a = "p" + str(x) + str::repeat("l", 20) }
    for i in 0..n { pa(i); if i == n - 5 { return a } }
    return "-"
}
fn opsi(n: int) {
    var o: Option<string> = None
    var t = ("a", 1)
    let f = |x: int| { o = Some("o" + str(x)); t = ("t" + str(x), x) }
    for i in 0..n { f(i); match o { Some(v) => { if v != "o" + str(i) { wok("SALAH", v) } } None => { wok("SALAH") } } }
    wok("opsi", o, t)
}
fn tunda(n: int) {
    var a = "a"
    defer wok("tunda selesai")
    let f = |x: int| { a = "q" + str(x) }
    for i in 0..n { f(i) }
    for _, s in ["x", "y"] { f(len(s)); wok(a) }
}
pub fn main() {
    let n = 6000
    syarat(n); di_badan(n); dulu(n); dua(n); wok(pulang(n)); opsi(n); tunda(n)
}
"#),
("dict yang dibaca sisi kanannya sendiri: campur, bersarang, field struct, json::merge", r#"
package main
fn jalan_s1() { var x = {"a": 1}
 var y = {"a": {"b": 1}}
 var z = {"p": 1, "q": "r"}
 z["c"] = z
 z["d"] = 5
 wok(z)
 var l = [[1], [2]]
 l[0] = l[1]
 l[1][0] = 9
 wok(l, x, y) }
fn jalan_s2() { var z = {"p": 1, "q": "r"}
 var y = z
 y["c"] = z
 z["n"] = 1
 wok(y, z)
 var m = ["a", 1]
 m[0] = m
 m[1] = 7
 wok(m)
 var d = {"k": [1, "x"]}
 d["k"][0] = d["k"]
 wok(d) }
fn g_s3(z: dict) -> dict { var h = z
 h["me"] = h
 h["z"] = 1
 return h }
fn jalan_s3() { var z = {"p": 1, "q": "r"}
 z.c = z
 z["p"] = [z, z]
 wok(z, g_s3(z)) 
 var w = z
 z = dict::set(z, "s", z)
 z["t"] = 3
 wok(z, w) }
fn jalan_n1() { var d = {"a": {"p": {"x": 1}, "q": {"y": 2}}}
 d["a"]["c"] = d["a"]["q"]
 d["a"]["b"] = {"n": len(d["a"]), "z": 7}
 d["b"] = d["a"]
 d["b"]["a"] = d["b"]["q"]
 d["b"]["q"]["w"] = 5
 for k, v in d { for k2, v2 in v { wok(k, k2, v2) } }
 var e = {"m": [1, 2], "z": [3]}
 e["b"] = e["z"].concat(e["m"])
 e["b"][0] = e["b"][1] + len(e)
 e["a"] = e.b
 wok(e) }
struct SN3 { pub d: dict, pub xs: array }
fn jalan_n3() { var s = SN3 { d: {"p": 1, "q": "r"}, xs: [1, "a"] }
 s.d["c"] = s.d
 s.d["a"] = len(s.d)
 s.xs[0] = s.xs
 wok(s)
 var xs = [{"p": 1, "q": "r"}, {"z": 2, "y": "k"}]
 xs[0]["a"] = xs[0]
 xs[1]["b"] = xs
 wok(xs)
 var t = ({"p": 1, "q": "r"}, 3)
 t.0["a"] = t.0
 wok(t) }
struct PJ1 { pub x: int, pub y: string }
fn jalan_j1() { let p = PJ1 { x: 1, y: "a" }
 var e = json::merge(p, {"z": 2, "k": [1]})
 e.z = e
 e.k = [len(str(e))]
 wok(e) }
pub fn main() {
    jalan_s1()
    jalan_s2()
    jalan_s3()
    jalan_n1()
    jalan_n3()
    jalan_j1()
}
"#),
("dict campur diganti seluruhnya, tulis lewat indeks yang memanggil fungsi, arr::insert bertag", r#"
package main
fn jalan_a5() { let xs = [[1, 2], "hi"]
 let a = xs[0]
 wok(arr::insert(a, 1, 99), arr::insert(a, 0, "z")) 
 let b = xs[1]
 wok(tangkap(|| arr::insert(b, 0, 1)).is_err()) }
var a_a5m = [1, 2]
fn ubah_a5m() -> int { a_a5m[0] = 99
 return 3 }
fn jalan_a5m() { let r = arr::insert(a_a5m, 1, ubah_a5m())
 wok("r:", r, "a:", a_a5m) }
var d_a6i = {a: [1, 2], b: "x"}
fn k0_a6i() -> int { return 0 }
fn jalan_a6i() { d_a6i["a"][k0_a6i()] = 42
 var e = {a: [1, 2], b: "x"}
 e["a"][k0_a6i()] = 7
 e["a"][1] = "q"
 wok(d_a6i, e) }
fn jalan_a6l() { var dl = {a: [1, 2], b: "x"}
 wok(dl["a"][0], dl)
 dl = {a: 99, b: "y"}
 wok("dl:", dl, dl["a"], dl.b) 
 dl = {c: 1.5}
 wok(dl, len(dl)) }
var dm_a6m = {a: [1, 2], b: "x"}
fn g_a6m() { dm_a6m = {a: 99, b: "y"} }
fn jalan_a6m() { wok(dm_a6m["a"], dm_a6m)
 g_a6m()
 wok(dm_a6m, dm_a6m["b"]) }
fn jalan_a6s() { var dl = {a: [1, 2], b: "x"}
 wok(len(dl["a"]))
 dl = {a: [3], b: "y"}
 wok(dl["a"][0] + 1, dl) }
fn t_n2(s: string, k: string) -> string { wok_(s + " ")
 return k }
fn v_n2(n: int) -> int { wok_("v_n2 ")
 return n }
var g_n2 = {"a": [1, 2], "b": "x"}
fn jalan_n2() { var d = {"a": {"p": 1, "q": "s"}, "b": "x"}
 d[t_n2("satu", "a")][t_n2("dua", "p")] = v_n2(9)
 wok(d)
 g_n2[t_n2("satu", "a")][v_n2(1)] = v_n2(8)
 wok(g_n2)
 var h = {"z": 1, "b": "x"}
 h[t_n2("k", "a")] = v_n2(len(h))
 wok(h)
 let f = || { h["z"] = [1, "q"]
  h["z"][0] = 5 }
 f()
 wok(h) }
fn jalan_n6() { var d = {"a": 1, "b": "x"}
 for i in 0..3 { d = {"a": i, "b": "y"}
  wok(d["a"] + 1, d.b) }
 d = dict::remove(d, "a")
 wok(d)
 var e = {"a": 1, "b": "x"}
 let ganti = || { e = {"a": [1], "c": "x"} }
 ganti()
 wok(e, len(e["a"]))
 if true { e = {"a": "k"} }
 wok(e["a"] + "!") }
fn v_j2(n: int) -> int { wok_("v_j2 ")
 return n }
fn i_j2(n: int) -> int { wok_("i_j2 ")
 return n }
struct PJ2 { pub x: int, pub y: int }
fn s_j2(k: string) -> string { wok_("s_j2 ")
 return k }
fn jalan_j2() { var t = (1, 2)
 t[i_j2(1)] = v_j2(5)
 wok(t)
 var p = PJ2 { x: 1, y: 2 }
 p["y"] = v_j2(3)
 wok(p) }
pub fn main() {
    jalan_a5()
    jalan_a5m()
    jalan_a6i()
    jalan_a6l()
    jalan_a6m()
    jalan_a6s()
    jalan_n2()
    jalan_n6()
    jalan_j2()
}
"#),
("bongkar tuple ke lokal yang sudah ada tidak mengganti jenisnya", r#"
package main
fn dua_n5(a: []int, n: int) -> ([]int, int) { return (a.push(n), n + 1) }
fn dd_n5(d: dict<string, int>, k: string) -> (dict<string, int>, bool) { return (dict::set(d, k, 1), true) }
fn jalan_n5() { var q = [0]
 var n = 5
 var ok = false
 var m = {"a": 1}
 for i in 0..3 { q, n = dua_n5(q, n)
  m, ok = dd_n5(m, str(i)) }
 wok(q, n, typeof(q), arr::sum(q), m, ok, m["2"] + 1)
 var a = 1
 var b = "x"
 a, b = (b, a)
 wok(a, b) }
fn w_b1(a: []int) -> []int { return a }
fn l_b1(d: dict<string, []int>) -> dict<string, []int> { return d }
fn dua_b1(a: []int, n: int) -> ([]int, int) { return (a, n) }
fn f_b1(a: (int, []int), G1: []int) -> int { return 1 }
fn jalan_b1() {
 var q = w_b1([1])
 var d = l_b1({"k": w_b1(q), "q": q})
 var n = 0
 q, n = dua_b1(q, 1)
 wok(d, q)
}
fn w_b2(a: []int) -> []int { return a }
fn jalan_b2() { let b = true
 wok([1, 2] + (b $ w_b2([3]) : [4])) }
pub fn main() {
    jalan_n5()
    jalan_b1()
    jalan_b2()
}
"#),
    ("#1569: larik yang ditumbuhkan di badan closure (kosong, arr::push, tangkapan, bersarang, elemen campur, `var` modul)", r#"package main
var DASAR = [7]
var G = 5
pub fn main() {
    let f = || {
        var b = [1]
        for i in 0..3 { b = b + [i] }
        return len(b)
    }
    wok(f(), f())
    let luar = "x"
    let g = |n: int, s: string| {
        var a = [s]
        var k = []
        for i in 0..n { a = arr::push(a, luar + str(i)); k = k + [i * G] }
        a += ["akhir"]
        return (a, k)
    }
    wok(g(3, "p"), g(0, "q"))
    let sarang = |n: int| {
        let dalam = |m: int| { var z = [m]; for i in 0..n { z = z + [m + i] }; z }
        var hasil = [dalam(1)]
        hasil = hasil + [dalam(n)]
        hasil
    }
    wok(sarang(2), sarang(3))
    wok([1, 2, 3].map(|x| { var t = [x]; while len(t) < x { t = t + [x * 2] }; len(t) }))
    let campur = |x: int| { var m = [1]; m = m + ["dua"]; if x > 0 { m = m + [2.5] }; m }
    wok(campur(0), campur(1))
    let modul = || { var d = DASAR; d = d + [G]; d }
    wok(modul(), DASAR)
    let tetap = || { var q = [4, 5, 6]; q[1] = 50; q }
    wok(tetap())
}
"#),
    ("#1569: larik yang ditumbuhkan di badan `spawn` dan Future", r#"package main
pub fn main() {
    let c = make_chan([]int, 1)
    spawn {
        var b = [1, 2]
        for i in 0..4 { b = b + [i * 10] }
        c <- b
    }
    wok(<-c)
    let h = Future::new(|| { var b = [0]; for i in 0..3 { b = b + [i] }; b })
    wok(future::await(h))
}
"#),
    ("#1569: lokal yang berganti jenis dan dict yang ditulisi jenis lain di badan closure", r#"package main
pub fn main() {
    let teks = "luar"
    let s = |x: int| { var s = 1; if x > 0 { s = teks }; wok(s, typeof(s)) }
    s(1)
    s(0)
    let g = || { var d = {"a": 1}; d["b"] = "dua"; wok(d) }
    g()
}
"#),
    ("#1568: larik + larik yang elemennya beda panjang (potongan, variabel, bersarang, dikembalikan fungsi)", r#"package main
fn dari_literal() { return [[1, 2], [3, 4]] + [[5]] }
fn dari_potongan(n: int) { return [[1, 2], [3, 4]][0:n] + [[5]] }
fn sama() { return [1] + [2, 3] }
pub fn main() {
    wok([[1, 2], [3, 4]][0:1] + [[5]])
    let a = [[1, 2], [3, 4]]
    wok(a[0:1] + [[5]], a[0:1] + [[5, 6]], a + [[5]], [[1, 2]] + [[5]], [[5]] + a[0:1], a[0:1] + [[]])
    let b = [5]
    let c = [[6], [7, 8, 9]]
    wok(a[0:1] + [b], a[1:2] + c, a[0:1] + c[0:1])
    let d = [[[1, 2]], [[3, 4]]]
    wok(d[0:1] + [[[5]]], d[0:1] + [[[5], [6, 7, 8]]])
    var x = a[0:1]
    x = x + [[5]]
    x += [[6, 7, 8]]
    wok(x, len(x), len(x[1]), x[2][2])
    let y = dari_potongan(1)
    wok(dari_literal(), y, len(y[1]), sama(), a)
}
"#),
    ("lokal berganti jenis lalu dikembalikan (#1583)", r#"package main
struct K { a: int, b: string }
impl K {
    fn f(self, x: int) { var s = self.a
        if x > 0 { s = self.b + str(x) }
        s }
}
fn skalar(x: int) { var s = 1
    if x > 0 { s = "teks" + str(x) }
    s }
fn pulang(x: int) { var s = 1
    if x > 0 { s = 2.5 }
    return s }
fn kamus(x: int) { var d = {"a": 1}
    if x > 0 { d["b"] = "teks" }
    d }
fn larik(x: int) { var a = [1, 2]
    if x > 0 { a[0] = "teks" }
    a }
fn rekursif(x: int) { var s = 0
    if x > 3 { s = "habis" } else { s = rekursif(x + 1) }
    s }
fn ping(x: int) { var s = 0
    if x > 0 { s = "p" + str(pong(x - 1)) }
    s }
fn pong(x: int) { var s = 1
    if x > 0 { s = "q" + str(ping(x - 1)) }
    s }
fn nol() { var s = 7
    if len("ab") == 2 { s = "nol" }
    s }
fn nol_bolak() { var s = 1
    if len("ab") == 3 { s = [nol_balik()] }
    s }
fn nol_balik() { var s = 2
    if len("ab") == 2 { s = str(nol_bolak()) }
    s }
pub fn main() {
    let k = K { a: 3, b: "t" }
    wok(k.f(0), k.f(1))
    wok(skalar(0), skalar(1), typeof(skalar(0)), typeof(skalar(1)))
    wok(pulang(0), pulang(1), kamus(0), kamus(1), larik(0), larik(1))
    wok(rekursif(0), rekursif(9), ping(3), pong(2), nol(), nol_bolak(), nol_balik())
    let g = nol()
    wok([nol(), "x"], g, typeof(g))
    let c = |x: int| { var s = 1
        if x > 0 { s = "teks" }
        s }
    let d = |x: int| { var d = {"a": 1}
        if x > 0 { d["b"] = "teks" }
        d }
    wok(c(0), c(1), d(0), d(1))
}"#),
    ("larik rune campur angka dan teks (#1608)", r#"package main
pub fn main() {
    let c = [['a', 1.5], ['b', 2.5]]
    wok(c, c[0][1], typeof(c[1][0]))
    var d = ['x', 2.5]
    d = d + ['y']
    wok(d, len(d))
    let e = [['a', 1], ['b', 2]]
    let t = ['a', "b", true]
    wok(e, e[1][0], t, typeof(t[0]), typeof(t[1]))
}"#),
    // #1585: indeks sasaran dihitung sebelum wadahnya dipinjam — `--vm` dulu menulis ke wadah LAMA kalau indeksnya menggantinya.
    ("sasaran: indeks yang mengganti wadahnya", "package main\nvar A = [1, 2, 3]\nvar D = {\"a\": {\"x\": 1}}\nfn f() -> int { A = [7, 8, 9]\n return 0 }\nfn k() -> string { D[\"a\"] = {\"x\": 5}\n return \"x\" }\npub fn main() { A[f()] = 42\n wok(A)\n A = [1, 2, 3]\n A[f()] += 10\n wok(A)\n D[\"a\"][k()] += 1\n wok(D)\n var xs = [[1], [2]]\n let ganti = || { xs = [[5], [6]]\n  0 }\n xs[ganti()][0] = 9\n wok(xs)\n xs = [[1], [2]]\n xs[0][ganti()] += 100\n wok(xs) }"),
    ("sasaran: indeks bertingkat yang mengganti wadahnya", r#"package main
struct P { pub isi: []int, pub d: dict }
var A = [[1], [2]]
var D = {"a": {"x": 1}}
var Q = P { isi: [1, 2], d: {"x": 1} }
fn f() -> int { A = [[5], [6]]
 return 0 }
fn k() -> string { D["a"] = {"x": 5}
 return "x" }
fn g() -> int { Q = P { isi: [7, 8], d: {"x": 5} }
 return 0 }
fn h() -> string { Q = P { isi: [7, 8], d: {"x": 5} }
 return "x" }
pub fn main() {
 A[0][f()] = 9
 wok("1", A)
 A = [[1], [2]]
 A[0][f()] += 100
 wok("2", A)
 A = [[1], [2]]
 A[f()][0] += 100
 wok("3", A)
 D["a"][k()] = 9
 wok("4", D)
 D["a"] = {"x": 1}
 D["a"][k()] += 1
 wok("5", D)
 Q.isi[g()] = 9
 wok("6", Q)
 Q = P { isi: [1, 2], d: {"x": 1} }
 Q.isi[g()] += 9
 wok("7", Q)
 Q = P { isi: [1, 2], d: {"x": 1} }
 Q.d[h()] += 9
 wok("8", Q)
 var z = 0
 A = [[1], [2]]
 A[0][f()], z = 3, 4
 wok("9", A, z)
}"#),
    ("sasaran: indeks berefek dihitung sekali, kiri ke kanan", "package main\nvar URUT = \"\"\nfn i(n: int) -> int { URUT = URUT + str(n)\n return n }\npub fn main() { var m = [[1, 2], [3, 4]]\n m[i(1)][i(0)] = i(9)\n m[i(0)][i(1)] += i(5)\n wok(m, URUT) }"),
    // #1586: nama di nilai bawaan field milik berkas struct-nya, bukan lokal di tempat literalnya ditulis.
    ("bawaan field: lokal pemanggil tidak terlihat", "package main\nconst N = 1\nfn dasar() -> int { return N + 10 }\nstruct K { pub a: int = N, pub b: int = dasar(), pub c: [2]int = [N, dasar()] }\nstruct L : K { pub d: int = N * 3 }\nfn buat(N: int) -> K { return K { b: N } }\npub fn main() { let N = 5\n let k = K { }\n wok(k.a, k.b, k.c)\n wok(buat(7).a, buat(7).b)\n let l = L { a: N }\n wok(l.a, l.d)\n let f = || K { a: 2, ...k }\n wok(f().a, f().b, N) }"),
    // #1622: `var` di dalam blok bernilai, ekor blok, lengan `match`, dan `let .. else` ikut dipindai isinya.
    ("jenis isi: var di dalam if, match, dan ekor blok", r#"package main
var G = 0
fn isi(k: int) -> int { let h = if k > 1 { var b = {"a": k}
        b["z"] = "x"
        len(b) } else { var c = {"a": k}
        c["z"] = [c]
        c["y"] = 1
        len(c) }
    return h }
fn lengan(o: Option<int>) -> string { let t = match o { Some(n) => { var b = {"a": n}
            b["z"] = "teks"
            str(b) }, None => { var x = [1, 2]
            x[0] = "nol"
            str(x) } }
    return t }
fn ekor(k: int) -> string {
    if k == 0 { var d = {"n": 1}
        d["m"] = d
        str(d) } else if k == 1 { var x = 1
        x = "satu"
        str(x) } else { match k { 2 => { var y = 2
            y = [y, "dua"]
            str(y) }, _ => { var z = 3.5
            z = "tiga"
            str(z) } } }
}
fn lain(o: Option<int>) -> int {
    let Some(n) = o else { var b = {"a": 1}
        b["k"] = true
        wok("kosong", b)
        return len(b) }
    return n
}
fn kembali(k: int) -> string { return if k > 0 { var b = {"a": 1.5}
        b["b"] = "x"
        str(b) } else { "nol" } }
fn global() { let _ = if G == 0 { var d = dict::new()
        d["a"] = 1
        d["b"] = "dua"
        wok(d)
        1 } else { 2 } }
pub fn main() {
    wok(isi(1), isi(2), lengan(Some(4)), lengan(None))
    for i in 0..4 { wok(ekor(i)) }
    wok(lain(Some(7)), lain(None), kembali(1), kembali(0))
    global()
    { var b = {"a": 1}
        b["z"] = (b, 1)
        wok(b) }
    wok(str(if G == 0 { var q = [1]
        q[0] = "q"
        q } else { ["r"] }))
}"#),
    ("pengikat: variabel loop dan pola yang ditugasi ulang (#1623)", r#"package main
enum P { Isi([]int), Kosong }
fn dua(xs: []int, v: int) -> ([]int, int) { return (xs.push(v), len(xs)) }
fn dorong(p: P) -> P { return match p { P::Isi(xs) => { xs = xs.push(7)
        P::Isi(xs) }, x => x } }
pub fn main() {
    let m = [[45, 88], [1, 2]]
    for i, x in m { x = x.push(i)
        wok(x) }
    for _, x in [[1, 2], [3, 4]] { var w = 0
        x, w = dua(x, 9)
        wok(x, w) }
    for _, x in m { x += [5]
        x = [x[0]]
        x = "teks"
        wok(x) }
    for k, v in {"a": [1, 2]} { v = v.push(3)
        k = k + "!"
        wok(k, v)
        v = "v"
        wok(v) }
    wok(m, dorong(P::Isi([1, 2])), dorong(P::Kosong))
}"#),
    ("pengikat: pola, parameter closure, let mut, dan := yang ditugasi ulang (#1623)", r#"package main
fn dua(xs: []int, v: int) -> ([]int, int) { return (xs.push(v), len(xs)) }
pub fn main() {
    match ([1, 2], 1) { (x, n) => { x = x.push(n)
        n = "n"
        wok(x, n) } }
    if let Some(x) = Some([1, 2]) { x[1] = "b"
        wok(x)
        x = 5
        wok(x) }
    let f = |x| { x = x.push(5)
        x }
    wok(f([1, 2]), f([]))
    let g = |x: []int| { x = "t"
        x }
    wok(g([1, 2]))
    [[1, 2], [3, 4]].each(|x| { x = x.push(5)
        x[0] = "e"
        wok(x) })
    wok([[1], [2]].map(|x| { x = x.push(3)
        x }))
    wok([1, 2, 3].reduce(|a, x| { a = a.push(x * x)
        a }, []))
    let mut x = [1, 2]
    x = x.push(3)
    y := [1]
    y = y.push(2)
    y[0] = "y"
    a, b := [1], 2
    a = a.push(b)
    b = "b"
    z := nil
    z = 3
    d := dict::new()
    d["a"] = 1
    e := {"a": 1}
    e["b"] = "x"
    wok(x, y, a, b, z, d, e)
    for s := []; len(s) < 3; s = s.push(len(s)) { wok(s) }
    for s := [0]; len(s) < 3; { s, _ = dua(s, 4)
        wok(s) }
    for i := 0; i < 2; i += 1 { let c = make_chan([]int, 1)
        c <- [i, i]
        select { case v := <-c: { v = v.push(8)
            wok(v) } } }
    let kawan = [1, 2]
    let t = [kawan].map(|k| { k[0] = 9
        k })
    wok(kawan, t)
}"#),
    ("banding: larik bersarang beda panjang (#1624)", r#"package main
fn pilih(k: bool) -> [][]int { return if k { [[1, 2]] } else { [[1]] } }
pub fn main() {
    let k = len("abc") > 2
    let a = [[1, 2]]
    wok([[1, 2]] == [[1]], [[1, 2]] != [[1, 2]], [[1, 2]] < [[1]], a == [[1], [2]], a == [[1, 2]], [[1], [1, 2]] == [[1], [1, 2]])
    wok([(1, [1, 2])] == [(1, [1])], [(1, [1, 2])] == [(1, [1, 2])], (1, [1, 2]) == (k $ (1, [1]) : (1, [1, 2])))
    wok([(1, [1, 2])] == (k $ [(1, [1])] : [(1, [1, 2])]), [[[1, 2]], [[3]]] == [[[1]], [[3, 4]]], [[1, 2]] == [[]])
    wok([[1, 2]].contains([1]), [[1, 2]].contains([1, 2]), [(1, [1, 2])].contains((1, [1])), arr::contains([(1, [1, 2])], (1, [1, 2])), [[[1, 2]]].contains([[1]]))
    wok(pilih(true) == [[1, 2]], pilih(false) == [[1, 2]], [a[0]] == [[1, 2, 3]], [[1, 2, 3]] == [a[0]])
    wok((k $ (a != [[3]]) : ([[6, 84, 97, 5]] != [[33, 63]])), [[31, 85]].sort() == (k $ [[11, 2, 84], [93, 51]] : [[66, 43, 89, 33]]))
}"#),
    // Stack goroutine 1 MiB: dulu SIGSEGV tanpa laporan; struct berisi `[30000]int` dulu tak selesai dikompilasi (#1627).
    ("larik lokal besar: di goroutine, tangkap, struct, dan main (#1625)", r#"package main
struct K { pub isi: [30000]int, pub n: int }
fn isi(n: int, s, c) -> int {
    var a: [140000]int
    for i in 0..280 { a[i * 500] = n + i }
    s <- 1
    let _ = <-c
    var salah = 0
    for i in 0..280 { if a[i * 500] != n + i { salah += 1 } }
    return salah + a[139999]
}
fn gagal(n: int) -> int {
    var a: [40000]int
    a[n] = n
    if a[n] % 2 == 1 { panik("ganjil " + str(a[n])) }
    return a[n] + a[39999]
}
fn kotak(n: int) -> int {
    var x: [30000]int
    x[7] = n
    var k = K { isi: x, n: n }
    k.isi[7] += 1
    let l = k
    k.isi[7] = 0
    return l.isi[7] + x[7] + k.n
}
pub fn main() {
    let s = make_chan(int, 0)
    let c = make_chan(int, 0)
    let h = make_chan(int, 0)
    for k in 0..4 { spawn { h <- isi(k * 1000, s, c) } }
    for _ in 0..4 { let _ = <-s }
    for _ in 0..4 { c <- 1 }
    for _ in 0..4 { wok(<-h) }
    for i in 0..4 { match tangkap(|| gagal(i)) { Ok(v) => wok(v), Err(g) => wok(g.pesan) } }
    wok(kotak(3))
    var besar: [1200000]int
    besar[1199999] = 5
    wok(besar[1199999] + besar[0])
}"#),
    // Instans generik beda isi (`Some(1)` lawan `Some(1.0)`) dari tempat bertag dulu dijawab `false`; dict lawan bilangan
    // atau dict beda isi ditolak saat kompilasi.
    ("== lintas jenis: instans generik bertag, dict, tuple, enum lawan literal (#1628)", r#"package main
enum E { A(int), B }
struct G<T> { pub v: T, pub xs: []T }
fn a(k: int) { if k == 0 { return Some(1) }
    if k == 1 { return Some(1.0) }
    if k == 2 { return Some("a") }
    if k == 3 { let r: Result<int, string> = Ok(1)
        return r }
    if k == 4 { let r: Result<int, int> = Ok(1)
        return r }
    if k == 5 { return G { v: 1, xs: [2] } }
    if k == 6 { return G { v: 1.0, xs: [2.0] } }
    if k == 7 { let o: Option<int> = None
        return o }
    if k == 8 { let o: Option<string> = None
        return o }
    if k == 9 { return Some([1, 2]) }
    return Some([1.0, 2.0]) }
fn cari(p: dict<string, int>, n: int) -> int { var h = 0
    for i in 0..n { var i = p
        if i == 72 { continue }
        h += 1 }
    return h }
pub fn main() {
    for i in 0..11 { var s = ""
        for j in 0..11 { s = s + (a(i) == a(j) $ "1" : "0") }
        wok(i, s) }
    let d = {"a": 1}
    let m = {"a": 1, "b": "x"}
    let c = dict::remove(m, "b")
    let f = {"a": 1.0}
    let e = {"a": "1"}
    let o = Some(1)
    let r: Result<int, string> = Err("a")
    wok(d == c, d != c, c == d, d == m, d == f, d == e, f == e, d == {"a": 1.5}, d == {"a": 1.0})
    wok(d == 72, 72 == d, d != 2.5, -3 == o, E::A(1) == 1, 1 != E::B, o == 1, o == r, r != o, E::B == o, d == [], d == o)
    wok([d] == [m], [d] == [c], (d, 1) == (c, 1), (o, 1) == (3, 1), (1.5, 2) == (1, 2), (1.0, "a") == (1, "a"), [o] == [3], [d] == [3])
    wok(match o { 3 => "tiga", _ => "bukan" }, match d { 1.5 => "a", _ => "b" }, [d].contains(3), [d].index_of(m))
    wok(cari(d, 3))
}"#),
    ("== atas instans generik beda isi, ditulis langsung (#1628)", r#"package main
struct K<T> { pub v: T }
enum U<T> { Isi(T), Nol }
fn beri(k: bool) -> Option<int> { if k { return Some(1) }
    return None }
pub fn main() {
    let a = Some(1)
    let b = Some("a")
    let c = Some(1.0)
    let r: Result<int, string> = Ok(1)
    let q: Result<int, int> = Ok(1)
    let n: Option<string> = None
    let k = K { v: 1 }
    wok(a == Some("a"), a == Some(1.0), a == Some(1), a == b, a == c, a != c, b == n, n == None, a == None)
    wok(r == Ok("a"), r == Ok(1), r == Err(1), r == q, r == Err("x"), q == Err(2))
    wok(k == K { v: "a" }, k == K { v: 1 }, k == K { v: 1.0 }, [a] == [Some("x")], [a] == [Some(1)], (a, 1) == (Some("q"), 1))
    wok(U::Isi(1) == U::Isi("a"), U::Isi(1) == U::Isi(1), beri(true) == Some(1), beri(false) == None, beri(true) == Some("1"))
    wok(Some([1]) == Some([1.0]), Some([1]) == Some(["a"]), Some(a) == Some(b), {"a": a} == {"a": b}, {"a": a} == {"a": Some(1)})
}"#),
    ("contains: jarum bertag, nil, dan isi generik lain (#1628)", r#"package main
fn t(k: int) { if k == 0 { return "a" }
    if k == 1 { return 2 }
    return [1] }
pub fn main() {
    wok([1, 2].contains(t(0)), [1, 2].contains(t(1)), ["a"].contains(t(0)), [[1]].contains(t(2)), [1].contains(nil))
    wok([Some(1)].contains(Some("a")), [Some(1)].contains(Some(1)), [Some(1)].contains(None), [Some(1), None].contains(None))
    wok([{"a": 1}].contains({"a": "x"}), [{"a": 1}].contains({"a": 1}), [(1, "a")].contains((1, 2)), [(1, "a")].contains((1, "a")))
    wok([[1, 2]].contains([]), [[]].contains([]), [1.5].contains(t(1)), [2.0].contains(t(1)), [()].contains(()))
    let xs = [1, 2, 3]
    wok(xs.contains(t(1)), xs.index_of(t(1)), arr::contains(xs, t(0)))
}"#),
    ("reduce berakumulator larik, dict, dan tuple; closure yang juga menerima []; teks kali bertag (#1630)", r#"package main
fn t(k: int) { if k == 0 { return "ab" }
    return 3 }
fn dorong(a, x) { return a.push(x) }
pub fn main() {
    let xs = [1, 2, 3]
    wok(xs.reduce(|a, x| a.push(x * 2), []), xs.reduce(|a, x| a + [x], [0]), xs.reduce(|a, x| [x, ...a], []))
    wok(["a", "b"].reduce(|a, x| a.push(x), []), ["a"].reduce(|a, x| a.push(x), [1]), arr::fold(xs, [], |a, x| arr::push(a, str(x))))
    wok(["a", "b", "a"].reduce(|a, x| dict::set(a, x, a.get_or(x, 0) + 1), dict::new()))
    wok(["a", "b"].reduce(|a, x| { a[x] = x.len()
        a }, dict::new()))
    wok(xs.reduce(|a, x| { a = a.push(x * x)
        a }, []))
    wok(xs.reduce(|a, x| { let b = a.push(x)
        b.reverse() }, []))
    wok(xs.reduce(|a, x| (a.0 + x, a.1.push(x)), (0, [])))
    wok(xs.reduce(|a, x| [a[0] + x, a[1] * x], [0, 1]))
    wok([[1, 2], [3]].reduce(|a, x| a + x, []), [(1, "a"), (2, "b")].reduce(|a, p| a.push(p.1), []))
    let k = 10
    wok(xs.reduce(|a, x| a.push(x + k), []), xs.reduce(|a, x| a + x, 0), xs.reduce(|a, x| a + str(x), ""), xs.reduce(dorong, []))
    wok([].reduce(|a, x| a.push(x), []), xs.fold([], |a, x| a.push([x])))
    let f = |x| x.push(5)
    let g = |x| x
    let h = |x, y| (x, y)
    wok(f([1, 2]), f([]), g([]), g(["a"]), g([]), h([], 1), h([2], "x"), h(3, []))
    wok("ab" * t(1), t(1) * "xy", t(0) * t(1), t(0) * 2)
    var s = "z"
    s *= t(1)
    wok(s, tangkap(|| "ab" * t(0)).is_err())
}"#),
    // `x == y` atas struct bertag dulu mengabaikan `fn eq` (jawaban salah tanpa suara), `<`/`+`/`-x` ditolak.
    ("operator milik pemakai atas nilai bertag (#1629)", r#"package main
struct T { pub n: int }
impl T { pub fn eq(self, o: T) -> bool { return self.n % 10 == o.n % 10 }
    pub fn cmp(self, o: T) -> int { return o.n - self.n }
    pub fn add(self, o) { if typeof(o) == "string" { return "T+" + o }
        return T { n: self.n + 1 } }
    pub fn mul(self, k: int) -> T { return T { n: self.n * k } }
    pub fn neg(self) -> T { return T { n: 0 - self.n } }
    pub fn not(self) -> string { return "bukan" }
    pub fn bit_not(self) -> int { return self.n + 100 }
    pub fn to_string(self) -> string { return "T" + str(self.n) } }
enum W { Merah, Biru(int) }
impl W { pub fn cmp(self, o: W) -> int { return 1 } }
fn a(k: int) { if k == 0 { return T { n: 1 } }
    if k == 1 { return T { n: 11 } }
    if k == 2 { return 5 }
    if k == 3 { return "s" }
    if k == 4 { return W::Biru(2) }
    return true }
pub fn main() {
    let x = a(0)
    let y = a(1)
    wok(x == y, x != y, x == T { n: 21 }, T { n: 21 } == x, a(2) == x, a(2) == a(2), a(3) == "s", x == T { n: 2 })
    wok(x < y, x > y, x <= y, x >= T { n: 1 }, a(2) < 7, a(3) < "t", a(4) > W::Merah)
    wok(x + "s", x + 1, x + y, a(2) + 1, a(3) + "x", a(3) + 1, "u" + x)
    wok(-x, -a(2), !x, !a(5), ~x, ~a(2), ~a(2) + 1)
    var z = a(0)
    z *= 3
    z += "q"
    wok(z, [x] == [y], (x, 1) == (y, 1))
    var h = 0
    for i in 0..1000 { if a(i % 2) == a(0) { h += 1 }
        if a(2) == i { h += 1 } }
    wok(h)
}"#),
    ("wadah yang ditulisi jenis lain lalu diganti utuh, dan bongkar := yang ditugasi ulang (#1623)", r#"package main
fn dua(k: int) -> ([]int, dict<string, int>) { return ([k], {"a": k}) }
pub fn main() {
    var x = [1, 2]
    x[1] = "b"
    wok(x)
    x = 5
    wok(x)
    var d = {"a": 1}
    d["b"] = "b"
    d["a"] = [1]
    wok(d)
    d = [1]
    wok(d)
    for _, y in [[1, 2], [3]] { y[0] = "y"
        wok(y)
        y = {"n": 1}
        wok(y) }
    a, b := ([1, 2], 1)
    a = a.push(b)
    b = "b"
    wok(a, b)
    c, e := ([1, 2], 1)
    c = [e, "c"]
    e = nil
    wok(c, e)
    p, q := dua(3)
    p = p.push(4)
    q["b"] = 5
    p[0] = "p"
    q = "q"
    wok(p, q)
    var i = 0
    while i < 3 { m, n := dua(i)
        m = m.push(len(n))
        n = m
        wok(m, n)
        i += 1 }
}"#),
    // #1612: penjaga pegangan `ptr::` tidak menuduh `struct Ptr` milik program.
    ("handle: struct Ptr milik program tetap bisa ditulis di samping ptr::", "package main\nstruct Ptr { pub id: int }\npub fn main() {\n    let h = ptr::new(9)\n    var p = Ptr { id: 1 }\n    p.id = 2\n    var d = {\"k\": Ptr { id: 3 }}\n    d[\"k\"].id = 4\n    var q: Ptr = p\n    q.id += 5\n    wok(p.id, d[\"k\"].id, q.id, ptr::get(h))\n}\n"),
    ("reduce lewat fungsi bernama, closure beranotasi, dan nilai fungsi: akumulatornya ikut (#1630)", r#"package main
fn dorong(a, x) { a.push(x) }
fn dorong_int(a: []int, x: int) -> []int { a.push(x) }
fn geser(a: [2]int, x: int) -> [2]int { [a[1], x] }
fn isi(d, x) { d[str(x)] = "s"; d }
fn isi_int(d: dict<int>, x: int) -> dict<int> { d[str(x)] = x; d }
fn pas(a, x) { (a.0 + x, a.1.push(x)) }
fn tambah(a, x) { a + x }
pub fn main() {
    let xs = [1, 2, 3]
    wok(xs.reduce(dorong, []), xs.reduce(dorong, [9]), ["a", "b"].reduce(dorong, []), xs.fold(["z"], dorong))
    wok(xs.reduce(dorong_int, []), xs.reduce(dorong_int, [9]), xs.reduce(geser, [0, 0]), arr::reduce(xs, dorong_int, [1]))
    wok(xs.reduce(isi, dict::new()), xs.reduce(isi, {"a": 1}), xs.reduce(isi_int, dict::new()), xs.reduce(isi_int, {"a": 1}))
    wok(xs.reduce(pas, (0, [])), xs.reduce(tambah, 0) / 2, [[1], [2]].reduce(tambah, []), ["a", "b"].reduce(tambah, ""))
    let f = |a, x| a.push(x)
    let g = |a: []int, x: int| a.push(x)
    wok(xs.reduce(f, []), xs.reduce(g, [7]), xs.reduce(|a: []int, x| a.push(x * 2), []))
    let r = xs.reduce(dorong, [])
    var j = 0
    for _, v in r { j += v }
    wok(len(r), r[0], r[1:], j, xs.reduce(dorong_int, [])[2] + 1)
    fn dalam(a, x) { a + [x * x] }
    wok(xs.reduce(dalam, []), [].reduce(dorong, []), [].reduce(dorong, [1]))
}"#),
    ("reduce lewat fungsi bawaan sebagai nilai (#1630)", r#"package main
pub fn main() {
    let xs = [1, 2, 3]
    wok(xs.reduce(arr::push, []), xs.reduce(arr::push, [5]), xs.fold([], arr::push), [[1], [2, 3]].reduce(arr::concat, []))
    wok(xs.reduce(math::max, 0), xs.fold(9, math::min))
}"#),
    ("turunan di tempat beranotasi induknya: parameter, typeof, tampil (#1651)", r#"package main
struct Induk { pub a: int = 1 }
impl Induk { pub fn m(self) -> int { return self.a }
 pub fn nama(self) -> string { return "induk" } }
struct Anak: Induk { pub b: int = 2 }
impl Anak { pub fn nama(self) -> string { return "anak" } }
struct Cucu: Anak { pub c: string = "c" }
fn proses(p: Induk) -> string { return p.nama() + str(p.m()) + typeof(p) + str(p) }
fn main() { wok(proses(Anak { a: 5 }), proses(Cucu {}), proses(Induk {})) }"#),
    ("turunan di larik beranotasi induk yang tumbuh (#1651)", r#"package main
struct Induk { pub a: int = 1 }
impl Induk { pub fn m(self) -> int { return self.a }
 pub fn nama(self) -> string { return "induk" } }
struct Anak: Induk { pub b: int = 2 }
impl Anak { pub fn nama(self) -> string { return "anak" } }
struct Cucu: Anak { pub c: string = "c" }
fn main() { var xs: []Induk = [Induk {}, Anak { a: 3 }]
 xs = xs + [Cucu {}]
 for _, x in xs { wok(x.nama(), x.a, typeof(x), x) } }"#),
    ("turunan lewat channel dan Option beranotasi induk (#1651)", r#"package main
struct Induk { pub a: int = 1 }
impl Induk { pub fn m(self) -> int { return self.a }
 pub fn nama(self) -> string { return "induk" } }
struct Anak: Induk { pub b: int = 2 }
impl Anak { pub fn nama(self) -> string { return "anak" } }
struct Cucu: Anak { pub c: string = "c" }
fn main() { let c: chan Induk = Chan::new(2)
 c <- Anak { a: 8 }
 c <- Induk {}
 wok(<-c, (<-c).nama()) }"#),
    ("turunan yang diubah di fungsi beranotasi induk, pemanggil tetap (#1651)", r#"package main
struct Induk { pub a: int = 1 }
impl Induk { pub fn m(self) -> int { return self.a }
 pub fn nama(self) -> string { return "induk" } }
struct Anak: Induk { pub b: int = 2 }
impl Anak { pub fn nama(self) -> string { return "anak" } }
struct Cucu: Anak { pub c: string = "c" }
fn proses(p: Induk) -> Induk { var q = p
 q.a = q.a + 1
 return q }
fn main() { let x = Anak { a: 5 }
 wok(proses(x), x) }"#),
    ("turunan: closure beranotasi induk dan method induk sebagai callback (#1651)", r#"package main
struct Induk { pub a: int = 1 }
impl Induk { pub fn m(self) -> int { return self.a }
 pub fn nama(self) -> string { return "induk" } }
struct Anak: Induk { pub b: int = 2 }
impl Anak { pub fn nama(self) -> string { return "anak" } }
struct Cucu: Anak { pub c: string = "c" }
fn main() { let xs = [Anak { a: 3 }, Anak { a: 1 }]
 let f = |p: Induk| p.a * 2
 wok(xs.map(f), arr::map(xs, Induk::m)) }"#),
    ("himpunan atas dua larik berjenis isi beda (#1652)", r#"package main
fn main() {
 let a = [1, 2, 3]
 let b = ["2", 3, 2]
 wok(arr::union(a, b), arr::intersect(a, b), arr::difference(a, b), arr::union(b, a))
}"#),
    ("tulis field di dalam larik campur, berantai (#1653)", r#"package main
struct V { pub x: int = 0 }
struct P { pub v: V = V {} }
struct Q { pub v: V = V {}, pub n: int = 0 }
fn main() { var xs = [P {}, Q {}]
 xs[1].v.x = 4
 xs[0].v.x += 2
 wok(xs) }"#),
    ("tulis field larik di dalam larik campur (#1653)", r#"package main
struct P { pub r: []int = [] }
struct Q { pub r: []int = [], pub n: int = 0 }
fn main() { var xs = [P {}, Q {}]
 xs[1].r = xs[1].r + [4]
 xs[0].r += [2]
 xs[0].r[0] = 8
 wok(xs) }"#),
    ("parameter bertag ditulis, aslinya tetap (#1653)", r#"package main
struct P { pub a: int = 1 }
struct Q { pub a: int = 2, pub b: string = "q" }
fn ubah(x, n) { x.a = n
 return x }
fn main() { let xs = [P {}, Q { a: 3 }]
 for _, x in xs { var y = x
  y.a = 9
  wok(y, ubah(x, 4), x) } }"#),
    ("enum yang berganti varian lalu berganti jenis (#1655)", r#"package main
enum Keadaan { Diam, Jalan(int), Selesai { hasil: string } }
fn langkah(k: Keadaan) -> Keadaan { return match k { Keadaan::Diam => Keadaan::Jalan(1), Keadaan::Jalan(n) => n > 3 $ Keadaan::Selesai { hasil: str(n) } : Keadaan::Jalan(n + 1), k => k } }
fn main() {
 var k = Keadaan::Diam
 var n = 0
 while n < 6 { k = langkah(k)
  n += 1 }
 wok(k)
 var d = Diam
 d = Jalan(4)
 d = Selesai { hasil: "x" }
 wok(d)
 d = nil
 wok(d)
 d = Jalan(2)
 match d { Jalan(n) => wok(n), _ => wok("lain") } }"#),
    ("parameter larik yang tumbuh dan berganti jenis isi (#1655)", r#"package main
fn tambah(xs, x) { xs = xs + [x]
 return xs }
fn normal(x) { if typeof(x) == "string" { x = int(x) }
 return x + 1 }
fn bungkus(x) { if typeof(x) != "array" { x = [x] }
 return x }
fn hitung(n) { var t = 0
 while n > 0 { t = t + n
  n = n - 1 }
 return t }
fn main() {
 wok(tambah([1], 2), tambah(["a"], "b"), tambah([1], "b"))
 wok(normal("4"), normal(5))
 wok(bungkus(1), bungkus([1, 2]), bungkus("a"))
 wok(hitung(10)) }"#),
    ("parameter larik: push, tulis, kosong, urut; closure (#1655)", r#"package main
struct P { pub a: int = 1 }
fn gabung(xs, ys) { for _, y in ys { xs = arr::push(xs, y) }
 return xs }
fn isi(xs, v) { xs[0] = v
 return xs }
fn kosong(xs) { xs = []
 return xs }
fn urut(xs) { var t = xs
 xs = arr::sort(xs)
 return (t, xs) }
fn ulang(s, n) { var asal = s
 while n > 1 { s = s + asal
  n -= 1 }
 return s }
fn dalam(p) { p.a = 5
 p = [p, p]
 return p }
fn main() {
 let a = [3, 1, 2]
 wok(gabung(a, ["x", 2.5]), gabung(a, [7]), a)
 wok(isi(a, 9), a)
 wok(kosong(a), kosong(["a"]), a)
 wok(urut(a), a)
 wok(ulang("ab", 3), ulang([1, 2], 2))
 let p = P {}
 wok(dalam(p), p)
 let f = |xs, x| { xs = xs + [x]
  return xs }
 wok(f([1], 2), f([1, 2, 3], 4))
 let g = |x| { x = str(x) + "!"
  return x }
 wok(g(3))
 let h = |x| { x = [x]
  return len(x) }
 wok(h(3)) }"#),
    ("Option, Result dan rentang yang berganti jenis (#1655)", r#"package main
fn f(o) { o = o.unwrap_or(3)
 return o + 1 }
fn g(r) { if r.is_err() { r = 0 } else { r = r.unwrap() }
 return r }
fn k(n) { n = range(n)
 return n.map(|i| i * i) }
fn main() {
 wok(f(Some(5)), g(Ok(3)), g(Err("a")), k(4))
 var o = Some(5)
 o = o.unwrap_or(3)
 wok(o + 1)
 o = None
 wok(o)
 var x = 1..3
 x = "a"
 wok(x)
 var r: Result<int, string> = Ok(1)
 r = Err("x")
 wok(r)
 var y = 0..4
 y = y.filter(|v| v % 2 == 0)
 wok(y, len(y)) }"#),
    ("rentang sebagai nilai (#1656)", r#"package main
struct K { pub r: []int = [] }
fn jumlah(r) { var t = 0
 for _, x in r { t += x }
 return t }
fn main() {
 let n = 4
 let r = 1..n
 let s = 0..=n
 wok(r, s, len(s), jumlah(r), jumlah(2..5), (0..3).map(|x| x * x), K { r: 1..3 })
 wok([0..2, 1..=2], r == [1, 2, 3], arr::contains(s, 4))
 for i in 5..8 { wok_(i, " ") }
 for _, x in s { wok_(x, " ") }
 wok()
}"#),
    ("pola struct atas larik campur (#1657)", r#"package main
struct Lingkaran { pub r: float = 1.0 }
struct Kotak { pub s: float = 2.0 }
struct Segi { pub a: float = 3.0, pub t: float = 4.0 }
fn luas(b) { return match b { Lingkaran { r } => 3.0 * r * r, Kotak { s } => s * s, Segi { a, t } => a * t / 2.0, _ => 0.0 } }
fn main() {
 let xs = [Lingkaran {}, Kotak {}, Segi {}, Lingkaran { r: 2.0 }]
 var t = 0.0
 for _, b in xs { t += luas(b) }
 wok(t, xs.map(|b| luas(b)))
 for _, b in xs { if let Kotak { s } = b { wok("kotak", s) } }
 let d = {"a": Kotak {}, "b": 3, "c": Segi { a: 1.0, t: 1.0 }}
 for k, v in d { match v { Kotak { s: 2.0 } => wok(k, "dua"), Segi { a, t: 1.0 } => wok(k, a), 3 => wok(k, "tiga"), _ => wok(k, "?") } } }"#),
    ("pola struct atas hasil json::merge (#1657)", r#"package main
import "std/json"
struct P { pub a: int = 1, pub b: string = "b" }
struct Q { pub a: int = 9 }
fn main() {
 let p = P {}
 let m = json::merge(p, {"c": 5, "a": 2})
 let xs = [p, m, Q {}, 3]
 for _, x in xs { match x { P { a, b } => wok("P", a, b), Q { a } => wok("Q", a), _ => wok("lain") } } }"#),
    ("pola struct dan enum generik atas nilai bertag (#1657)", r#"package main
struct G<T> { pub v: T, pub n: int = 0 }
struct H { pub v: int = 7 }
enum E<T> { Isi(T), Dua { a: T, b: int }, Nol }
fn main() {
 let xs = [G { v: 1 }, G { v: "s" }, H {}, G { v: [1, 2], n: 3 }]
 for _, x in xs { match x { G { v: 1 } => wok("satu"), G { v, n } => wok("G", v, n), H { v } => wok("H", v) } }
 let ys = [E::Isi(1), E::Dua { a: "x", b: 2 }, 4, E::Nol]
 for _, y in ys { match y { E::Isi(n) => wok("isi", n), E::Dua { a, b } => wok("dua", a, b), E::Nol => wok("nol"), _ => wok("lain") } } }"#),
    ("pola struct di dalam larik, field privat terlihat seperti acuan (#1657)", r#"package main
struct P { a: int = 1, pub b: int = 2 }
impl P { fn intip(self, x) { return match x { P { a, b } => a + b, _ => 0 } } }
struct Q { pub b: int = 9 }
fn main() {
 let xs = [P {}, Q {}]
 wok(P {}.intip(xs[0]), P {}.intip(xs[1]))
 match xs[0] { P { b } => wok(b), _ => wok("?") }
 match xs[1] { P { a } => wok(a), _ => wok("bukan P") }
 match xs[0] { P { a } => wok(a), _ => wok("?") } }"#),
    ("T::m atas nilai bertag dan sebagai nilai (#1658)", r#"package main
struct Induk { pub a: int = 1 }
impl Induk { fn m(self) -> int { return self.a * 10 }
 fn t(self, k: int) -> int { return self.a + k }
 fn u(self) { self.a = 5
  return self } }
struct Anak: Induk { pub b: int = 2 }
impl Anak { fn m(self) -> int { return -1 } }
struct Lain { pub a: int = 3 }
impl Lain { fn m(self) -> int { return 30 } }
fn ambil(p: Induk) -> int { return p.a + p.m() }
fn main() {
 let xs = [Induk {}, Anak { a: 4 }, Anak {}]
 wok(xs.map(Induk::m), xs.map(|x| x.m()), arr::map(xs, Induk::u))
 for _, x in xs { wok(Induk::m(x), Induk::t(x, 5), ambil(x), Induk::u(x)) }
 let f = Induk::t
 wok(f(Anak {}, 1), f(Induk {}, 2))
 let g = Induk::m
 wok(typeof(g), g(xs[1]))
 let r = tangkap(|| Induk::m([Lain {}, 3][0]))
 wok(r.is_err()) }"#),
    ("satu elemen dan satu kunci dari larik/dict bertag (#1662)", r#"package main
fn main() { let xs = [[1, 2, 3], "teks", [1.5, 2.0], ["a", "b"], [true, false], {"k": 1, "m": 2}, {"k": "v"}, (1, "z"), [[1], [2, 3]]]
 wok(xs[0][1], xs[0][-1], xs[1][2], xs[2][0], xs[3][1], xs[4][1], xs[5]["m"], xs[6]["k"], xs[7][1], xs[8][1][0])
 var i = 2
 wok(xs[0][i], xs[8][i - 1], typeof(xs[0][i]), typeof(xs[3][0])) }"#),
    ("first/last/get/has/len atas larik dan dict bertag (#1662)", r#"package main
fn main() { let xs = [[1, 2, 3], [], ["p", "q"], {"a": 1, "b": 2}, {"a": "t"}, [2.5]]
 wok(xs[0].first(), xs[0].last(), xs[0].get(1), xs[0].get(9), xs[0].get_or(9, 7), xs[0].get_or(9, "lain"), xs[0].get_or(0, nil))
 wok(xs[1].first(), xs[1].last(), xs[1].get(0), xs[2].last(), xs[2].contains("q"), xs[2].contains(3), xs[0].contains(3), xs[0].index_of(3))
 wok(xs[3].get("a"), xs[3].has("a"), xs[3].has("z"), xs[3].get_or("z", 0), xs[4].get("a"), xs[4].get_or("q", 5), xs[5].first())
 wok(xs[0].len(), xs[3].len(), xs[1].is_empty(), xs[4].is_empty(), len(xs[2])) }"#),
    ("match dan ?? atas hasil get bertag (#1662)", r#"package main
fn main() { let xs = [[1, 2, 3], ["a"], {"k": 9}]
 match xs[0].get(1) { Some(v) => wok("ada", v + 1), None => wok("kosong") }
 match xs[1].get(4) { Some(v) => wok("ada", v), None => wok("kosong") }
 let q = xs[2].get("k").unwrap_or(0) + 1
 wok(q, xs[0].first() ?? 5, xs[0].get(1) == Some(2), xs[0].last().is_some())
 for i, x in xs { wok(i, x.len(), typeof(x)) } }"#),
    ("isi larik bertag yang jenisnya tak umum (#1662)", r#"package main
struct K { pub n: int = 1 }
fn main() { let a: []i32 = [1, 2]
 let b: []f32 = [1.5]
 let xs = [a, b, [K {}, K { n: 5 }], [Some(1), None], [(1, "a")]]
 var i = 0
 wok(xs[0][i], xs[1][i], xs[2][1].n, xs[3][i], xs[4][i], xs[4][i][1])
 wok(xs[0].last(), xs[1].first(), xs[2].last(), xs[3].get(1), xs[4].first(), xs[2].len()) }"#),
    ("elemen bertag yang ditulis tidak mengubah asalnya (#1662)", r#"package main
fn ubah(x) { var y = x[0]
 y[0] = 99
 return y }
fn main() { let xs = [[[1, 2], [3]], "s"]
 let z = ubah(xs[0])
 wok(xs, z)
 var p = xs[0][0]
 p = p + [7]
 p[1] = 0
 wok(xs, p)
 var d = {"a": {"b": [1]}, "c": 1}
 var e = d["a"]
 e["b"] = [5]
 wok(d, e) }"#),
    ("fungsi yang mengembalikan larik kosong (#1664)", r#"fn k() { return [] }
fn rek(n) { if n == 0 { return [] } return rek(n - 1) + [n] }
fn rek2(n) { if n == 0 { return [] } var h = rek2(n - 1); h = h.push("n" + str(n)); return h }
fn pilih(b) { if b { return [] } return [1, 2] }
fn main() {
    var a = k(); a = a.push(1); wok(a, len(a))
    wok(rek(4), rek(0), len(rek(3)))
    wok(rek2(3))
    wok(pilih(true), pilih(false), pilih(false)[1] + 1)
    let z = k(); wok(z, len(z), z == [])
    for i, x in rek(3) { wok_(x * 2, "") }
    wok("")
}"#),
    ("elemen larik kosong di dalam larik diisi (#1664)", r#"fn main() {
    var a = [[]]
    a[0] = a[0].push(1)
    a[0] = a[0].push(2)
    a = a.push([3])
    wok(a, len(a[0]))
    var b = [[], []]
    b[1] = b[1] + ["x"]
    wok(b)
}"#),
    ("reduce yang cabangnya beda jenis (#1664)", r#"fn main() {
    let xs = [1, 2, 3, 4]
    wok(xs.reduce(|a, x| if x > 2 { "besar" } else { a }, 0))
    wok(xs.reduce(|a, x| if x > 9 { "besar" } else { a }, 0))
}"#),
    ("larik kosong di dalam tuple diganti (#1664)", r#"fn main() {
    var a = (0, [])
    a.1 = ["x"]
    wok(a, a.1)
    a = (1, ["y", "z"])
    wok(a, len(a.1))
}"#),
    ("tulis lewat dict, field, lalu indeks (#1664)", r#"struct K { pub isi: []int = [] }
fn main() {
    var p = {"k": K { isi: [1, 2, 3] }}
    p["k"].isi[1] = 5
    wok(p["k"].isi, p)
    var q = {"k": K { isi: [1, 2, 3] }, "n": 1}
    q["k"].isi[1] = 5
    wok(q["k"].isi, q["n"])
}"#),
    ("struct berisi banyak wadah disalin utuh (#1665)", r#"struct Ed { pub a: [][]int = [], pub b: []string = [], pub c: dict<string, int> = dict {}, pub d: [][]string = [], pub n: int = 0 }
fn ubah(e) { var f = e; f.a[0][0] = 99; f.b.push("z"); f.c["k"] = 7; f.d[0][0] = "ubah"; f.n = f.n + 1; return f }
fn main() {
    let e = Ed { a: [[1, 2], [3]], b: ["x"], c: {"k": 1}, d: [["p", "q"], []], n: 4 }
    let g = ubah(e)
    wok(e.a, e.b, e.c, e.d, e.n)
    wok(g.a, g.b, g.c, g.d, g.n)
    var xs = [e, g]
    var ys = xs
    ys[0].d[0][1] = "ys"
    wok(xs[0].d, ys[0].d, xs[1].d == ys[1].d)
}"#),
    ("larik hasil arr::concat mengisi dict (#1664)", r#"package main

pub fn main() {
var d = {"a": [], "b": 1}
 for i in 0..4 { d["a"] = d["a"].push(i) }
 let e = d
 d["a"] += [7]
 d.a = d.a + [8]
 d["a"] = arr::concat(d["a"], ["x", nil])
 wok(d, e, len(d["a"]))
}"#),
    ("field struct ditulis lewat kunci dari variabel (#1666)", r#"struct P { pub x: int = 1, pub s: string = "a", pub f: float = 0.5, pub xs: []int = [], priv: int = 3 }
fn v(n) { wok_("v "); return n }
fn s(k) { wok_("s "); return k }
fn main() {
    var p = P {}
    p[s("x")] = v(3)
    let k = "s"
    p[k] = "halo"
    p[s("x")] += 4
    p[k] += "!"
    let l = "xs"
    p[l] = [1, 2]
    p[l] += [3]
    wok(p.x, p.s, p.xs)
    let q = p
    p[s("f")] = 2.5
    wok(p.f, q.f)
    var d = {"a": P {}}
    d["a"][k] = "dalam"
    wok(d["a"].s)
    match tangkap(|| { var r = P {}; r[s("zz")] = 1; r }) { Ok(x) => wok("ok"), Err(g) => wok(g.baris, g.pesan) }
    match tangkap(|| { var r = P {}; r[s("priv")] = 1; r }) { Ok(x) => wok("ok"), Err(g) => wok(g.baris, g.pesan) }
}"#),
    ("isi tuple berganti jenis (#1667)", r#"fn f() { return (3, [9]) }
fn main() {
    var a = (0, [1])
    let xs = ["p", "q"]
    a.1 = ["x"]
    wok(a, a.1[0] + "!", a.0 + 1)
    a.1 = xs
    wok(a, len(a.1))
    a = (5, [true])
    wok(a)
    var b = (1, 2)
    b.0 = "satu"
    wok(b, b.0 + "!", b.1 + 1)
    b[0] = 2.5
    wok(b, typeof(b.0), typeof(b.1))
    var c = f()
    c.1 = c.1 + [4]
    wok(c)
    var d = (1, (2, [3]))
    d.1 = ("dua", [4, 5])
    wok(d)
    for i in 0..3 { a.1 = a.1 + [i]; b.0 = i }
    wok(a, b)
}"#),
    ("literal negatif `as i128` (#1668)", r#"fn main() {
    wok(170141183460469231731687303715884105727 as i128)
    wok(-170141183460469231731687303715884105727 as i128)
    wok(-170141183460469231731687303715884105728 as i128)
    wok(-9223372036854775809 as i128, -5 as i128, -128 as i8)
    let k: i128 = -170141183460469231731687303715884105728
    wok(k == (-170141183460469231731687303715884105728 as i128))
    wok((-9223372036854775809 as i128) + 1)
    match tangkap(|| -300 as i8) { Ok(v) => wok(v), Err(g) => wok(g.baris, g.pesan) }
    match tangkap(|| -1 as uint) { Ok(v) => wok(v), Err(g) => wok(g.baris, g.pesan) }
}"#),
    ("hasil fungsi tanpa anotasi lewat nilai fungsi (#1669)", r#"package main
fn dua(a: int) { a * 2 }
fn cetak(a: int) { wok("cetak", a) }
fn kosong(a: int) {}
fn teks(a: int) { if a > 1 { return "besar" }
 return "kecil" }
fn rek(n: int) { if n == 0 { return 0 }
 return n + rek(n - 1) }
fn ambil() { let g = dua
 return g(21) }
fn ekor() { let g = dua
 g(4) }
fn tambah() { let g = dua
 let h = g(21)
 return h + 1 }
fn diam() { let g = cetak
 return g(1) }
fn hampa() { let g = kosong
 return g(1) }
fn kata() { let g = teks
 return g(3) + "!" }
fn turun() { let g = rek
 return g(4) }
fn main() {
 wok(ambil(), ekor(), tambah())
 wok(diam(), hampa())
 wok(kata(), turun())
 wok(typeof(ambil()), typeof(diam()), typeof(kata()))
}"#),
    ("nilai fungsi di larik, dict, cabang, dan argumen (#1669)", r#"package main
fn dua(a: int) { a * 2 }
fn tiga(a: int) { a * 3 }
fn hitung() { var fs = []
 fs = fs + [dua]
 fs = fs.push(tiga)
 var n = 0
 for _, f in fs { n = n + f(5) }
 return n }
fn pilih(b: bool) { let g = b $ dua : tiga
 return g(7) }
fn ganti() { var g = dua
 let a = g(1)
 g = tiga
 return a + g(1) }
fn simpan() { let d = {"x": dua}
 return d["x"](6) }
fn larik() { let xs = [dua, tiga]
 return xs[1](6) }
fn lanjut() { let g = dua
 let h = g
 return h(h(2)) }
fn antar(f: fn(int) -> int) { return f(8) }
fn lewat() { let g = dua
 return antar(g) }
fn main() { wok(hitung(), pilih(true), pilih(false), ganti())
 wok(simpan(), larik(), lanjut(), lewat()) }"#),
    ("nilai fungsi lewat method, HOF, closure, dan fungsi lain (#1669)", r#"package main
struct P { pub x: int = 5 }
impl P { fn nilai(self) { self.x * 2 }
 fn tambah(self, n: int) { return self.x + n } }
fn dua(a: int) { a * 2 }
fn genap(a: int) { a % 2 == 0 }
fn jumlah(a: int, b: int) { a + b }
fn lewat_metode() { let g = P::nilai
 return g(P {}) }
fn lewat_metode2() { let g = P::tambah
 return g(P { x: 7 }, 3) }
fn lewat_map() { let g = dua
 return [1, 2, 3].map(g) }
fn lewat_filter() { let g = genap
 return arr::filter([1, 2, 3, 4], g) }
fn lewat_fold() { let g = jumlah
 return arr::fold([1, 2, 3], 0, g) }
fn lewat_closure() { let g = dua
 let h = |x: int| g(x) + 1
 return h(4) }
fn silang_a(n: int) { let g = silang_b
 if n <= 0 { return 0 }
 return 1 + g(n - 1) }
fn silang_b(n: int) { let g = silang_a
 if n <= 0 { return 0 }
 return 1 + g(n - 1) }
fn pabrik() { return dua }
fn lewat_pabrik() { let g = pabrik()
 return g(9) }
fn beda(a: int) { if a > 0 { return 1 }
 return "nol" }
fn lewat_beda() { let g = beda
 return [g(1), g(0)] }
fn main() {
 wok(lewat_metode(), lewat_metode2())
 wok(lewat_map(), lewat_filter(), lewat_fold(), lewat_closure())
 wok(silang_a(5), lewat_pabrik(), lewat_beda())
}"#),
    ("fungsi di field, larik, dan dict bertag dipanggil (#1670)", r#"package main
struct P { pub f: _ = nil, pub n: int = 3 }
enum E { A(int), B }
fn dua(a: int) { a * 2 }
fn en(a: int) { E::A(a) }
fn ops(a: int) { if a > 0 { Some(a) } else { None } }
fn tutup(a: int) { |z| z + a }
fn teks(a: int, b: string) -> string { return b + str(a) }
fn diam(a: int) { wok("diam", a) }
fn main() {
 let p = P { f: dua }
 wok((p.f)(21))
 var l = []
 l = l + [en]
 l = l + [ops]
 wok(l[0](5), l[1](5), l[1](0))
 var m = []
 m = m + [tutup]
 let h = m[0](5)
 wok(h(1), typeof(h))
 var c = [dua, 7, "x"]
 wok(c[0](4), c[1], c[2])
 let d = {"a": dua, "b": teks, "n": 1}
 wok(d["a"](6), d["b"](6, "t"))
 let q = P { f: diam }
 let u = (q.f)(1)
 wok(typeof(u))
 let r = P { f: |x| x + 100, n: 9 }
 wok((r.f)(r.n))
 var g = P { f: dua }
 g.f = teks
 wok((g.f)(1, "z"))
}"#),
    ("fungsi bertag lewat let, parameter, HOF, dan |> (#1670)", r#"package main
struct P { pub f: _ = nil }
fn dua(a: int) { a * 2 }
fn genap(a: int) -> bool { return a % 2 == 0 }
fn jumlah(a: int, b: int) -> int { return a + b }
fn isi(xs: []int) { xs.push(9) }
fn panggil(f, a) { return f(a) }
fn main() {
 var l = []
 l = l + [dua]
 let g = l[0]
 wok(g(5))
 wok(panggil(l[0], 6))
 let p = P { f: dua }
 let h = p.f
 wok(h(7))
 wok([1, 2, 3].map(p.f))
 let q = P { f: genap }
 wok([1, 2, 3, 4].filter(q.f))
 let r = P { f: jumlah }
 wok([1, 2, 3].reduce(r.f, 0))
 let s = P { f: isi }
 let xs = [1, 2]
 wok((s.f)(xs), xs)
 wok(5 |> h)
 wok(terap(p.f, [8]))
 for _, f in l { wok(f(1)) }
 match p.f { nil => wok("kosong"), k => wok(k(10)) }
}"#),
    ("math:: atas f32 menjawab f32, dua argumen (#1671)", r#"package main
fn main() {
 let a: f32 = 3.0
 let b: f32 = 0.7
 let n = 2
 let d = 0.1
 wok(typeof(math::pow(a, b)), math::pow(a, b), typeof(math::pow(a, n)), math::pow(a, n), typeof(math::pow(n, a)), typeof(math::pow(a, d)))
 wok(typeof(math::hypot(a, b)), math::hypot(a, b), typeof(math::hypot(a, d)), math::hypot(a, d), typeof(math::hypot(a, n)))
 wok(typeof(math::atan2(a, b)), math::atan2(a, b), typeof(math::atan2(n, b)), typeof(math::atan2(b, d)))
 wok(typeof(math::copysign(a, b)), math::copysign(a, b), typeof(math::copysign(a, -1)), typeof(math::copysign(a, d)), typeof(math::copysign(d, a)))
 wok(typeof(math::sign(a)), math::sign(a), typeof(math::sign(d)), typeof(math::sign(n)))
 wok(typeof(math::max(b, d)), math::max(b, d), typeof(math::min(b, d)), math::min(b, d))
 wok(typeof(math::max(b, a)), math::max(b, a), typeof(math::max(b, n)), math::max(b, n), typeof(math::max(a, n)), math::max(a, n))
 wok(typeof(math::min(d, a)), math::min(d, a), typeof(math::min(n, b)), math::min(n, b))
 wok(typeof(math::clamp(a, 0, 1)), math::clamp(a, 0, 1), typeof(math::clamp(a, d, 2.5)), math::clamp(a, d, 2.5), typeof(math::clamp(b, d, 2.5)), math::clamp(b, d, 2.5))
}"#),
    ("math:: atas f32 lewat closure dan fungsi (#1671)", r#"package main
fn akar(x) { math::sqrt(x) }
fn main() {
 let a: f32 = 3.0
 let d = 3.0
 let f = || math::sqrt(a)
 wok(typeof(f()), f())
 let g = |x: f32| math::sin(x)
 wok(typeof(g(a)), g(a))
 let h = |x: float| math::sin(x)
 wok(typeof(h(d)), h(d))
 let k = || math::pow(a, 2)
 wok(typeof(k()), k())
 let m = || math::max(a, 9.5)
 wok(typeof(m()), m())
 wok(typeof(akar(a)), akar(a), typeof(akar(d)), akar(d), typeof(akar(4)), akar(4))
 let xs: []f32 = [1.0, 2.0]
 let ys = xs.map(|x| math::exp(x))
 wok(typeof(ys[0]), ys)
 let zs = [math::sqrt(a), math::cos(a)]
 wok(typeof(zs[0]), zs)
 let u = || math::floor(a)
 wok(typeof(u()), u())
 let t = true $ math::sqrt(a) : a
 wok(typeof(t), t)
}"#),
    ("clamp bulat dan pecahan menjawab argumen aslinya (#1671)", r#"package main
fn main() {
 let x = 5.5
 let n = 3
 wok(math::clamp(x, 0, 1), math::clamp(0.5, 0, 1), math::clamp(-2.0, 0, 1))
 wok(math::clamp(x, n, 4), math::clamp(n, 0.5, 2.5), typeof(math::clamp(x, 0, 1)), typeof(math::clamp(0.5, 0, 1)))
 let a: f32 = 0.5
 wok(math::clamp(a, 0, 1), typeof(math::clamp(a, 0, 1)), math::clamp(a, 0.6, 1.0), typeof(math::clamp(a, 0.1, 1.0)))
 wok(math::clamp(7, 1, 5), math::clamp(0.25, 0.0, 1.0))
}"#),
    ("match sebagai pernyataan, lengan berbeda jenis (#1672)", r#"package main
fn buat(o) {
 var x = 1
 match o { Some(y) => { x = y }, _ => 0 }
 return x
}
fn ekor(o) { match o { Some(y) => { wok("ada", y) }, _ => 0 } }
fn dalam(n: int) {
 for i in 0..n {
  match i { 0 => "nol", 1 => { continue }, 2 => match n { 3 => { wok("tiga") }, _ => 4.5 }, _ => { return "keluar" } }
  wok(i)
 }
 return "habis"
}
fn main() {
 wok(buat(Some(4)), buat(None))
 ekor(Some(2))
 ekor(None)
 wok(dalam(2), dalam(3), dalam(5))
 var log = []
 match 3 { 3 => log.push("a"), _ => { log = [] } }
 match "k" { "k" => { log = log + ["b"] }, _ => nil }
 wok(log)
 if len(log) > 0 { match len(log) { 1 => { log = [] }, _ => "x" } } else { 7 }
 wok(len(log))
 let t = match 1 { 1 => { wok("isi") }, _ => 0 }
 wok(t, typeof(t))
}"#),
    ("cabang tanpa nilai bertemu cabang bernilai (#1672)", r#"package main
fn cek(x) { if x > 0 { wok("plus") } else { x * 2 } }
fn urus(o) { match o { Some(v) => { wok("v", v) }, None => "kosong" } }
fn dua(a) { a * 2 }
fn main() {
 let a = cek(1)
 let b = cek(-4)
 wok(a, b, typeof(a), typeof(b))
 wok(urus(Some(1)), urus(None))
 match 1 { 1 => dua, _ => 0 }
 let t = 3 > 2 $ wok("t") : 8
 wok(t)
 match [1, 2] { [a, b] => { let a = a + b
 wok(a) }, _ => nil }
 wok(a)
 match 4 { n if n > 3 => { n }, _ => { } }
 var s = 0
 for i in 0..5 { match i { 0 | 1 => { s += 1 }, 2..=3 => s, _ => { break } } }
 wok(s)
}"#),
    ("ekor main berupa match tanpa Err (#1672)", r#"package main
fn main() {
 var x = 1
 wok("mulai")
 match x { 1 => { x = 2 }, _ => 0 }
}"#),
    ("literal dict berfield, enum dan Option masuk wadah (#1673)", r#"package main
enum E { A, B(int) }
var G = [1, 2]
var H = {"a": 1}
fn ubah() { G[1] = E::B(4)
 H["b"] = Some(3) }
fn main() {
 ubah()
 wok(G, H)
 var l = [1.5, 2.5]
 l[1] = None
 wok(l)
 var d = {"x": [1]}
 d["x"][0] = E::A
 wok(d)
 var e = dict { a: 1, b: "dua" }
 e["b"] = [1]
 e["c"] = 9
 wok(e)
 var f = dict { q: [1] }
 f["q"] = f["q"].push(2)
 wok(f, len(f["q"]))
 var g = dict { }
 g["z"] = 1
 g["y"] = "w"
 wok(g)
}"#),
    ("larik kosong sebagai jenis lama dan baru (#1673)", r#"package main
fn main() {
 var a = []
 for i in 0..3 { a = a + [i] }
 wok(a)
 a = "habis"
 wok(a)
 var b = []
 b = [1, 2]
 b = b.push(3)
 wok(b, len(b))
 var c = {"k": 1}
 c = []
 c = c.push("t")
 wok(c)
 var t = (1, [2])
 t = []
 wok(t)
 var s = []
 s = ["a"]
 s = s + ["b"]
 wok(s[1])
 var o = Some(1)
 o = []
 wok(o)
}"#),
    ("isi tuple di dalam larik berganti jenis (#1673)", r#"package main
fn main() {
 var m = [(1, 2), (3, 4)]
 m[0].0 = "z"
 m[1].1 = 9
 wok(m, m[0].0, m[1])
 for i, p in m { wok(i, p.0, p.1) }
 var n = {"a": (1, "x")}
 n["a"].1 = 5
 wok(n)
 var q = [[(1, 2)]]
 q[0][0].1 = [7]
 wok(q)
 var r = [(1, (2, 3))]
 r[0][1][0] = "dalam"
 wok(r)
 let lama = m
 m[1].0 = nil
 wok(lama, m)
}"#),
    ("field struct generik berganti jenis (#1673)", r#"package main
struct K<T> { pub i: T, pub n: int = 0 }
struct S<T> { pub isi: T }
impl<T> K<T> { fn ambil(self) -> T { return self.i } }
fn main() {
 var k = K { i: 1 }
 k.n = 4
 wok(k.ambil(), k)
 k.i = "s"
 wok(k.ambil(), k, typeof(k.i))
 var m = S { isi: [1, 2] }
 m.isi = m.isi + [3]
 wok(m)
 var z = S { isi: 2.5 }
 z.isi = 7
 wok(z)
}"#),
    ("tuple di dalam nilai bertag ditulis per posisi (#1674)", r#"package main
struct K { pub t: _, pub n: int = 0 }
fn main() {
 var k = K { t: (1, [2]) }
 k.t.0 = 5
 wok(k)
 k.t.1 = ["q"]
 wok(k, k.t.1, k.t.0 + 1)
 k.t.0 = nil
 k.t.1 = 2.5
 wok(k, k.t == (nil, 2.5), k.t.1 * 2)
 let lama = k
 k.t.1 = (3, "x")
 k.t[1][0] = "dalam"
 wok(k, lama)
 var a = [(1, 2), "s"]
 a[0].1 = "dua"
 wok(a, typeof(a[0]))
 var d = {"p": (true, 1), "q": 3}
 d["p"].0 = [1]
 d["p"].0 = [1, 2]
 wok(d)
 match k.t { (x, y) => wok(x, y), _ => wok("lain") }
}"#),
    ("tuple bertag ditulis lewat indeks (#1674)", r#"package main
struct K { pub t: _ }
fn main() {
 var k = K { t: (1, [2]) }
 k.t[0] = 5
 wok(k)
 k.t[1] = "q"
 wok(k, k.t[1])
 let i = 1
 k.t[i] = 7
 wok(k)
 k.t[-1] = 8
 wok(k)
}"#),
    ("struct di dalam nilai bertag lewat indeks teks (#1674)", r#"package main
struct K { pub t: _ }
struct S { pub x: int, pub y: string = "y" }
fn main() {
 var k = K { t: (1, 2) }
 let g = K { t: (1, "a") }
 wok(k.t == g.t, k.t == (1, 2), g.t == (1, "a"), k == g)
 let i = 1
 wok(g.t[i], g.t[-1], g.t[0], len([g.t]))
 k.t = S { x: 1 }
 wok(k.t["x"], k)
 k.t["x"] = 5
 wok(k)
 let nama = "y"
 k.t[nama] = "baru"
 wok(k, k.t[nama])
}"#),
    ("f32 dan float di closure, map, fungsi tanpa anotasi (#1675)", r#"package main
fn tambah(x, y) { return x + y }
fn tipis(x: f32, y: float) { return x + y }
fn main() {
    let a: f32 = 0.1
    let b: float = 0.2
    wok("langsung", typeof(a + b), a + b)
    let h = a * b
    wok("lokal", typeof(h), h)
    let f = || a + b
    wok("closure", typeof(f()), f())
    let g = || b + a
    wok("closure dibalik", typeof(g()), g())
    let k = |x: f32, y: float| x + y
    wok("closure berparameter", typeof(k(a, b)), k(a, b))
    wok("fungsi tanpa tipe", typeof(tambah(a, b)), tambah(a, b))
    wok("fungsi bertipe", typeof(tipis(a, b)), tipis(a, b))
    wok("larik", [a + b, b])
    var t = a
    t = t + b
    wok("tugas ulang", typeof(t), t)
    wok("map", [a].map(|x| x + b))
    wok("cabang", if a > 0.0 { a + b } else { b })
}"#),
    ("bulat beda lebar di closure (#1675)", r#"package main
fn t(n, f) { match tangkap(f) { Ok(v) => wok(n, typeof(v), v), Err(e) => wok(n, "GALAT", e.pesan) } }
fn main() {
    let u: u8 = 1
    let n: int = -5
    let i: i8 = 100
    let b: int = 1000
    let q: i128 = 5
    let k = u + n
    wok("langsung u8+int", typeof(k), k)
    t("closure u8+int", || u + n)
    t("closure int+u8", || n + u)
    let m = i * b
    wok("langsung i8*int", typeof(m), m)
    t("closure i8*int", || i * b)
    t("closure int*i8", || b * i)
    t("closure u8*i128", || u * q)
    t("closure i128*u8", || q * u)
}"#),
    ("literal dan ekspresi konstan lawan f32 (#1675)", r#"package main
fn rata(a, b) { return (a + b) / 2 }
fn kali(a: f32, n) { return a * n }
fn main() {
 let a: f32 = 0.1
 let b: float = 0.2
 let u: u8 = 200
 let n: int = -5
 let f1 = || a + 0.1
 let f2 = || 0.1 + a
 let f3 = || a * 2
 let f4 = || 2 * a
 let f5 = || a + 1.0 / 3.0
 let f6 = || a - n
 let f7 = || n - a
 let f8 = || a ** 2
 let f9 = || a ** b
 wok(typeof(f1()), f1(), typeof(f2()), f2(), typeof(f3()), f3(), typeof(f4()), f4())
 wok(typeof(f5()), f5(), typeof(f6()), f6(), typeof(f7()), f7(), typeof(f8()), f8(), typeof(f9()), f9())
 let g1 = || u - 1
 let g2 = || u + n * 2
 let g3 = || u & 15
 let g4 = || n % u
 wok(g1(), g2(), g3(), g4())
 wok(typeof(rata(a, b)), rata(a, b), typeof(rata(b, a)), rata(b, a), rata(1, 2.5), rata(u, n))
 wok(typeof(kali(a, b)), kali(a, b), typeof(kali(a, 3)), kali(a, 3))
 var t = a
 t += b
 wok(typeof(t), t)
 var s = 0.0
 for _, x in [a, a] { s = s + x }
 wok(typeof(s), s)
 var w = a
 for i in 0..3 { w = w * b }
 wok(typeof(w), w)
 wok([a, a].fold(0.0, |p, q| p + q), [a, a].map(|x| x * b), [a].map(|x| x * 0.1))
}"#),
    ("hitungan beda jenis lewat nilai bertag dan i128 (#1675)", r#"package main
struct K { pub t: _, pub a: f32 }
fn campur(x, y) { return x * y }
fn main() {
 let n = 2
 let k = K { t: 1.5, a: 0.25 }
 let f = || n * k.t
 let g = || k.t * n
 let h = || k.a + k.t
 let b: float = 0.1
 let i = || k.a * b
 wok(f(), g(), h(), i(), typeof(i()), typeof(f()))
 wok(campur(n, k.t), campur(k.a, b), typeof(campur(k.a, b)))
 let q: i128 = 170141183460469231731687303715884105727
 let u: u8 = 3
 let j = || q - u + 3
 let l = || q - u
 wok(j() == q, l())
 var t = u
 t = t - 1
 wok(t)
}"#),
    ("ekspresi konstan di sisi mana pun (#1675)", r#"package main
fn main() {
 let a: f32 = 0.1
 let n = 7
 let q: i128 = 5
 let u: u8 = 3
 wok(typeof(a + 1.0 / 3.0), a + 1.0 / 3.0, typeof(1.0 / 3.0 + a), 1.0 / 3.0 + a, typeof(a * (2 + 0.5)), a * (2 + 0.5), typeof(a + 1 / 3), a + 1 / 3)
 let f = || a + 1.0 / 3.0
 let g = || 1.0 / 3.0 + a
 let h = || a * (2 + 0.5)
 let i = || a + 1 / 3
 wok(typeof(f()), f(), typeof(g()), g(), typeof(h()), h(), typeof(i()), i())
 let j = || u - -5
 let l = || a + (n * 0.1)
 wok(u - -5, j(), typeof(l()), l(), typeof(a + (n * 0.1)), a + (n * 0.1))
 wok(q ** 2, u ** 2, (|| u ** n)(), (|| n ** u)(), (|| q << u)(), (|| u << 1)())
 wok(-(a) + 0.5, (|| -(a) + 0.5)(), typeof((|| -(a) + 0.5)()))
}"#),
    ("ekspresi konstan lawan f128 (#1675)", r#"package main
fn main() {
 let a: f128 = 0.1
 let b: f32 = 0.5
 wok(typeof(a + 1.0 / 3.0), a + 1.0 / 3.0)
 wok(typeof(1.0 / 3.0 + a), 1.0 / 3.0 + a)
 wok(typeof(a + 0.1), a + 0.1, b == 1.0 / 2.0, b < 1.0 / 3.0, b == 0.1 * 5)
 let c: f32 = 0.1
 wok(c == 0.1, c == 0.05 * 2, c == 0.2 / 2, c < 0.3 / 3, 0.05 * 2 == c)
 let f = || a + 1.0 / 3.0
 wok(typeof(f()), f())
}"#),
    ("f32 lewat method, rekursi, dict dan larik (#1675)", r#"package main
struct T { pub v: float, pub w: f32 }
impl T { fn jum(self) { return self.w + self.v } fn kali(self, k) { return self.w * k } }
fn pilih(b, x: f32, y: float) { if b { return x } return y }
fn rekur(n, a: f32, b: float) { if n == 0 { return a * b } return rekur(n - 1, a, b) }
fn main() {
 let t = T { v: 0.2, w: 0.1 }
 wok(typeof(t.jum()), t.jum(), typeof(t.kali(0.5)), t.kali(0.5), typeof(t.kali(t.v)), t.kali(t.v), t.kali(2))
 wok(typeof(pilih(true, t.w, t.v)), pilih(true, t.w, t.v), typeof(pilih(false, t.w, t.v)), pilih(false, t.w, t.v))
 wok(typeof(rekur(2, t.w, t.v)), rekur(2, t.w, t.v))
 var xs = [t.w]
 xs[0] = t.v
 wok(xs, typeof(xs[0]))
 var d = {"a": t.w}
 d["b"] = t.v
 wok(d, typeof(d["a"]), typeof(d["b"]))
 var g = [t.w, t.w]
 g = g.push(t.v)
 wok(g, typeof(g[2]))
 let k = {"x": t.w * t.v}
 wok(k, typeof(k["x"]))
 var m = t.w
 m = 0.5
 wok(m, typeof(m))
 m = t.v
 wok(m, typeof(m))
 var an: []f32 = [t.w]
 an = an.push(t.v)
 an[0] = t.v
 wok(an, typeof(an[1]))
 let h = (t.w, t.v)
 wok([h.0 + h.1], h.0 - h.1, typeof(h.0 - h.1))
}"#),
    ("None lewat fungsi dan closure tanpa anotasi (#1677)", r#"package main
struct S<T> { pub nama: string, pub isi: T }
fn saja(o) { return o }
fn cari(xs, f) { for _, x in xs { if f(x) { return Some(x) } } return None }
fn dua(b) { if b { return (None, 1) } return (Some("a"), 2) }
fn dalam(b) { if b { return Ok(None) } return Ok(Some(3)) }
fn lar(b) { return [None, Some(4)] }
fn sepele(b) = b $ None : Some(2.5)
fn lok(b) { let x = None
 if b { return Some(1) }
 return x }
fn simpan() { let s = S { nama: "a", isi: None }
 return s }
fn kirim(b) { let s = saja(None)
 if s.is_none() && b { return "kosong" }
 return "isi" }
fn tumpuk(n) { if n == 0 { return None }
 let r = tumpuk(n - 1)
 return Some(r.unwrap_or(0) + n) }
fn main() {
 wok(cari([1, 2, 3], |x| x > 1), cari([1], |x| x > 5), cari(["a"], |x| x == "a"))
 wok(dua(true), dua(false), dalam(true), dalam(false), lar(true))
 wok(sepele(true), sepele(false), lok(true), lok(false))
 wok(simpan().isi, kirim(true), kirim(false), tumpuk(4), tumpuk(0))
 let g = |o| match o { None => "tak ada", Some(v) => str(v) }
 wok(g(None), g(Some(7)), [1, 2].map(|x| saja(None)).len())
 let h = || [saja(None), saja(Some(1))]
 wok(h(), h().len())
 let k = || dict::set({"a": saja(None)}, "b", 3)
 wok(k())
}"#),
    ("None bertingkat lewat match dan closure (#1677)", r#"package main
fn balik(r) { return r.unwrap_or_else(|e| e) }
fn pilih(o, d) = match o { Some(v) => v, None => d }
fn luar(x) { return pilih(x, "bawaan") }
fn luar2() { return luar(None) }
fn luar3() { return luar(Option::None) }
fn rantai() { return pilih(None, pilih(None, [1, 2])) }
fn main() {
 let f = || luar2()
 wok(f(), typeof(f()), luar3(), luar(Some(3)))
 let r = || rantai()
 wok(r(), r().len(), typeof(r()))
 let q = || balik(Err("e"))
 wok(q(), typeof(q()))
 let t = || (pilih(None, 1), pilih(None, "a"))
 wok(t(), t().0 + 1)
 let u = [None, Some(3)].map(|o| pilih(o, 0))
 wok(u, u.sum())
}"#),
    ("urutan literal dan rentang atas f32 bertag (#1678)", r#"package main
fn golong(x) = match x { 0..=9 => "satuan", 'a'..='z' => "huruf", 10.5..=20.5 => "pecahan", _ => "lain" }
fn main() {
    let f: f32 = 0.1
    let n = [7, 'q', 12, 300, "teks", nil, 3.5]
    for _, x in n { wok(golong(x)) }
    wok(golong(100), golong('b'), golong(15.0), match 100 { 'a'..='z' => "salah", _ => "benar" })
    wok(match f { 0.1 => "tepat", _ => "meleset" })
    wok(match 200 as u8 { 100..=255 => "ya", _ => "tidak" }, match -5 { -10..=-1 => "negatif", _ => "?" })
}"#),
    ("cabang berbeda pecahan (#1678)", r#"package main
fn pilih(b, x: f32, y: float) = b $ x : y
fn kosong(b) = b $ None : None
fn main() {
    let f: f32 = 0.1
    wok(pilih(true, f, 0.1), pilih(false, f, 0.1), typeof(pilih(true, f, 0.1)), typeof(pilih(false, f, 0.1)))
    wok(kosong(true), [f, 0.5 as float].map(|x| x))
}"#),
    ("cadangan get_or/unwrap_or berjenis lain (#1679)", r#"package main
fn ambil(b) { let r = [[1, 2]]
    return r.get_or(b, [7, 8, 9]) }
fn main() {
    let f: f32 = 0.5
    let n: Option<int> = None
    let a = [1, 2].get_or(9, 2.5)
    let b = [f].get_or(4, 1.5)
    let c = {"a": 1}.get_or("b", "tidak ada")
    let d = n.unwrap_or("kosong")
    wok(a, typeof(a), b, typeof(b), c, typeof(c), d, typeof(d))
    wok([1, 2].get_or(0, 2.5), dict::get_or({"a": 1}, "a", nil), ambil(0), ambil(3), len(ambil(3)))
    wok([(1, "a")].get_or(4, (0, "")), Some(3).unwrap_or("x") + 1)
}"#),
    ("math:: atas nilai bertag (#1679)", r#"package main
fn main() {
    let f: f32 = 0.5
    let t = [f, 4, 2.25, "t"]
    wok(math::sqrt(t[1]), math::sqrt(t[2]), math::sqrt(t[0]), typeof(math::sqrt(t[0])))
    wok(math::hypot(t[1], 3), math::atan2(t[2], t[1]), math::pow(t[1], 2))
    wok(math::max(t[1], 9), math::min(t[2], t[1]), math::clamp(t[1], 0, 3), math::clamp(t[2], t[1], 9))
    wok(math::sign(t[2]), math::abs(t[1]), math::floor(t[2]), [1, 2.5, 4].map(|x| math::sqrt(x)))
    wok(math::wrap_add(t[1], 1), math::wrap_mul(t[1], -1))
}"#),
    ("teks, jumlah, dan pencarian lewat nilai bertag (#1680)", r#"package main
fn letak(s, c) { return str::find(s, c) }
fn main() {
    let t = ["ab cd", 1, 'q', 2.5, nil]
    let g = |s, c| str::index_of(s, c)
    wok(letak("halo", "l"), letak("halo", "z"), g("abc", "c"))
    wok(str::words(t[0]), str::bytes(t[2]), str::byte_len(t[0]), str::is_alpha(t[2]), str::upper(t[0]))
    wok(arr::take([1, 2, 3], t[1]), [1, 2, 3].take(t[1]), arr::skip([1, 2, 3], t[1]), arr::drop([1, 2, 3], t[1]), arr::swap([1, 2, 3], t[1], 0))
    wok(bool(t[0]), bool(t[1]), bool(t[4]))
    wok(arr::binary_search([1, 2, 3], 2.0), arr::binary_search([1, 2, 3], 2.5), arr::binary_search([1.0, 2.0], 2), arr::binary_search([1, 2.5, 4], 4.0))
    let k = |x, n| arr::take(x, n)
    wok(k([1, 2], 1), k(["a", "b"], 5))
}"#),
    ("fungsi yang cuma mengembalikan None (#1681)", r#"package main
fn turun(n) { if n == 0 { return None }
    return turun(n - 1) }
fn genap(n) { if n == 0 { return None }
    return ganjil(n - 1) }
fn ganjil(n) { if n == 0 { return Some(1) }
    return genap(n - 1) }
fn bungkus(n) { return (None, n) }
fn gagal() { return Err(None) }
struct S { a: int }
impl S { fn kosong(self) { return None }
    fn dua(self) { return self.kosong() } }
fn main() {
    let g = || None
    wok(g(), typeof(g()), turun(3), turun(0), genap(4), genap(3), ganjil(4), ganjil(3))
    let (a, b) = bungkus(3)
    let s = S { a: 1 }
    wok(a, b, gagal(), s.kosong(), s.dua(), s.dua().is_none(), [1, 2].map(|x| None), (|| [None])())
    var x = turun(1)
    x = Some(4)
    wok(x, turun(2) ?? 7, turun(1).unwrap_or("x"), turun(1) == None)
    match turun(2) { Some(v) => wok("isi", v), None => wok("kosong") }
}"#),
    ("fungsi rekursif yang mulai dengan None (#1681)", r#"package main
fn tumpuk(n) {
    if n == 0 { return None }
    let r = tumpuk(n - 1)
    return Some(r.unwrap_or(0) + n)
}
fn cari(xs, i, t) {
    if i >= len(xs) { return None }
    if xs[i] == t { return Some(i) }
    return cari(xs, i + 1, t)
}
fn main() { wok(tumpuk(4), tumpuk(0), cari([3, 4, 5], 0, 5), cari([3], 0, 9), cari(["a", "b"], 0, "b")) }"#),
    ("parameter tipe yang terlihat dua kali (#1682)", r#"package main
struct P<T> { pub a: T, pub b: T }
fn maks<T>(a: T, b: T) -> T { return a > b $ a : b }
fn main() {
    let x: f32 = 0.1
    let o = Some(3)
    let r = Ok(1)
    wok(maks(1, 2.5), maks(3, 2.5), maks(x, 0.05), typeof(maks(x, 0.05)))
    wok(o.map_or("k", |v| v + 1), None.map_or("k", |v| v), o.or(Some("b")), r.unwrap_or("x"))
    wok(P { a: 1, b: "x" }, P { a: 1.5, b: 2 }.b)
}"#),
    ("bulat di atas 2^53 lawan pecahan (#1683)", r#"package main
fn main() {
    let n = 9007199254740993
    let p = 9007199254740992.0
    let t = [n, "t"]
    let q = [p, "t"]
    wok(t[0] <= p, t[0] > p, n <= q[0], t[0] > q[0], p >= t[0], t[0] == p)
    wok(math::max(p, n), math::min(n, p), math::max(t[0], p), math::clamp(n, 0, p), math::clamp(t[0], 0, p))
    wok(arr::max([p, n]), arr::min([n, p]), arr::sort([n, p, 1]), arr::max_by([p, n], |v| v))
}"#),
    ("argumen teks bertag berisi rune (#1684)", r#"package main
fn main() {
    let c = "aXa".char_at(1)
    let t = ["abXa", c, 5]
    wok(str::contains(t[0], t[1]), str::starts_with(t[0], "ab"), str::upper(t[1]), str::repeat(t[1], t[2]))
    wok(str::replace(t[0], t[1], "-"), t[0].contains(t[1]), "aXb".split(t[1]), "aXb".find(t[1]))
    wok(str::split(t[0], t[1]), str::find(t[0], t[1]), str::join([1, 2], t[1]), str::slice(t[0], 1, 3), str::len(t[0]))
}"#),
    ("pecahan bertag masuk tempat beranotasi (#1685)", r#"package main
struct S { pub a: float, pub b: f32 }
fn lebar(x: float) -> float { return x }
fn sempit(x: f32) -> f32 { return x }
fn hasil(v) -> float { return v }
fn main() {
    let x: f32 = 0.1
    let t = [x, 2.7, 3, "t"]
    let a: float = t[0]
    let b: f32 = t[1]
    var c: f32 = t[2]
    wok(a, typeof(a), b, typeof(b), c, typeof(c))
    wok(lebar(t[0]), sempit(t[1]), sempit(t[2]), hasil(t[0]), S { a: t[0], b: t[1] })
    var bebas = 1.5
    bebas = t[0]
    wok(bebas, typeof(bebas))
}"#),
    ("ternary bertag lawan literal (#1687)", r#"package main
fn main() {
    let u = ["t", 1, 2.5]
    let b = len(u) == 3
    let z = b $ u[0] : 1.5
    wok(z, typeof(z), b $ 1.5 : u[0], b $ u[1] : "x", [b $ u[0] : 2, 3])
    let f = |v| b $ v : 1
    wok(f(u[0]), f(2), b $ [u[0]] : [1.5], b $ Some(u[0]) : Some(1.5))
}"#),
    ("larik besar dipindah, dibandingkan, dikembalikan (#1686)", r#"package main
struct S { pub a: [3000]int, pub n: int }
fn isi(x: [3000]int) -> int { return x[2999] }
fn buat(n: int) -> [3000]int { var a: [3000]int = [n; 3000] a[1] = 9 return a }
fn main() { var a: [3000]int = [7; 3000] wok(isi(a)) let c = buat(4) wok(c[0], c[1], c[2999]) }"#),
    ("f32 masuk larik pecahan lewat + (#1690)", r#"package main
fn main() { let h: f32 = 0.1 let fs = [1.5, 0.25]
wok(fs + [h, 1.5], [h, 1.5] + fs, [h] + fs, fs + [h])
let a = fs + [h, 1.5]
wok(typeof(a[2]), typeof(a[0])) }"#),
    ("f32 lewat push, concat, literal (#1690)", r#"package main
fn main() { let h: f32 = 0.1 let fs = [1.5, 0.25]
wok(arr::push(fs, h), arr::concat(fs, [h]), [fs, [h]], [[h], fs])
var a = fs
a = a + [h]
a = arr::push(a, h)
wok(a) }"#),
    ("f32 bersama bulat dan dict::merge (#1690)", r#"package main
fn main() { let h: f32 = 0.1 let xs = [3, 1]
wok(xs + [h], xs + [h, 2.5], xs + [0.5, 2], [h, 1, 2.5], [xs, [h]])
let d = {"a": 1.5, "b": h}
wok(d, dict::merge({"a": 2.5}, {"b": h}), dict::set({"a": 2.5}, "b", h)) }"#),
    ("f32 dan float di tuple, Option, larik, dict (#1690)", r#"package main
fn main() { let h: f32 = 0.1 let f = 2.5
wok([(f, 1), (h, 2)], [Some(f), Some(h)], [[f], [h]], {"a": [f], "b": [h]})
let b = f > 1.0
wok(b $ [h] : [f], b $ Some(h) : Some(f), b $ (h, 1) : (f, 1)) }"#),
    ("f32 dan float dalam satu larik (#1690)", r#"package main
fn main() { let h: f32 = 0.1
wok([h, 1.5], arr::reverse([h, 1.5]), arr::sort([1.5, h]), [h, 0.1], [0.1, h])
for _, v in [h, 1.5] { wok(v, typeof(v)) }
var c = []
for _, v in arr::reverse([h, 1.5]) { c = c + [v] }
wok(c) }"#),
    ("jenis elemen larik f32 campur (#1690)", r#"package main
fn main() { let h: f32 = 0.1
let xs = [h, 1.5]
let f = xs[1]
wok(typeof(xs[0]), typeof(f), typeof([1.5, h][0]), xs.map(|x| typeof(x)), arr::sum(xs), typeof(arr::sum(xs)), arr::max(xs), typeof(arr::max(xs))) }"#),
    ("larik beda jenis disambung (#1690)", r#"package main
fn main() { let fs = [1.5, 0.25] let xs = [3]
wok(fs + [2], [2] + fs, fs + [2, 0.5], xs + [1.5], [1.5] + xs, xs + ["a"], ["a"] + xs, xs + [nil], fs + [true]) }"#),
    ("larik berisi wadah beda jenis disambung (#1690)", r#"package main
fn main() { let d = {"a": 1} let xs = [3]
wok([d] + [{"a": 1.5}], [(1, 2)] + [(1.5, 2)], [xs] + [[1.5]], [[1]] + [["a"]], [Some(1)] + [Some("a")], [None] + [Some(1)], [Some(1)] + [None]) }"#),
    ("hasil fungsi masuk larik pecahan (#1690)", r#"package main
fn ganda(x) { return x * 2 }
fn main() { let h: f32 = 0.1 let fs = [1.5]
wok(fs + [ganda(h)], [ganda(h)] + fs, fs + [h * 2], fs + [h as float], fs + [ganda(1)], [1] + [ganda(1.5)]) }"#),
    ("u8 bersama int (#1690)", r#"package main
fn main() { let u: u8 = 7 let xs = [3]
wok(xs + [u], [u] + xs, [u] + [300], xs + [u as int])
let a = [u] + [1]
wok(a, typeof(a[0]), typeof(a[1])) }"#),
    ("arr::concat beda jenis (#1690)", r#"package main
fn main() { let h: f32 = 0.1 let fs = [1.5]
wok(arr::concat(fs, [2]), arr::concat([1], ["a"]), arr::concat([h], fs), arr::concat([h], [0.1]), fs.concat([h]), arr::concat([], [1]), arr::concat([1], [])) }"#),
    ("bool() atas wadah, tuple, Option, struct (#1691)", r#"package main
struct K { a: int }
fn main() {
    let n: Option<int> = None
    let t = [[], [1], {}, {"a": 1}, (), (1, 2), nil, 0, 0.0, "", "a", 'x', n, Some(0)]
    wok(bool([]), bool([1]), bool({}), bool({"a": 1}), bool((1, 2)), bool(n), bool(Some(0)), bool(K { a: 0 }), bool(nil), bool('a'))
    for _, x in t { wok_(bool(x), "") }
    wok(!bool([1]), t.map(|x| bool(x)).len(), [[1], []].map(bool), [n, Some(1)].map(|x| bool(x)))
}"#),
    ("as bool atas wadah (#1691)", r#"package main
fn main() {
    wok([1] as bool, [] as bool)
    let n: Option<int> = None
    wok(n as bool, (1, 2) as bool)
}"#),
    ("lokal menerima hasil berjenis lain (#1692)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return [1, "a"] }
fn main() { var v = 3
v = opsi(1, true).is_none()
wok(v, typeof(v))
v = campur(0)
wok(v, typeof(v))
v = campur(1)
wok(v, typeof(v)) }"#),
    ("lokal di loop berganti jenis (#1692)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return [1, "a"] }
fn main() { let t = [1, "b", 2.5]
var v = 0
for _, x in t { v = x
wok(v, typeof(v)) }
var s = 0
for _, x in [1, 2.5, 3] { s = s + x }
wok(s, typeof(s)) }"#),
    ("elemen dan kunci menerima jenis lain (#1692)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return [1, "a"] }
fn main() { let t = [1, "b", 2.5]
var d = {"a": 1}
d["k"] = t[1]
wok(d)
var xs = [1, 2]
xs[0] = t[2]
wok(xs)
var m = [[1], [2]]
m[0][0] = t[1]
wok(m) }"#),
    ("tangkapan closure berganti jenis (#1692)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return [1, "a"] }
fn main() { var v = 1
let f = || { v = campur(1) }
f()
wok(v)
var w = [1]
let g = |x| { w = w + [x] }
g("a")
g(2)
wok(w) }"#),
    ("parameter dan variabel loop berganti jenis (#1692)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return [1, "a"] }
fn ubah(x, b) { if b { x = campur(1) }
x }
fn main() { wok(ubah(3, true), ubah(3, false))
let t = [1, "b"]
for _, x in [1, 2] { x = t[1]
wok(x) }
for i, x in [1.5] { i = t[1]
x = i
wok(i, x) } }"#),
    (":= dan a, b berganti jenis (#1692)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return [1, "a"] }
fn main() { x := 1
x = "a"
wok(x)
a, b := (1, 2)
a = campur(1)
b = 2.5
wok(a, b)
let [mut p, q] = [1, 2]
wok(p, q) }"#),
    ("var modul berganti jenis (#1692)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return [1, "a"] }
var G = 1
var H = [1]
fn main() { G = campur(1)
wok(G)
H = arr::push(H, campur(1))
H[0] = campur(1)
wok(H)
G = 2.5
wok(G, typeof(G)) }"#),
    ("pengikat pola berganti jenis (#1692)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return [1, "a"] }
fn main() { match Some(1) { Some(v) => { v = campur(1)
wok(v) }, None => {} }
if let Some(k) = opsi(1, true) { k = campur(2)
wok(k) }
var t = (1, 2)
t.0 = campur(1)
wok(t) }"#),
    ("reduce/fold berganti jenis akumulator (#1693)", r#"package main
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return 2.5 }
fn main() { let xs = [1, 2, 3]
wok(arr::reduce(xs, |a, x| a + x * 1.5, 0), xs.reduce(|a, x| a + 0.5, 0), arr::fold(xs, 0, |a, x| if x > 1 { "s" } else { a })) }"#),
    ("fold mulai dari nil, None, [] (#1693)", r#"package main
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return 2.5 }
fn main() { let xs = [1, 2, 3]
wok(xs.fold(nil, |a, x| x), xs.fold(None, |a, x| Some(x)), xs.fold([], |a, x| a + [x]), xs.fold([0.5], |a, x| a + [x])) }"#),
    ("fold atas larik campur (#1693)", r#"package main
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return 2.5 }
fn main() { let xs = [1, "b", 2.5]
wok(xs.fold(0, |a, x| x), xs.fold("", |a, x| a + str(x)), xs.fold(0, |a, x| campur(a == 0 $ 1 : 2))) }"#),
    ("method skalar atas nilai bertag (#1694)", r#"package main
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return 2.5 }
fn main() { let t = [-1, 2.5, "a", true, [1, 2], 'c']
for _, x in t { wok_(x.to_string() + "|", typeof(x.to_string()), "") }
wok(t[0].abs(), t[1].floor(), t[2].upper(), t[4].len(), t[5].to_string()) }"#),
    ("method math atas nilai bertag (#1694)", r#"package main
fn campur(k) { if k == 0 { return 7 }
if k == 1 { return "t" }
return 2.5 }
fn main() { let t = [4, 2.5]
wok(t[1].sqrt(), t[1].ceil(), t[1].round(), t[1].pow(2), t[0].abs(), t[1].floor()) }"#),
    ("dua closure separuh Result (#1695)", r#"package main
fn main() {
    let b = len(env::args()) > 9
    let g = b $ |x| Ok(x) : |x| Err("no")
    wok(g(3), g(4).is_err())
}"#),
    ("dua closure Err lalu Ok (#1695)", r#"package main
fn main() {
    let b = len(env::args()) > 9
    let g = b $ |x| Err("no") : |x| Ok(x)
    wok(g(3), g(4).is_err())
}"#),
    ("closure dari dua cabang if (#1695)", r#"package main
fn main() {
    let b = len(env::args()) > 9
    let g = if b { |x| { Ok(x) } } else { |x| { Err("no") } }
    wok(g(3), g("a"))
    let h = b $ |x| Ok(1) : |x| Err("no")
    wok(h(3))
}"#),
    ("fold menumbuhkan larik (#1697)", r#"package main
fn main() { let awal = [9]
let xs = [1, 2, 3, 4]
let r = xs.fold(awal, |a, x| a + [x])
wok(r, awal, xs)
wok(xs.reduce(|a, x| a.push(x * 2), awal), awal)
wok(xs.fold([], |a, x| if x % 2 == 0 { a + [x] } else { a }))
wok(xs.fold([], |a, x| x > 2 $ a + [x] : a))
wok(xs.fold([], |a, x| match x { 1 => a, 2 | 3 => a + [x], _ => [x] + a })) }"#),
    ("fold dan map bersarang (#1697)", r#"package main
fn main() { let xs = [1, 2, 3]
let kali = 10
var hitung = 0
let r = xs.fold([], |a, x| { hitung += 1
a + xs.map(|y| y * x + kali) })
wok(r, hitung)
let fs = xs.fold([], |a, x| a + [|y| y + x])
wok(fs[0](1), fs[2](1), len(fs))
let g = xs.fold([], |a, x| { if x == 2 { return a }
a + [x] })
wok(g)
let h = xs.fold([], |a, x| { for i in 0..3 { if i == 1 { continue }
a = a + [i * x] }
a })
wok(h) }"#),
    ("method yang menumbuhkan field (#1698)", r#"package main
struct P { pub isi: []int, pub n: int }
impl P { fn tambah(self, i) -> P { self.isi = self.isi + [i]
self.n += 1
self }
fn dua(self, i) -> P { var t = self
t.n = t.n + i
return t }
fn gagal(self, i) -> P { self.n = 77
if i > 0 { panik("gagal") }
self } }
struct Q { pub p: P, pub ps: []P }
fn pesan(f) { return match tangkap(f) { Ok(v) => "ok " + str(v), Err(g) => g.pesan } }
fn main() { let nol = P { isi: [], n: 0 }
var ps = [nol, nol]
let lama = ps
ps[0] = ps[0].tambah(1)
ps[1] = ps[1].tambah(2).tambah(3).dua(5)
wok(ps, lama, nol)
var q = Q { p: nol, ps: ps }
let q0 = q
q.p = q.p.tambah(4)
q.ps[0] = q.ps[0].tambah(5).dua(1)
var i = 1
q.ps[i] = q.ps[i].tambah(len(lama))
wok(q, q0, ps)
let r = pesan(|| { ps[0] = ps[0].gagal(1) })
wok(r, ps)
ps[-1] = ps[-1].tambah(9)
wok(ps[1])
var t = (nol, 1)
t.0 = t.0.tambah(3)
wok(t, nol) }"#),
    ("method elemen larik (#1698)", r#"package main
struct P { pub isi: []int, pub n: int }
impl P { fn tambah(self, i) -> P { self.isi = self.isi + [i]
self.n += 1
self }
fn dua(self, i) -> P { var t = self
t.n = t.n + i
return t }
fn gagal(self, i) -> P { self.n = 77
if i > 0 { panik("gagal") }
self } }
struct Q { pub p: P, pub ps: []P }
fn main() { let nol = P { isi: [], n: 0 }
var ps = [nol, nol]
let lama = ps
ps[0] = ps[0].tambah(1)
ps[1] = ps[1].tambah(2).tambah(3).dua(5)
wok(ps, lama, nol)
var q = Q { p: nol, ps: ps }
let q0 = q
q.p = q.p.tambah(4)
q.ps[0] = q.ps[0].tambah(5).dua(1)
var i = 1
q.ps[i] = q.ps[i].tambah(len(lama))
wok(q, q0, ps)
ps[-1] = ps[-1].tambah(9)
wok(ps[1])
var t = (nol, 1)
t.0 = t.0.tambah(3)
wok(t, nol) }"#),
    ("dict lewat closure ditulis di dalam (#1699)", r#"package main
fn main() { let d = dict { l: [1, 2] }
let f = |x| { var y = x
y["l"][0] = 9
y }
wok(f(d)) }"#),
    ("dict berisi larik lewat closure (#1699)", r#"package main
fn main() { let d = dict { l: [1, 2] }
let f = |x| { var y = x
y }
wok(f(d)) }"#),
    ("enumerate atas nilai bertag (#1699)", r#"package main
fn main() { let t = [1, "t"]
let a = arr::enumerate([t[0]])
wok(a) }"#),
    ("builtin dict bernilai bertag (#1699)", r#"package main
fn main() { let t = [1, "t"]
let d = {"a": t[0]}
wok(dict::items(d), dict::values(d), dict::merge(d, d), dict::remove(d, "b"), dict::set(d, "c", 1)) }"#),
    ("closure di dalam closure (#1699)", r#"package main
fn main() { let f = |x| { var rec = nil
rec = |n| n + 1
rec(x) }
wok(f(1)) }"#),
    ("jenis dicatat sebelum nilainya dibuka (#1721)", r#"package main
fn pilih(c, a, b) { if c { return a }
b }
fn main() {
let h: f32 = 0.1
let t = [1, "a", true]
var v = {"a": "", "z": 1}
v["k"] = "x"
wok(pilih(false, v, 3), arr::sum([1, pilih(false, v, 3)]))
var d = {"a": 1}
wok(d)
if t[2] { d = pilih(t[2], 7, 0.1) }
wok(d)
var e = [1.5].fold(dict::new(), |a, x| dict::set(a, "a", x))
if (t[2] && true) { e = pilih(t[2], 1, 0.1) }
wok(e)
var f = arr::find(t, |x| false)
if t[2] { f = arr::sum([0, 0.5]) }
wok(f)
var g = arr::reverse([h, 1.5])
wok(g)
if h > 0.0 { g = arr::unique([1, "x"]) }
wok(g)
}"#),
    ("larik tumbuh dengan elemen bertag (#1721)", r#"package main
fn main() {
let t = [1, "a", true]
let xs = [3, 1, 2]
let v = t.fold(xs, |a, x| { let b = a
b + [x, len(a)] })
wok(v)
let w = t.fold(["b"], |c, y| match y { 1 => c, _ => [len(c)] + c })
wok(w, [1, 2].fold(w, |e, f| e + arr::unique(["a", 1])))
var z = [1, 2]
for _, x in t { z = z + [x] }
wok(z)
var k = [[1], [2]]
k[0] = k[0] + [t[1]]
wok(k)
}"#),
    ("Option melebar, akumulator berpanjang tetap (#1723)", r#"package main
fn main() {
let t = [1, "a", true]
let xs = [3, 1, 2]
var v = xs.first()
wok(v)
if t[2] { v = arr::get([0.5, 2], 0) }
wok(v)
var w = Some(1)
if t[2] { w = arr::last([0.5, "a"]) }
wok(w)
match w { Some(x) => wok(x), None => wok("kosong") }
wok([1, 2].fold([1, 2], |a, x| [x]), [1, 2].fold([1, 2], |_, x| [x]))
wok([1, 2].fold([[1, 2]], |_, x| [[x]]))
wok(xs.fold([0, 0], |a, x| { if x > 1 { return [x] }
a }))
let h: f32 = 0.1
wok(dict::merge({"a": h}, {"b": 1.5}))
}"#),
    ("method pembaca self.isi di loop (#1724)", r#"package main
struct P { pub isi: []int }
impl P { fn ambil(self) { let r = self.isi.pop()
self.isi = r[0]
return (self, r[1]) }
fn tambah(self, x) { self.isi = self.isi + [x]
self } }
struct Q { pub p: P, pub nama: string }
impl Q { fn t(self, x) { self.p = self.p.tambah(x)
self.nama = self.nama + str(x)
self } }
fn main() {
var q = P { isi: range(0, 40) }
var v = Some(0)
var t = 0
for i in 0..30 { q, v = q.ambil()
t += v.unwrap_or(0) }
wok(t, q)
var z = Q { p: q, nama: "" }
for i in 0..12 { z = z.t(i) }
wok(z)
}"#),
    ("dict::remove (#1720)", r#"package main
var G = {"a": 1, "b": 2}
struct K { pub d: dict<string, int> }
fn hapus(d, k) { d = dict::remove(d, k)
d }
fn main() {
  var d = dict::new()
  for i in 0..40 { d = dict::set(d, str(i), i) }
  let e = d
  for i in 0..40 { if i % 3 == 0 { d = dict::remove(d, str(i)) } }
  wok(dict::len(d), dict::len(e), dict::has(d, "3"), dict::has(d, "4"))
  wok(d)
  for k, v in d { if v % 2 == 0 { d = dict::remove(d, k) } else { d = dict::set(d, k + "x", v) } }
  wok(d)
  d = dict::remove(d, "tidak ada")
  for i in 0..60 { d = dict::remove(d, str(i))
    d = dict::set(d, str(i * 7), i) }
  wok(d, dict::len(d))
  for i in 0..60 { wok_(dict::get_or(d, str(i * 7), -1), "") }
  G = dict::remove(G, "a")
  wok(G, e["3"])
  var k = K { d: {"x": 1, "y": 2} }
  let l = k
  k.d = dict::remove(k.d, "x")
  wok(k, l)
  let f = || { G = dict::remove(G, "b")
  "b" }
  G = dict::remove(G, f())
  wok(G)
  let h = {"p": 1, "q": 2}
  wok(hapus(h, "p"), h)
  var u = {"p": [1], "q": [2, 3]}
  u = dict::remove(u, "p")
  u["q"] = u["q"] + [4]
  wok(u)
  var s = {"z": 1}
  s = dict::remove(s, "z")
  s = dict::remove(s, "z")
  wok(s, dict::is_empty(s))
  s["n"] = 5
  wok(s)
}"#),
    ("fold mengumpulkan Option, Result, tuple, struct (#1725)", r#"package main
struct K { pub isi: []int, pub nama: string }
enum W { M, H(int), C(string, int) }
fn main() {
let xs = [1, 2, 3]
wok(xs.fold([], |a, x| a + [Some(x)]))
wok(xs.fold([], |a, x| arr::push(a, Some(x))))
wok(xs.fold([], |a, x| a + [Ok(str(x))]))
wok(xs.fold([], |a, x| a + [(x, Some(str(x)))]))
wok(xs.fold([], |a, x| a + [C("k", x)]))
wok(xs.fold([], |a, x| a + [K { isi: [x], nama: str(x) }]))
wok(xs.fold([], |a, x| a + [Some(Some(x as u8))]))
var d = dict { a: [], b: [] }
for _, x in xs { d["a"] = d["a"] + [Some(x)] }
wok(d)
var p = ([], 0)
for _, x in xs { p.0 = p.0 + [Some(true)] }
wok(p)
var z = [[], []]
for _, x in xs { z[1] = arr::push(z[1], Err(x)) }
wok(z)
}"#),
    ("dict::set dengan f32 (#1726)", r#"package main
fn main() {
let h: f32 = 0.1
let d = {"a": 1.5}
wok(d.set("b", h), dict::set({"b": h}, "a", 2.5), dict::set(d, "c", h))
wok(json::set({"a": 2.5}, "b", h), dict::merge(d, {"b": h}))
let e = dict::set(d, "b", h)
wok(e["b"] == 0.1, e["b"] == h, typeof(e["b"]))
var f: dict<string, f32> = {"a": 0.1}
f = dict::set(f, "b", 0.1)
wok(f, f["b"] == h)
}"#),
    ("arr::sort bool, rune, dict, struct (#1727)", r#"package main
struct K { pub n: int }
fn pesan(f) { return match tangkap(f) { Ok(v) => "ok " + str(v), Err(g) => g.pesan } }
fn main() {
wok(arr::sort([true, false, true]), arr::sort(['c', 'a', 'b']), arr::sort_desc([false, true]))
wok(pesan(|| arr::sort([{"a": 1}, {"a": 2}])))
wok(arr::sort([{"a": 1}]), arr::sort([K { n: 1 }]))
wok(pesan(|| arr::sort([K { n: 1 }, K { n: 2 }])))
wok(pesan(|| 2.5 | 1), pesan(|| 1 | 2.5), pesan(|| 1.5 << 1), 6 & 3 | 8)
}"#),
    ("cabang f32 di unwrap_or (#1728)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn main() { let h: f32 = 0.1
let xs = [3, 1, 2]
let z = true
let b = false
let fs = [0.5, 1.5]
let d = {"a": 1.5}
wok(None.unwrap_or(1.5), opsi(1.5, b).unwrap_or((z $ h : 0.5)), typeof(opsi(1.5, b).unwrap_or((z $ h : 0.5)))) }"#),
    ("cabang f32 di get_or (#1728)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn main() { let h: f32 = 0.1
let xs = [3, 1, 2]
let z = true
let b = false
let fs = [0.5, 1.5]
let d = {"a": 1.5}
wok(d.get_or("b", (z $ h : 0.5)), dict::get_or(d, "b", (z $ h : 0.5)), d.get_or("b", h)) }"#),
    ("cabang bulat di operan pecahan (#1728)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn main() { let h: f32 = 0.1
let xs = [3, 1, 2]
let z = true
let b = false
let fs = [0.5, 1.5]
let d = {"a": 1.5}
wok((math::floor(1.5) - ((true || false) $ 0 : d["a"]))) }"#),
    ("cabang beda jenis di unwrap_or dan ?? (#1728)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn id(x) { x }
fn main() { let h: f32 = 0.1
let xs = [3, 1, 2]
let z = true
let b = false
let d = {"a": 1.5}
let t = [1, "a", 0.5, [1, 2]]
wok(Some(true).unwrap_or(if z { 3 } else { "a" }), None ?? if z { 3 } else { "a" }, opsi(z, 1).unwrap_or((!false $ Some(2) : id(t[0]))))
wok(opsi(1, b).unwrap_or(if z { "x" } else { 2 }), opsi(1.5, b).unwrap_or(match xs[0] { 3 => h, _ => 2 })) }"#),
    ("cabang beda jenis di push, get_or, contains (#1728)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn id(x) { x }
fn main() { let h: f32 = 0.1
let xs = [3, 1, 2]
let z = true
let b = false
let d = {"a": 1.5}
let t = [1, "a", 0.5, [1, 2]]
wok(d.get_or("b", (z $ 3 : 0.5)), dict::get_or(d, "b", (z $ "x" : 0.5)), [1.5] + [(z $ 3 : 0.5)], arr::push([1.5], (z $ 3 : 0.5)))
wok(arr::contains([1.5, 3.0], (z $ 3 : 0.5)), [1.5].contains((b $ 3 : 0.5)), (float(1) / (z $ 3 : 0.5)), (z $ [1] : [1, 2]), (z $ [[1]] : [[1, 2], [3]])) }"#),
    ("cabang f32 di tempat beranotasi (#1728)", r#"package main
fn opsi(x, b) { if b { return Some(x) }
None }
fn id(x) { x }
fn main() { let h: f32 = 0.1
let xs = [3, 1, 2]
let z = true
let b = false
let d = {"a": 1.5}
let t = [1, "a", 0.5, [1, 2]]
let x: float = (z $ h : 0.5)
let y: f32 = (z $ d["a"] : h)
let w: f32 = (z $ 0.1 : h)
let v: float = (b $ h : 0.1)
wok(x, typeof(x), y, typeof(y), w, typeof(w), w == h, v, typeof(v))
fn g(q: float) -> float { if q > 1.0 { q } else { 0.5 } }
wok(g((z $ h : 2.5)), g(2.5))
if (z $ 1 : 0) { wok("ya") }
var o = (z $ None : Some(1))
o = (z $ Some("a") : None)
wok(o, (z $ {"a": 1} : {"a": "x"}), (z $ (1, "a") : ("b", 2))) }"#),
    ("larik [a, 1] di fungsi tanpa anotasi (#1729)", r#"package main
fn main() { let h: f32 = 0.1
let z = true
fn q(a) { [a, 1] }
wok(q(false), q("s"), q(h)) }"#),
    ("closure ditugasi ulang (#1730)", r#"package main
fn main() { let v = (|a| [a, 1])(false)
wok(v, typeof(v), [false].map(|a| [a, 1]), [2].map(|a| [a, nil]))
var f = |x| x + 1
wok(f(1))
f = |x| str(x) + "!"
wok(f(1), typeof(f(2)))
let fs = {"a": f}
f = |x| [x]
wok(f(1), fs["a"](1))
var g = |a, b| a + b
for i in 0..2 { wok(g(1, 2))
g = |a, b| (a, b) }
var h = |x| { wok(x) }
h(1)
h = |x| x * 2
wok(h(4))
var r = |n| n
r = |n| (n <= 1 $ 1 : n * r(n - 1))
wok(r(5)) }"#),
    ("larik beda panjang di closure (#1729)", r#"package main
fn pesan(f) { return match tangkap(f) { Ok(v) => "ok " + str(v), Err(g) => g.pesan } }
fn main() { let n = math::NAN
let h: f32 = 2.5
let t = [h, "a"]
wok(pesan(|| arr::max([1, true])), pesan(|| arr::max([[1], [2, 0]]))) }"#),
    ("fold tuple berisi enum (#1732)", r#"package main
enum E { A, B(int), C(string) }
fn main() { let xs = [1, 2, 3]
wok(xs.fold((0, []), |a, x| (a.0 + 1, a.1 + [E::B(x)]))) }"#),
    ("f32 lewat closure (#1731)", r#"package main
fn main() {
 let h: f32 = 0.7
 let satu = |q| q
 wok("closure", satu(h), typeof(satu(h)))
 let larik = |q| [q]
 wok("larik", larik(h))
 let pilih = |a, q| if a > 9 { a } else { q }
 wok("if", pilih(7, h))
 var v: f32 = 0.7
 let tup = |q| (7, q)
 wok("var", tup(v))
 let bungkus = |q| Some(q)
 wok("some", bungkus(h))
}"#),
    ("larik f32 lewat closure (#1731)", r#"package main
fn main() {
 let xs: []f32 = [0.7, 0.1]
 let larik = |q| [q]
 wok("larik f32", larik(xs))
}"#),
    ("f128 lewat closure (#1731)", r#"package main
fn main() {
 let k: f128 = 0.1
 let larik = |q| [q]
 wok("f128", larik(k))
}"#),
    ("i128 lewat closure (#1731)", r#"package main
fn main() {
 let i: i128 = 5
 let tambah = |q| q + 9223372036854775807
 wok("i128", tambah(i))
}"#),
    ("tuple literal berisi larik (#1732)", r#"package main
enum E { A, B(int), C(string) }
fn main() { let xs = [1, 2, 3]
var t = (0, [])
for _, x in xs { t = (t.0 + 1, t.1 + [E::B(x)]) }
wok(t) 
var u = [[]]
u[0] = u[0] + [Some(1)]
wok(u) }"#),
    ("truthiness dict campur, tugas, vektor (#1734)", r#"package main
fn main() { let e = {"a": 1, "b": "dua"}
let k = {"a": e, "b": [e]}
if e { wok("isi") }
wok(bool(e), e as bool, e && true, !(bool(e)), (e $ 1 : 2), bool(k))
if Future::new(|| 1) { wok("future") }
if f32x4::splat(0.0) { wok("vektor") }
if nil { wok("salah") }
if () { wok("salah") }
if [[]] { wok("isi larik") } }"#),
    ("insert, remove, rotate (#1733)", r#"package main
fn main() { let a = [1, 2, 3]
wok(arr::insert(a, 0, 9), arr::insert(a, 3, 9), arr::insert(a, -1, 9), arr::insert([], 0, "x"), arr::insert(a, 1, "s"))
wok(arr::remove(a, 0), arr::remove(a, -1), arr::remove([[1], [2]], 1))
wok(arr::rotate(a, 1), arr::rotate(a, -1), arr::rotate(a, 7), arr::rotate_left(a), arr::rotate_right(a, 2), arr::rotate([[1], [2]], 1))
var b = [[1], [2]]
var c = arr::insert(b, 0, b[1])
c[0][0] = 7
wok(b, c)
var d = arr::rotate(b, 1)
d[0][0] = 8
wok(b, d, a) }"#),
    ("larik berpanjang beda di operand (#1735)", r#"package main
fn tambah<T>(a: []T, v: T) -> []T { return a + [v] }
fn tetap(a: [][1]int, v: [1]int) -> [][1]int { return a + [v] }
fn main() { let b = [[1], [2]]
wok(tambah(b, b[1]), tambah(b, [1, 2, 3]), tambah(b, []), tetap(b, b[1]))
var c = tambah(b, b[0])
c[2][0] = 9
wok(b, c)
wok(b + [b[0]], b + [b[0], [5, 6]], [b[1]] + b) }"#),
    ("closure dipanggil dengan nilai bertag (#1736)", r#"package main
fn main() { let x: f32 = 0.1
let t = [x, "t", 2.7, 3]
let h = |v| v
let g = |v| v
let k = |v| v + 1.0
wok(h(1), h(t[2]), g(1.5), g(t[0]), g(t[1]), k(1.5), k(t[0]))
wok([0.1] == [t[0]], [t[0]] == [0.1], [x] == [t[0]], [0.1] == [x], [1.5] == [1], [3] == [t[3]], [2.0] == [2])
wok([1] < [2.5], [0.1] < [x], [1, 2] <= [1, t[3]], [1.5, 2] != [1.5, 2.0], [1] == ["a"], [t[1]] == ["t"])
let u: u8 = 200
wok([u] == [200], [200] == [u], [u] == [-56], [u] < [300]) }"#),
    ("map, map_err, and_then (#1737)", r#"package main
struct K { pub a: int }
fn bagi(a, b) { if b == 0 { return Err("nol") } return Ok(a / b) }
fn main() { var o = Some([0])
for i in 0..5 { o = o.map(|x| x + [i]) }
wok(o, o.map(|x| len(x)), o.map(|x| x[0] + 1), Some(2).map(|x| x * 2.5), Some("a").map(|s| s + "b"))
let n: Option<int> = None
wok(n.map(|x| x + 1), n.map(|x| "t"), Some(K { a: 3 }).map(|k| k.a), Some((1, "z")).map(|t| t.1))
wok(bagi(6, 2).map(|x| x + 1), bagi(6, 0).map(|x| x + 1), bagi(6, 0).map_err(|e| e + "!"), bagi(6, 2).map_err(|e| len(e)))
wok(bagi(8, 2).and_then(|x| bagi(x, 2)), bagi(8, 2).and_then(|x| Err([x])), Some(1).and_then(|x| Some([x])), Some(1).and_then(|x| None))
var p = Some(1)
p = p.map(|x| str(x))
wok(p, p.map(|x| x + "k"))
let h: f32 = 0.1
wok(Some(h).map(|x| x + 1.0), Some(h).map(|x| x), Some([1, "a"]).map(|x| x[1]), Some(Some(3)).map(|x| x.map(|y| y + 1)))
var d = Some({"a": 1})
d = d.map(|m| { var k = m
k["b"] = 2
return k })
wok(d, Some([1, 2]).map(|x| { var y = x
y[0] = 9
return y }))
wok(Some([]).map(|x| x + ["s"]), Some(|x| x + 1).map(|f| f(2))) }"#),
    ("x = f(x, i) dan alias (#1738)", r#"package main
struct P { pub isi: []int, pub n: int }
fn f(x, i) { x = x.push(i)
return x }
fn g(x, i) { x = x + [i]
return (x, i * 2) }
fn tulis(x, v) { x[2] = v * 10
return x }
fn dua(x, i) { let y = x
x = x.push(i)
x[0] = 99
return (x, y) }
fn main() {
var x = [0]
let awal = x
for i in 0..5 { x = f(x, i) }
let salin = x
x = f(x, 7)
var y = x
y = f(y, 8)
x = f(x, 9)
wok(awal, salin, x, y)
var p = P { isi: [1], n: 0 }
let q = p
for i in 0..4 { p.isi = f(p.isi, i) }
var xs = [[0], [1]]
let zs = xs
for i in 0..4 { xs[1] = f(xs[1], i) }
wok(p, q, xs, zs)
var v = 0
for i in 0..4 { x, v = g(x, i) }
wok(x, v)
var a = [1, 2, 3]
for _, t in a { a = tulis(a, t)
wok(t, a) }
var b = [[1, 2, 3]]
for _, t in b[0] { b[0] = tulis(b[0], t)
wok(t, b) }
let (c, d) = dua(a, 5)
wok(a, c, d)
var e = f(f(a, 1), 2)
var h = e
h = f(h, 3)
e = f(e, 4)
wok(e, h, a)
let potong = e[0:2]
var k = f(potong, 6)
wok(k, e, potong)
var m = arr::pop(e)[0]
m = f(m, 5)
wok(m, e)
var s = {"k": [1]}
for i in 0..3 { s["k"] = f(s["k"], i) }
wok(s) }"#),
    ("literal negatif lawan u8 (#1739)", r#"package main
fn main() { let u: u8 = 200
wok([u] == [-56], [-56] == [u], [u] != [300], [u, 1] < [-1, 2], (u, 1) == (-56, 1)) }"#),
    ("varian pindah dan alias (#1742)", r#"package main
struct P { pub isi: []int }
fn f(x, i) { return x + [i] }
fn g(x, i) { return x.push(i) }
fn h(x, i) = arr::push(x, i)
fn dua(x, i) { return (x + [i] + [i + 1], i * 2) }
fn lihat(x, i) { return (x + [i], len(x)) }
fn cabang(x, i) { if i % 3 == 0 { return x }
if i % 3 == 1 { x + [i] } else { x.push(-i).push(len(x)) } }
fn pilih(x, i) { match i { 0 => x, 1 => x + [10], n if n > 5 => panik("besar"), _ => { let k = i * 2
x + [k] } } }
fn beranot(x: []int, i: int) -> []int { return x + [i] }
fn teks(x, i) { return x + ["t"] }
fn tulis(x, v) { x[0] = v
return x + [v] }
fn simpan(x, i) { let lama = x
return (x + [i], lama) }
fn pesan(f) { return match tangkap(f) { Ok(v) => "ok " + str(v), Err(g) => g.pesan } }
fn main() {
var x = [0]
let awal = x
for i in 0..4 { x = f(x, i) }
let salin = x
for i in 0..3 { x = g(x, i) }
for i in 0..3 { x = h(x, i) }
wok(awal, salin, x)
var v = 0
for i in 0..3 { x, v = dua(x, i) }
wok(x, v)
var n = 0
for i in 0..3 { x, n = lihat(x, i) }
wok(len(x), n)
var y = [1]
for i in 0..7 { y = cabang(y, i) }
wok(y)
var z = []
for i in 0..5 { z = pilih(z, i) }
wok(z)
wok(pesan(|| pilih([1], 9)))
var b = [1]
for i in 0..3 { b = beranot(b, i) }
let bb = beranot(b, 9)
wok(b, bb)
var c = [1]
for i in 0..2 { c = teks(c, i) }
wok(c)
var p = P { isi: [1] }
let q = p
for i in 0..3 { p.isi = tulis(p.isi, i + 5) }
wok(p, q)
var d = [[1], [2]]
let e = d
for i in 0..3 { d[1] = f(d[1], i) }
d[0] = tulis(d[0], 7)
wok(d, e)
var s = [1, 2]
var lama = [0]
for i in 0..3 { s, lama = simpan(s, i) }
s[0] = 100
wok(s, lama)
let t = f(s, 1)
let u = f(s, 2)
wok(s, t, u) }"#),
    ("push berjenis lain di closure, arr::sum bukan angka (#1743)", r#"package main
fn pesan(f) { return match tangkap(f) { Ok(v) => "ok " + str(v), Err(g) => g.pesan } }
fn main() {
let f = |v| arr::push([1, 2][0:1], Some(-1))
wok(f(1), pesan(|| arr::push([1, 2], "a")), (|v| [1.5].push(v))(2), (|v| arr::push([1.5], v))(2)) 
let o = tangkap(u)
wok(o, pesan(|| arr::sum([{"a": 1}])), pesan(|| arr::product(["a"])), arr::sum([[1]][1:1])) }
fn u() { var v = Some(1)
v = [1.5].first()
return v }"#),
    ("struct dan enum tumbuh per bidang (#1744)", r#"package main
struct Q { pub isi: []int, pub n: int, pub nama: string = "q" }
enum M { A([]int), B }
struct R { pub mode: M, pub isi: []int }
struct Lain { pub isi: []int }
impl Q {
fn tambah(self, v) -> Q { return Q { isi: self.isi + [v], n: self.n + 1, nama: self.nama } }
fn dua(self, v) { Self { n: len(self.isi), isi: self.isi.push(v).push(v + 1), ...self } }
fn balik(self, v) { return Q { isi: self.isi + [v], n: len(self.isi), nama: self.nama + "x" } }
fn pilih(self, v) { if v % 2 == 0 { Q { isi: self.isi + [v], ...self } } else { self } }
fn awal(self, v) { if v == 1 { return self }
Q { isi: self.isi + [v], n: v, nama: self.nama } }
fn lain(self, v) { return Lain { isi: self.isi + [v] } }
fn silang(self) { return Q { n: self.isi[0], isi: self.isi + [self.n], nama: str(self.n) } }
fn bagi(self, v) { return Q { isi: self.isi + [10 / v], n: 100 / v, nama: self.nama } }
}
fn bebas(q: Q, v: int) -> Q { return Q { isi: q.isi + [v], n: q.n + len(q.isi), nama: q.nama } }
fn main() {
var q = Q { isi: [7], n: 0 }
let asal = q
for i in 0..3 { q = q.tambah(i) }
let tengah = q
for i in 0..2 { q = q.dua(i) }
wok(asal, tengah, q)
for i in 0..3 { q = q.balik(i) }
for i in 0..3 { q = q.pilih(i) }
for i in 0..3 { q = q.awal(i) }
wok(q, q.lain(5), q)
q = q.silang()
q = q.silang().tambah(3).silang()
wok(q)
for i in 0..3 { q = bebas(q, i) }
let r1 = q.tambah(1)
let r2 = q.tambah(2)
wok(q, r1, r2, tengah)
let g = tangkap(|| { var z = Q { isi: [1], n: 1 }
z = z.bagi(0)
z })
wok(g.unwrap_err().pesan)
var w = Q { isi: [1], n: 1 }
for i in 0..4 { let lama = w
w = Q { isi: w.isi + [i], n: w.n * 2, nama: w.nama }
w.isi[0] = i
wok(lama, w) }
var r = R { mode: M::A([5, 6]), isi: [1] }
for i in 0..2 { r = match r.mode { M::A(x) => R { mode: M::B, isi: r.isi + x }, M::B => R { mode: M::A([i]), isi: r.isi + [i] } }
wok(r) } }"#),
    ("tuple, cabang, rekursi berakumulator (#1744)", r#"package main
fn kumpul(xs, i, n) { if i >= n { return xs }
return kumpul(xs + [i], i + 1, n) }
fn rusak(xs, i) { if i == 0 { return xs }
let lama = xs
let h = rusak(xs + [i], i - 1)
return h + lama }
fn main() {
var t = ([0], 0, "a")
let awal = t
for i in 0..3 { t = (t.0 + [i], t.1 + i, t.2 + "b") }
let u = t
for i in 0..3 { t = (t.0.push(len(t.0)), len(t.0), t.2) }
wok(awal, u, t)
t = (t.0 + [t.1], t.0[0], t.2)
wok(t, u)
var k = ([1], [2])
for i in 0..3 { k = (k.0 + [i], k.1 + [len(k.0)]) }
wok(k)
var s = ([1], [2])
for i in 0..3 { s = (s.1 + [i], s.0 + [i]) }
wok(s)
var o = [0]
for i in 0..6 { let lama = o
o = if i % 3 == 0 { o + [i] } else if i % 3 == 1 { o.push(i).push(-i) } else { o }
if i == 4 { wok(lama) } }
wok(o)
for i in 0..4 { o = match i { 0 => o + [100], 1 => [5], n if n == 2 => { let c = o + [n]
c }, _ => o.push(9) } }
wok(o)
o = true $ o + [1] : o
wok(o)
var campur = [1]
for i in 0..3 { campur = if i == 1 { campur + ["x"] } else { campur + [i] } }
wok(campur)
let a = [9]
wok(kumpul([], 0, 5), kumpul([7], 0, 3), kumpul(a, 0, 3), a, rusak([1], 3), rusak(a, 2), a)
let f = [1, 2, 3].fold(([], 0), |p, x| (p.0 + [x * 2], p.1 + x))
let g = [1, 2, 3].fold(([], 0), |p, x| (p.0 + [p.1], p.1 + x))
wok(f, g)
var m = ([], 0)
for i in 0..3 { m = (m.0 + [m], m.1 + 1) }
wok(m)
let zs = o
o = tulis(o, 5)
wok(zs, o) }
fn tulis(x, v) { x[0] = v
return x + [v] }"#),
    ("geser, indeks hitungan, pengelompokan (#1747)", r#"package main
struct K { pub nilai: []int, pub nama: string }
fn cetak(t) { wok("cetak", t)
return [7] }
fn bfs(n: int) -> int {
  var q = [0]
  var lihat = 0
  while len(q) > 0 {
    let u = q[0]
    q = q[1:]
    lihat += 1
    for a in [2 * u + 1, 2 * u + 2] { if a < 0 { continue } }
    if 2 * u + 1 < n { q = q + [2 * u + 1] }
    if 2 * u + 2 < n { q = arr::push(q, 2 * u + 2) }
  }
  return lihat
}
fn potong(x: []int) -> []int { var y = x
y = y[1:]
y[0] = 99
return y }
fn main() {
  wok(bfs(100))
  // Alias: salinan sebelum geser tidak ikut berubah, begitu juga sesudah tumbuh di atas ekor yang dipotong.
  var a = [1, 2, 3, 4, 5]
  let salin = a
  a = a[1:]
  a[0] = 20
  a = a[:2]
  let tengah = a
  a = a + [30]
  a = a + [31]
  wok(a, tengah, salin)
  a = a[-2:]
  wok(a, len(a))
  a = a[2:]
  wok(a, len(a))
  a = a + [1] + [2]
  a = a[1:1]
  wok(a)
  let p = [1, 2, 3]
  wok(potong(p), p)
  wok(tangkap(|| { var z = [1, 2]
z = z[1:9]
z }).is_err())
  for x in salin { a = a + [x]
a = a[1:]
wok_(x, a, "") }
  wok("")
  var t = ["a", "b", "c"]
  t = t[1:]
  t = t + ["d"]
  wok(t)
  var k = K { nilai: [1, 2, 3], nama: "k" }
  let k0 = k
  k.nilai = k.nilai[1:]
  k.nilai = k.nilai + [4]
  k.nilai = k.nilai[1:]
  k.nilai = k.nilai + [5]
  wok(k, k0)
  var d = dict::new()
  d["q"] = [1, 2, 3]
  let d0 = d
  d["q"] = d["q"][1:]
  d["q"] = d["q"] + [4]
  wok(d, d0)
  var hitung = 0
  let f = || { hitung += 1
hitung }
  var m = [1, 2, 3, 4]
  m = m[f():]
  wok(m, hitung)
  let g = || m
  m = m[1:]
  m = m + [8]
  wok(m, g())
  // Indeks hitungan.
  var ks = [K { nilai: [], nama: "a" }, K { nilai: [], nama: "b" }]
  let ks0 = ks
  for i in 0..5 { ks[i % 2].nilai = ks[i % 2].nilai + [i] }
  wok(ks, ks0)
  var g2 = [[0], [1], [2]]
  for i in 0..4 { g2[(i + 1) % 3] = arr::push(g2[(i + 1) % 3], i * 10) }
  for i in 0..4 { g2[i % 3] += [i] }
  wok(g2)
  g2[1 - 1] = g2[1 - 1] + cetak("satu")
  g2[len(g2[0]) - 6] = g2[len(g2[0]) - 6] + [len(g2[0])]
  wok(g2)
  let ix = [2, 0, 1]
  g2[ix[1]] = g2[ix[1]] + [-1]
  g2[ix[0]] = g2[ix[0]][1:]
  wok(g2)
  wok(tangkap(|| { var h = [[1]]
h[ix[0] + 1] = h[ix[0] + 1] + cetak("jangan")
h }).is_err())
  // Pengelompokan, empat ejaan.
  var gr = dict::new()
  let kata = ["apel", "anggur", "jeruk", "ceri", "jambu"]
  for i, w in kata { gr[w[0]] = gr.get_or(w[0], []) + [w] }
  let gr0 = gr
  for i, w in kata { gr[str(len(w))] = dict::get_or(gr, str(len(w)), []) + [str(i)] }
  wok(gr)
  wok(gr0)
  var gi = dict::new()
  for i in 0..7 { gi = dict::set(gi, str(i % 3), dict::get_or(gi, str(i % 3), [100]) + [i]) }
  for i in 0..4 { gi[str(i)] = (gi.get(str(i)) ?? []) + [i * i] }
  for i in 0..2 { gi["z"] = gi.get("z").unwrap_or([]) + [i, i] }
  wok(gi)
  var u = dict { a: [1] }
  let uu = u
  u["a"] = u.get_or("a", []) + cetak("kanan")
  u["b"] = u.get_or("a", []) + [3]
  wok(u, uu)
}"#),
    ("ekor panik dan dict::merge beda lebar (#1750)", r#"package main
// `pilih` berujung `panik` di salah satu cabang, dan penggabungan dict beda lebar bilangan.
fn pilih(x, i) { if i > 5 { panik("besar " + str(i)) } else { x + [i] } }
fn pilih2(x, i) { match i { 0 => x, 9 => panik("sembilan"), _ => x + [i] } }
fn main() {
  wok(pilih([1], 3), pilih2([1], 0), pilih2([1], 4))
  var z = [0]
  for i in 0..5 { z = pilih(z, i)
z = pilih2(z, i) }
  wok(z, tangkap(|| pilih([1], 6)).unwrap_err().pesan, tangkap(|| pilih2([1], 9)).unwrap_err().pesan)
  let a: dict<string, u8> = {"a": 1}
  let b: dict<string, int> = {"b": 300}
  wok(dict::merge(a, b), dict::merge(b, a), a.merge(b), typeof(dict::merge(a, b)["a"]))
  let c: dict<string, i32> = {"c": -5}
  wok(dict::merge(a, c), dict::merge(c, b))
}"#),
    ("Option bersarang, larik awal enum, larik di dalam tuple (#1752)", r#"package main
enum E { A(int), B }
struct Q { pub v: _ }
struct F<T> { pub isi: T }
fn opsi() {
    let k: [][]Option<int> = [[Some(1)], [None]]
    let j = [[Some(1)], [None]]
    let m: []Option<int> = [None, Some(2)]
    wok(k, j, m)
    let d = {"k": 1, "z": [Some(1), None]}
    let z: []Option<int> = d["z"]
    wok(z, z[0].unwrap_or(9) + 1, z[1].is_none())
}
fn tumbuh() {
    var l = [E::A(6)]
    let s = l
    l = l + [7]
    wok(s, l, l[1] * 2)
    var o = [E::A(6)]
    o = arr::push(o, Some(8))
    wok(o)
    var kosong = [[]]
    let lama = kosong
    kosong = kosong + ["ab"]
    wok(lama, kosong, kosong[1] + "k")
}
fn bidang() {
    var q = Q { v: [2.5] }
    let s = q
    q.v = q.v + [nil]
    wok(s, q, q.v[1] == nil)
    let c = Q { v: [2.5, "a"] }
    wok(c.v + [nil])
}
fn dalam_tuple() {
    var d = {"z": (1, "dua", [3])}
    let s = d
    d["z"].2 += [4]
    wok(d, s)
    var f = F { isi: (1, "dua", [3]) }
    let t = f
    f.isi.2 += [4]
    wok(f.isi, t.isi)
}
fn main() { opsi(); tumbuh(); bidang(); dalam_tuple() }"#),
    ("kalimat sort_by dan statistik (#1754)", r#"package main
fn pesan(f) -> string { match tangkap(f) { Ok(v) => "ok " + str(v), Err(g) => g.pesan } }
fn main() {
    let a = [3, 1, 2]
    wok(arr::sort_by(a, |x, y| x - y), arr::sort_by(a, |x, y| (y - x) as float))
    wok(pesan(|| arr::sort_by(a, |x, y| x < y)))
    wok(pesan(|| arr::sort_by(a, |x, y| "a")))
    wok(pesan(|| arr::sort_by([1], |x, y| "a")))
    wok(pesan(|| arr::mean([1, "a"])))
    wok(pesan(|| arr::median(["a", "b"])))
    wok(pesan(|| arr::variance([true, false])))
    wok(pesan(|| arr::std_dev([1, nil])))
    wok(arr::mean([1, 2.5]), arr::median([1, 2, 4]), arr::variance([1, 3]), arr::std_dev([2, 4]))
    let h: f32 = 0.5
    wok(arr::mean([h, 1.5]), arr::median([h]))
    wok(pesan(|| arr::mean([])))
}"#),
    ("f32 bertag bertemu float di min, max, clamp (#1751)", r#"package main
fn hitung() {
    let h: f32 = 0.1
    let xs = [h, 1.5]
    wok(typeof(xs[0]), typeof(xs[1]))
    let ys = [h, 2, 1.5]
    wok(math::min(ys[0], 5.5), typeof(math::min(ys[0], 5.5)))
    wok(math::min(ys[0], ys[2]), typeof(math::min(ys[0], ys[2])))
    wok(math::min(ys[0], ys[1]), typeof(math::min(ys[0], ys[1])))
    wok(math::max(ys[0], ys[1]), typeof(math::max(ys[0], ys[1])))
    wok(math::min(math::sqrt(ys[0]), 5.5))
    wok(ys[0] + 1.5, typeof(ys[0] + 1.5), ys[0] + ys[1], typeof(ys[0] + ys[1]))
}
fn fungsi() {
    let h: f32 = 0.1
    let ys = [h, 2, 1.5]
    let xs = [h, 1.5]
    wok(math::clamp(ys[0], 0.05, 5.5), typeof(math::clamp(ys[0], 0.05, 5.5)))
    wok(math::clamp(ys[0], 0, 5), typeof(math::clamp(ys[0], 0, 5)))
    wok(math::clamp(ys[0], ys[2], 5), typeof(math::clamp(ys[0], ys[2], 5)))
    wok(math::clamp(ys[2], ys[0], 1), typeof(math::clamp(ys[2], ys[0], 1)))
    wok(arr::min(xs), typeof(arr::min(xs)), arr::max(xs))
    wok(arr::min(ys), typeof(arr::min(ys)))
    wok(xs.min(), arr::sort(xs), arr::sum(xs), typeof(arr::sum(xs)))
    wok(math::abs(ys[0]), typeof(math::abs(ys[0])))
    wok(math::pow(ys[0], 2), typeof(math::pow(ys[0], 2)))
    wok(math::pow(ys[0], ys[2]), typeof(math::pow(ys[0], ys[2])))
    wok(math::hypot(ys[0], ys[2]), typeof(math::hypot(ys[0], ys[2])))
    wok(math::atan2(ys[0], 1.5))
}
fn main() { hitung(); fungsi() }"#),
    ("x = f(x, i) bercabang, pengelompokan bertag (#1755)", r#"package main
fn cabang(x, i) { if i > 5 { x } else { x + [i] } }
fn lengan(x, i) { match i { 0 => x, 1 => x + [10], _ => { let k = i * 2
x + [k] } } }
fn tulis(x: []int, i: int) -> []int { if i > 1 { return x } else { return x + [i] } }
fn blok(x, i) { { let k = i + 1
x + [k] } }
fn main() {
    var a = [1]
    let lama = a
    for i in 0..8 { a = cabang(a, i) }
    wok(a, lama)
    var b = [1]
    for i in 0..4 { b = lengan(b, i) }
    wok(b)
    var c = [1]
    for i in 0..4 { c = tulis(c, i) }
    wok(c)
    var d = [1]
    for i in 0..4 { d = blok(d, i) }
    wok(d)
    var g = dict {}
    for i in 0..9 { g[str(i % 3)] = g.get_or(str(i % 3), []) + [i] }
    let salinan = g
    g["0"] = g.get_or("0", []) + ["x"]
    wok(g, salinan)
    g["s"] = "ab"
    wok(tangkap(|| { var h = dict { s: "ab" }
        h["s"] = h.get_or("s", []) + [1]
        h }).is_err())
}"#),
    ("larik beda jenis disambung di closure, fungsi, fold (#1756)", r#"package main
fn sambung(a, b) { return a + b }
fn main() {
    let ss = ["b", "a"]
    let xs = [1, 2]
    let h: f32 = 0.5
    wok((|p| p + ss)(xs), (|p| ss + p)(xs), (|p| p + ss + p)(xs), (|p| (p + ss)[0])(xs) + 1, (|p| len(p + ss))(xs))
    wok(sambung(xs, ss), sambung([h], [1.5]), sambung([1], [Some(2)]), sambung([], ss), sambung(xs, []))
    wok([1.5].fold([3], |a, b| a + ss), [1.5].fold([3], |a, b| a + ss.map(|x| x)))
    wok([1.5, 2.5].fold(xs, |a, b| a + ss.fold([], |c, d| c + [d])))
    wok([5, 6].reduce(|a, b| a + [1, 2].fold(ss, |c, d| { c = c.push(d)
        c }), ss))
    let t = ("x", 2)
    wok([3].fold(["q"], |a, b| a + ["x y", t[0]].reduce(|c, d| { c = c + [(d, 1)]
        c + [len(c)] }, [])))
    wok([1, 2].map(|v| (1, 2)).reduce(|v, w| v + [3].reduce(|x, y| x + [[(y, 1)]], [1, 2]), ss.fold([], |x, y| x + [y])))
}"#),
    ("nilai campur lewat wadah 1 (#1721)", r#"package main
fn main() { let f: f32 = 0.7
 let t = [f, "t"]
 wok(math::degrees(t[0]), math::radians(t[0]), math::log(t[0], 2), math::sqrt(t[0])) }"#),
    ("nilai campur lewat wadah 2 (#1721)", r#"package main
fn main() { let d = dict { l: [1, 2] }
 let f = |x| { var y = x
 y["l"][0] = 9
 y }
 wok(f(d), d) }"#),
    ("nilai campur lewat wadah 3 (#1721)", r#"package main
fn main() { let t = [1, "t"]
 let a = arr::enumerate([t[0]])
 wok(a)
 let g = || { let k = |x| arr::enumerate(x)
 k([1, 2]) }
 wok(g()) }"#),
    ("rantai + beda jenis ke field, dict, tuple (#1756)", r#"package main
struct P { pub xs: []int, pub s: string }
fn main() {
    var p = P { xs: [1], s: "a" }
    p.xs = p.xs + [1.5] + [2]
    wok(p, typeof(p.xs[1]))
    var q = P { xs: [1], s: "a" }
    q.xs = q.xs + [2] + ["x"] + [3]
    wok(q)
    var d = {"k": [1]}
    d["k"] = d["k"] + [3] + ["x"]
    var t = ([1], 0)
    t = (t.0 + [1.5] + [2], 1)
    wok(d, t)
}"#),
    ("dict campur lewat dict::set di Option dan larik (#1760)", r#"package main
fn isi(d) { return Some(dict::set(d, "k", 1.5)) }
fn main() {
    let d = {"a": 1, "b": "x"}
    wok(Some(1).map(|z| dict::set(d, "k", 1.5)), Some(1).map(|z| dict::remove(d, "a")))
    wok(isi(d), isi({"q": 1}))
    var a = [d]
    a = arr::push(a, dict::set(d, "k", 1.5))
    a = a.push({"a": "z", "b": 2})
    wok(a, a[1]["k"], a[2]["a"], a[2]["b"] + 1, a[0]["a"] + 1)
    wok([1].map(|z| d), [1].map(|z| dict::set(d, "k", 2)))
}"#),
    ("zip dan fold atas larik di dalam nilai bertag (#1761)", r#"package main
fn opsi(b, x) { if b { return Some(x) } return None }
fn main() {
    var xs = [3, 1, 2]
    let t = [1, [3, 1, 2], Some(3), None]
    wok(t[1].zip([4, 5, 6]), t[1].zip(xs), t[2].zip(Some(4)))
    wok(t[1].fold(xs, |a, x| a.push(opsi(true, x))))
    wok(t[1].reduce(|a, x| a.push(opsi(x > 1, x)), xs))
    wok(xs, t)
}"#),
    ("store u64 ke larik int, lajur yang muat (#1763)", "package main\npub fn main() {\n var ns = [1, 2, 3]\n ns = u64x2(1, 2).store(ns, 0)\n wok(ns, typeof(ns[0]))\n}"),
    ("nama konstruktor tidak tertukar (#1700)", r#"package main
enum G<T> { V(T), W }
fn main() { let f = G::V
let g = Some
let h = Ok
wok(typeof(f), typeof(g), typeof(h))
wok(f, g, h) }"#),
    ("isi Some/Ok berbeda jenis di beberapa cabang (#1764)", r#"package main
enum K<T> { Isi(T), Kosong }
struct S<T> { i: T }
fn a() -> Option<int> { return Some(1) }
fn b() -> Option<string> { return Some("x") }
fn kembali(n) { if n > 2 { return Some("a") }
if n > 1 { return None }
return Some(1.5) }
fn larik(xs, n) { if n > 2 { return Some([("=", n)]) }
return Some(arr::map(xs, |x| [x])) }
fn hasil(n) { if n > 2 { return Err("salah") }
if n > 1 { return Ok("a") }
return Ok(1) }
fn enumnya(n) { if n > 2 { return K::Isi("a") }
return K::Isi(1) }
fn structnya(n) { if n > 2 { return S { i: "a" } }
return S { i: 1 } }
fn dalam(n) { if n > 2 { return (1, [Some("a")]) }
return (2, [Some(1)]) }
fn lengan(n) { return match n { 1 => Some("a"), 2 => Some([1]), _ => None } }
fn panggil(c) = c $ a() : b()
fn main() {
wok(kembali(1), kembali(2), kembali(3), larik([1], 1), larik([1], 3))
wok(hasil(1), hasil(2), hasil(3), enumnya(1), enumnya(3), structnya(1), structnya(3))
wok(dalam(1), dalam(3), lengan(1), lengan(2), lengan(3), panggil(true), panggil(false))
wok([1, 3].map(|n| if n > 2 { Some("a") } else { Some(1) }), {"a": a(), "b": b()})
match kembali(3) { Some(v) => wok("isi", v, typeof(v)), None => wok("kosong") } }"#),
    ("var modul [] yang isinya tidak terbaca (#1765)", r#"package main
var jejak = []
var isi = []
struct K { a: []string }
fn catat(s) { isi = arr::push(isi, s) }
fn bikin(n) { return "a" }
fn main() {
let k = K { a: jejak }
let s: []string = jejak
wok(k, s, len(jejak), jejak == [], jejak.first())
catat(bikin(1))
catat(2)
wok(isi, isi[0] + "b") }"#),
    ("return berjenis lain yang baru terbaca saat diturunkan (#1767)", r#"package main
fn isi(a, b) { var o = []
for _, x in a { o = arr::push(o, ("=", x)) }
for _, x in b { o = arr::push(o, ["=", x]) }
return Some(o) }
fn g(a, b) { var o = [["=", 1]]
match isi(a, b) { Some(t) => { return t }, None => {} }
return o }
fn h(o, n) { match o { Some(v) => { return v }, None => {} }
return n }
fn main() { wok(g([2], [7]), typeof(g([2], [])))
wok(h(Some("a"), 1), h(None, 2), h(Some([1.5]), 3)) }"#),
    ("alternasi pola varian, tuple, dan nama berjenis lain (#1771)", r#"package main
enum E { K, L, N(int), T(string), P(int, string), F { a: int, b: float } }
fn isi(e) { return match e { N(x) | T(x) => x, K | L => "kl", _ => "lain" } }
fn jenis(e) { match e { E::K | E::L => { return "kosong" }
E::N(_) | E::T(_) => { return "satu" }
_ => { return "banyak" } } }
fn main() {
wok(isi(E::N(3)), isi(E::T("t")), isi(E::L), isi(E::P(1, "a")), jenis(E::L), jenis(E::T("x")), jenis(E::P(1, "a")))
match Some(1) { None | Some(1) => wok("a"), _ => wok("lain") }
match Some(2) { None | Some(1) => wok("a"), _ => wok("lain") }
match (1, E::K) { (1, K | L) => wok("t"), _ => wok("lain") }
match (1, E::T("z")) { (1, N(x) | T(x)) => wok("t", x), _ => wok("lain") }
match [E::K, E::L] { [K | L, L] => wok("t"), _ => wok("lain") }
let f = E::F { a: 1, b: 2.5 }
match f { F { a, b } | P(a, b) => wok(a, b), _ => wok("lain") }
match E::P(3, "q") { F { a, b } | P(a, b) => wok(a, b), _ => wok("lain") }
for _, v in [E::K, 3, "a", E::N(1)] { match v { K | 3 => wok("a"), L | "a" => wok("b"), _ => wok("lain") } }
let r = if 1 > 2 { Ok(1) } else { Err("e") }
let g = match r { Ok(v) | Err(v) => |x| str(v) + str(x) }
wok(g(1))
match [1, 2, 3] { [] | [_] => wok("pendek"), [a, ...] | [_, a] => wok("awal", a) }
}"#),
    ("fungsi tanpa anotasi yang kadang tidak menjawab nilai (#1768)", r#"package main
struct S { n: int }
impl S { fn cari(self, x) { if x == self.n { return "ketemu" } }
fn tanya(self, o) { let v = o?
return v + self.n } }
fn kadang(n) { if n > 0 { return 1 } }
fn opsi(n) { if n > 0 { return Some(1) } }
fn ulang(n) { for i in 0..n { if i == 2 { return i } }
wok("habis") }
fn telanjang(n) { if n > 0 { return }
return 5 }
fn lengan(o) { match o { Some(v) => { return v }, None => {} } }
fn tunda(n) { defer wok("d")
if n > 0 { return n } }
fn isi(x) { let v = x?
wok("isi", v) }
fn campur(x) { let v = x?
let w = v.first()?
return w }
fn buka(o) { if let Some(v) = o { return v } }
fn dua(n) { if n > 0 { return 1 } else { wok("nol") } }
fn main() {
wok(buka(Some(1)), buka(None), dua(1), dua(0))
wok([1, 2, 3].map(|x| { if x > 1 { return x * 2 } }))
wok(kadang(1), kadang(0), opsi(1), opsi(0), ulang(5), ulang(1), telanjang(1), telanjang(0))
wok(lengan(Some(1)), lengan(None), tunda(1), tunda(0))
wok(isi(Some(1)), isi(None), isi(Ok("a")), isi(Err("e")))
wok(campur(Ok([1])), campur(Err("e")), campur(Ok([])))
let s = S { n: 1 }
wok(s.cari(1), s.cari(2), s.cari(2) == (), typeof(s.cari(2)), s.tanya(Some(2)), s.tanya(None))
let f = |n| { if n > 0 { return "a" }
if n < 0 { return 2 } }
wok(f(1), f(0), f(-1)) }"#),
];
