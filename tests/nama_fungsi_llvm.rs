// Nama nilai fungsi di biner LLVM tanpa optimasi. Berkas sendiri: tabel `llvm_parity` cuma memakai tingkat bawaan.

/// #1700: penaut menyatukan dua konstruktor yang isinya sama, jadi `H::V` menyebut dirinya `G::V` di `-O0` dan `-g`.
#[test]
fn konstruktor_seisi_tidak_tertukar_namanya_tanpa_optimasi() {
    if std::process::Command::new("clang").arg("--version").output().is_err() { eprintln!("lewati: clang tidak ada"); return; }
    let dir = std::env::temp_dir().join(format!("jrg-nama-fn-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("p.jrg"), "package main\nenum G { V(int), C }\nenum H { V(int), C }\nfn a(x: int) -> int { return x + 1 }\n\
        fn b(x: int) -> int { return x + 1 }\nfn main() {\n let p = G::V\n let q = H::V\n let r = a\n let s = b\n\
        wok(p, q, typeof(p), typeof(q), r, s)\n wok(p(1), q(1), r(1), s(1))\n}\n").unwrap();
    for bendera in ["-O0", "-g", "-O3"] {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_jrgc")).args(["p.jrg", "--emit-llvm", bendera, "-o", "./p.bin"])
            .current_dir(&dir).env("JRG_SOPAN", "1").output().unwrap();
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(),
            "<ctor G::V> <ctor H::V> enum_ctor:G::V enum_ctor:H::V <fn a> <fn b>\nG::V(1) H::V(1) 2 2",
            "{bendera}: {}", String::from_utf8_lossy(&o.stderr));
    }
    let _ = std::fs::remove_dir_all(&dir);
}
