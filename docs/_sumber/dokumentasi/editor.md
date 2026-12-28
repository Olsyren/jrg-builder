---
judul: Editor, REPL, dan IDE
menu: Editor dan IDE
ringkas: Penyunting di terminal, server bahasa untuk editor favoritmu, dan JRG IDE++ untuk komputer dan HP.
---
## jrgedit

`jrgc --sunting` membuka penyunting layar penuh bergaya nano. Penyunting ini ditulis dalam JRG dan ikut di dalam
`jrgc`, jadi selalu tersedia.

```sh
jrgc --sunting program.jrg
jrgc --sunting a.jrg b.jrg:120     # beberapa berkas; buka b.jrg di baris 120
jrgc --sunting proyek/             # jelajahi isi folder
```

| Tombol | Gunanya |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Q</kbd> | simpan / keluar |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | urung / ulang |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>P</kbd> | cari / ganti |
| <kbd>Ctrl</kbd>+<kbd>R</kbd> | simpan lalu jalankan; sesudahnya kursor pindah ke letak galat |
| <kbd>Alt</kbd>+<kbd>P</kbd> | periksa tanpa menjalankan |
| <kbd>Ctrl</kbd>+<kbd>O</kbd> | buka berkas lain; <kbd>Alt</kbd>+panah pindah berkas |
| <kbd>Shift</kbd>+panah, <kbd>Ctrl</kbd>+<kbd>C</kbd>/<kbd>X</kbd>/<kbd>V</kbd> | pilih, salin, potong, tempel |
| <kbd>F1</kbd> atau <kbd>Esc</kbd> | daftar tombol lengkap |

Ada penyorotan sintaks, kurung yang menutup sendiri, indentasi yang mengikuti baris sebelumnya, dan tetikus.

## REPL

`jrgc` tanpa argumen membuka REPL. Panah atas/bawah menelusuri riwayat, blok yang belum tertutup dilanjutkan
otomatis, dan galat tidak mengakhiri sesi.

| Perintah | Gunanya |
|---|---|
| `:cari kata`, `:doc nama`, `:daftar ns` | menemukan fungsi bawaan |
| `:tipe ekspresi` | tipe tanpa mencetak nilainya |
| `:simpan berkas.jrg` | tulis sesi jadi program yang bisa dijalankan |
| `:riwayat`, `:hapus`, `:keluar` | riwayat, mulai ulang, keluar |

## Server bahasa (LSP)

`jrgc --lsp` (atau `jrgm lsp`) adalah server Language Server Protocol. Editor yang mendukung LSP mendapat: galat dan
peringatan sambil mengetik, pelengkapan nama (termasuk seluruh fungsi bawaan), keterangan saat kursor di atas nama,
lompat ke definisi, dan daftar simbol berkas.

Contoh untuk Neovim:

```teks
vim.lsp.start({ name = "jrg", cmd = { "jrgc", "--lsp" }, root_dir = vim.fn.getcwd() })
```

Di VS Code, pakai ekstensi LSP generik dengan perintah `jrgc --lsp` untuk berkas `*.jrg`.

## JRG IDE++

[JRG IDE++](../ide.html) adalah penyunting kode untuk JRG, JavaScript, Python, C, dan bahasa lain,
dan pelayannya ditulis dengan JRG sendiri. Isinya saran ketik, panel Masalah, terminal, panel Git, dan pembungkus proyek
jadi APK.

| Sistem | Yang diunduh | Cara membukanya |
|---|---|---|
| Android 8 ke atas (arm64) | APK | pasang APK-nya |
| Linux x86_64 (Ubuntu 22.04, Debian 12, atau lebih baru) | arsip `.tar.gz` | bongkar, lalu `./jrg-ide`; `./jrg-ide --menu` memasang ikonnya |
| macOS 11 ke atas (Apple Silicon, Intel) | arsip `.tar.gz` | bongkar, lalu buka `JRG IDE++.app` |
| Windows 10/11 | arsip `.zip` | ekstrak semua, lalu buka `JRG IDE++.cmd` |

Semuanya bisa diunduh langsung dari [halaman JRG IDE++](../ide.html#unduh). Di komputer, IDE-nya terbuka di peramban
yang sudah terpasang; di Android ia bisa memasang Ubuntu atau Debian di dalam aplikasi, tanpa root. Terminal penuh di
Windows butuh [Git for Windows](https://gitforwindows.org).

### Memeriksa unduhan

Paketnya belum bersertifikat, jadi Windows dan macOS bisa menampilkan peringatan saat pertama dibuka. Cocokkan dulu
checksum-nya: unduh `SHA256SUMS` dari [halaman JRG IDE++](../ide.html#unduh), taruh di folder yang sama dengan
unduhanmu, lalu:

```sh
sha256sum -c SHA256SUMS --ignore-missing          # Linux, Termux
shasum -a 256 -c SHA256SUMS --ignore-missing      # macOS
```

Di Windows, bandingkan hasil perintah PowerShell ini dengan barisnya di `SHA256SUMS`:

```teks
Get-FileHash .\nama-berkas.zip -Algorithm SHA256
```

Kalau cocok, izinkan: di Windows **More info > Run anyway**, di macOS **System Settings > Privacy & Security > Open
Anyway**. Kalau tidak cocok, jangan dibuka; unduh ulang.

### Menjalankan dari sumber

Tidak ada yang perlu dikompilasi. Yang dibutuhkan cuma [JRG](pasang.html) 0.7.0 atau lebih baru.

```sh
git clone https://github.com/Olsyren/jrg-ide
cd jrg-ide
jrgm run          # lalu buka http://127.0.0.1:8080
```

Kalau dijalankan begini, pelayannya tidak terkunci: program lain di komputer yang sama bisa memakainya. Paket yang
diunduh memasang kuncinya sendiri.
