---
judul: Catatan rilis 0.7.0
menu: Catatan rilis
ringkas: Yang baru di JRG 0.7.0, lalu isi 0.6.5 dan 0.6.4.
---
## 0.7.0

`f32` dan `f128` sungguhan, vektor SIMD, biner `--release` dan `-g`, 21 modul `std/` baru, dan `--emit-llvm` yang tidak lagi
menumpuk memori.

### Memutus

- **`f32` sekarang pecahan 32 bit sungguhan** di semua mesin; dulu cuma nama lain `float`. `let x: f32 = 0.1` dibulatkan
  ke 32 bit, `f32` lawan `float` menghasilkan `float`, dan bilangan bulat yang tidak tepat di 32 bit ditolak.
- **`let POLA = e else { .. }` mengikat semua nama di polanya.** Dulu nama berhuruf kapital dan pola `|` dilewati tanpa
  pesan, jadi nilai lama yang terbaca.

### Ditambah

- **`f128`**, pecahan 128 bit, di semua mesin kecuali `--jit`.
- **Vektor SIMD** (`f32x4`, `f64x2`, `i32x8`, ..): aritmetika per lajur, `load`/`store`, `shuffle`, dan reduksi. Luapan lajur
  bulat diperiksa seperti `int`.
- **`jrgc --release`**, juga `jrgm build --release`: biner native dengan optimasi penuh. `jrgm run`, `build` dan `test`
  menerima `--emit-llvm`.
- **`-g`**: info debug, jadi `gdb` dan `perf` menyebut nama fungsi, baris, dan isi variabel JRG.
- **21 modul `std/` baru**: `acak`, `bitset`, `cek_digit`, `desimal`, `durasi`, `ejaan`, `geo`, `hari_kerja`, `matriks`, `nik`,
  `pecahan`, `relatif`, `rentang`, `romawi`, `statistik`, `terbilang`, `trie`, `ukuran`, `urut_alami`, `validasi`, `yaml`.
- **`jrgm lint` memperingatkan `s[0] == "-"`**: isi teks per indeks adalah `rune`, jadi pembandingannya selalu `false`. Tulis `'-'`.
- **`jrgc --version` menyebut tanggal bangunnya** di biner rilis.
- **Ikon berkas.** Pemasang ikut mendaftarkan logo JRG untuk berkas `.jrg` di pengelola berkas Linux, macOS, dan
  Windows, dan untuk `jrgm.toml` di Linux. Dicabut dengan `ikon/pasang.sh --copot` atau `ikon\pasang.ps1 -Copot` dari
  arsip rilis.
- **Pemasang Windows**: `irm https://raw.githubusercontent.com/Olsyren/jrg/main/rilis/pasang.ps1 | iex` memeriksa
  checksum, memasang untuk satu pemakai tanpa hak administrator, dan menambah `PATH`.

### Diperbaiki

- **Memori program `--emit-llvm` tidak lagi menumpuk** di loop panjang, closure yang menulis tangkapannya, goroutine, channel,
  dan `dok::serve`. Beberapa pemakaian memori yang sudah dilepas ikut ditutup.
- **Jawaban salah tanpa pesan di `--emit-llvm`**: membaca kunci dict yang tidak ada tidak lagi menyisipkannya, `d["z"] += 2` atas
  kunci yang belum ada ditolak, dan argumen dihitung tepat sekali.
- **`--emit-llvm` di macOS** gagal untuk program yang memakai pustaka bawaan `jrgc`, karena paketnya menunjuk ke folder mesin
  pembangunnya.
- **Tulisan lewat indeks hilang di `--vm`, `--jit`, dan `--emit-llvm`** kalau indeksnya sendiri mengganti wadahnya (`a[f()] = 42` dengan `f`
  mengisi ulang `a`).
- **Nilai bawaan field dihitung di berkas struct-nya.** Dulu `struct K { a: int = N }` membaca `N` milik tempat `K {}` ditulis,
  dan modul yang nilai bawaannya memakai nama privat tidak bisa dipakai dari luar.
- **`str(x)` memakai `to_string` milik tipenya**, seperti `wok(x)`.
- **`--jit`**: baca dan tulis ke memori larik yang sudah dilepas.
- **`dok::serve`** tidak memutar CPU penuh atau memutus klien saat jatah berkas habis.
- Semua halaman `--help` lengkap dalam bahasa Inggris.

### Keamanan

- `jrgm update` memeriksa dependensi dengan aturan yang sama dengan `build`: paket git tidak bisa menarik folder di luar salinannya.
- Arsip `tar` jahat tidak lagi mematikan program.

### Platform

- Biner Linux jalan di glibc 2.35 ke atas (Ubuntu 22.04, Debian 12), dan biner Windows tidak butuh paket Visual C++. Rilis
  dibatalkan kalau salah satunya berubah.

### Batas yang diketahui

- Di interpreter dan `--vm`, `u128` mulai dari 2^127 tampil sebagai bilangan negatif. `--emit-llvm` benar.
- `--emit-llvm` di Windows belum diuji.

## 0.6.5

Rilis perawatan. Perilaku program tidak berubah: IR LLVM yang dihasilkan untuk 667 program uji sama persis byte demi
byte dengan 0.6.4.

- **Backend `--emit-llvm` menjadi mesin utama JRG.** Pengembangan berikutnya dipusatkan di sana; interpreter, VM, JIT
  dan WebAssembly tetap didukung dan diuji, tapi untuk sementara tidak mendapat fitur baru.
- **Langkah pertama menuju bilangan bulat berlebar pilihan.** Lebar `int` milik program sekarang diputuskan di satu
  tempat di dalam kompilator LLVM, persiapan untuk `i32` dan `i128` di samping `int` 64 bit. Untuk sekarang `int`
  tetap 64 bit di backend itu.
- Repo sumber: `cargo test` di salinan publik tidak lagi gagal karena pesan bawaan berbahasa Inggris.

## 0.6.4

0.6.4 membawa `--bebas` (program JRG sebagai kernel tanpa sistem operasi), backend `--emit-llvm` yang jauh lebih dekat
ke interpreter dan VM, `--jit` yang lebih cepat, dan sekitar seratus perbaikan keamanan dari audit. Beberapa perubahan
bisa membuat program lama berperilaku lain; daftarnya di bawah.

### Baru

- **`--bebas`: program JRG jadi kernel x86_64 tanpa sistem operasi.** `jrgc f.jrg --bebas` menyusun program jadi kernel
  yang boot di QEMU; `--img` membuat image UEFI untuk flashdisk, `--layar` memakai konsol framebuffer, `--berkas DIR`
  menanam sistem berkas RAM. `asli::` menyentuh port, memori, MSR, interupsi, tabel halaman dan layar; papan ketik
  PS/2 dan USB (xHCI) terbaca lewat `tok()`.
- **`Option` bisa diurutkan**, seperti di Rust: `None < Some(..)`, dua `Some` dibandingkan isinya. `<`, `sort`,
  `sort_desc`, `min`/`max` atas daftar hasil yang mungkin kosong sekarang jalan.
- **`jrgm lint` memperingatkan SQL yang disusun dari data** (`"SELECT .. " + nama`, templat) **dan perintah lewat
  `sh -c`**, dengan lokasi dan jalan keluarnya (`?` dan argumen terpisah).
- **LSP**: `references`, `documentHighlight`, `prepareRename`, `rename`.
- **Pesan menuntun untuk kebiasaan bahasa lain** (`elif`, `def`, `function`, `for (;;)`, ternary `?:`): satu galat
  yang menyebut padanan JRG, bukan galat beruntun.
- Mesin [Praktik](../index.html) di situs ini memakai VM bytecode di WebAssembly, jadi rekursi dalam jalan di peramban.

### Bisa memutus program lama

- **`json::stringify`, `json::pretty` dan `dok::json_encode` menolak struct yang punya field privat.** Dulu field
  privat ikut tertulis ke JSON (mis. hash sandi), padahal `json::get`/`keys` menyembunyikannya. Sekarang tidak ada
  yang bocor dan tidak ada yang dibuang diam-diam: pesannya menyebut field-nya dan jalan keluarnya (beri `pub`, atau
  susun dict berisi field yang boleh keluar).
- **`int` lawan `float` dibandingkan tepat.** `9007199254740993 == 9007199254740992.0` dulu `true`, karena bilangan
  bulat dibulatkan dulu ke `float`; jadi `==` tidak transitif dan `sort` atas angka campur bisa salah urut.
- **`a |> f(x)` berarti `f(a, x)` di semua mesin, dan `a` dievaluasi lebih dulu.** `--vm`/`--jit` dulu
  menjalankannya sebagai `(f(x))(a)`; argumen bernama dan sebar (`a |> f(b: 1)`, `a |> f(...xs)`) sekarang benar.
- **`spawn |x| { .. }` menolak nama yang belum ada**, dan `spawn { .. }` selalu membawa SALINAN variabel.
- **Lebar, panjang dan jumlah negatif disebut apa adanya** (`str::center: lebar tidak boleh negatif`), bukan
  "index tidak boleh negatif".

### Lebih cepat dan lebih konsisten

- `--emit-llvm` menjawab sama dengan interpreter dan VM di 651 dari 690 program uji (dulu 629); sisanya ditolak keras
  dengan alasan yang disebut, terutama `int` 64 bit di backend itu. Di antaranya `a.fill(v)` yang dulu menjawab salah
  tanpa pesan, `s.parse_int()`, sebar varian enum ke struct, dan `defer` dengan argumen bernama.
- `--jit`: tujuh dari sembilan kernel acuan dalam 1,3 kali waktu `--emit-llvm`; angkanya di [Benchmark](benchmark.html).

### Keamanan

Sekitar seratus temuan audit ditutup sejak 0.6.1, di antaranya:

- `--emit-llvm` dan `--bebas`: beberapa use-after-free (arena yang dipulihkan di loop, pola alternasi yang ditangkap
  closure, pelepasan handle FFI), nilai `let` yang ikut berubah lewat salinan dangkal, field privat yang terbaca lewat
  wadah campur, dan `var f: fn` belum diisi yang dipanggil.
- `--bebas`: `asli::` tidak bisa lagi melepas atau memetakan ulang bingkai yang masih dipakai atau halaman penjaga;
  sistem berkas RAM tidak menyimpan penunjuk basi; `--berkas` tidak mengikuti tautan simbolik keluar folder.
- `dok::serve`/WebSocket: satu koneksi tidak bisa lagi menghabiskan anggaran badan server; `HEAD`/`204` tanpa badan.
- `dok::render` tidak bisa diputari lewat `<!-- <script>` di dalam `<script>` atau entitas angka (`&#58`).
- `re::` tidak lagi beku pada pengulangan bersarang atas pola kosong; `jwt::verify` tidak lagi kuadratik.
- `wasm::batas_langkah` tidak bisa diputari; LEB128 kepanjangan ditolak.
- Field privat tidak lagi bisa disalin lewat sebar ke struct atau varian lain.
- `let`/`const` tidak bisa lagi ditulis ulang di dalam `select ... default`, kapasitas `make_chan` atau nilai bawaan
  field.

Rincian lengkapnya di [CHANGELOG.md](https://github.com/Olsyren/jrg/blob/main/CHANGELOG.md).

## Memasang

Lihat [Pasang](pasang.html). Biner tersedia untuk Linux (x86_64, aarch64), macOS (Intel, Apple Silicon), Windows
(x86_64), dan Termux, masing-masing dengan checksum SHA-256. Arsipnya sudah membawa runtime untuk `--emit-llvm`, jadi
yang perlu dipasang sendiri cuma `clang`.

## Yang belum

Lihat [Yang belum jadi](batasan.html).
