---
judul: Release notes 0.7.0
menu: Release notes
ringkas: What is new in JRG 0.7.0, then 0.6.5 and 0.6.4.
---
## 0.7.0

True `f32` and `f128`, SIMD vectors, `--release` and `-g` binaries, 21 new `std/` modules, and an `--emit-llvm` that no longer
piles up memory.

### Breaking

- **`f32` is now a real 32-bit float** on every engine; it used to be another name for `float`. `let x: f32 = 0.1` is
  rounded to 32 bits, `f32` with `float` gives `float`, and an integer that 32 bits cannot hold exactly is refused.
- **`let PATTERN = e else { .. }` binds every name in its pattern.** Capitalised names and `|` patterns used to be skipped
  without a message, so the old value was read.

### Added

- **`f128`**, a 128-bit float, on every engine except `--jit`.
- **SIMD vectors** (`f32x4`, `f64x2`, `i32x8`, ..): lane-wise arithmetic, `load`/`store`, `shuffle`, and reductions. Overflow
  in an integer lane is checked, as with `int`.
- **`jrgc --release`**, also `jrgm build --release`: a fully optimised native binary. `jrgm run`, `build` and `test` accept
  `--emit-llvm`.
- **`-g`**: debug info, so `gdb` and `perf` name JRG functions, lines, and variable contents.
- **21 new `std/` modules**: `acak`, `bitset`, `cek_digit`, `desimal`, `durasi`, `ejaan`, `geo`, `hari_kerja`, `matriks`, `nik`,
  `pecahan`, `relatif`, `rentang`, `romawi`, `statistik`, `terbilang`, `trie`, `ukuran`, `urut_alami`, `validasi`, `yaml`.
- **`jrgm lint` warns about `s[0] == "-"`**: indexing a string gives a `rune`, so that comparison is always `false`. Write
  `'-'`.
- **`jrgc --version` names its build date** in release binaries.
- **File icons.** The installer also registers the JRG logo for `.jrg` files in the file manager on Linux, macOS, and
  Windows, and for `jrgm.toml` on Linux. Remove them with `ikon/pasang.sh --copot` or `ikon\pasang.ps1 -Copot` from the
  release archive.
- **A Windows installer**: `irm https://raw.githubusercontent.com/Olsyren/jrg/main/rilis/pasang.ps1 | iex` checks the
  checksum, installs for one user without administrator rights, and adds the folder to `PATH`.

### Fixed

- **Memory in `--emit-llvm` programs no longer piles up** in long loops, closures that write their captures, goroutines,
  channels, and `dok::serve`. Several uses of already freed memory were closed too.
- **Wrong answers without a message in `--emit-llvm`**: reading a missing dict key no longer inserts it, `d["z"] += 2` on a
  missing key is refused, and arguments are evaluated exactly once.
- **`--emit-llvm` on macOS** failed for programs that use `jrgc`'s bundled library, because the package pointed at a folder
  on the build machine.
- **Writes through an index were lost on `--vm`, `--jit`, and `--emit-llvm`** when the index itself replaced the container
  (`a[f()] = 42` where `f` reassigns `a`).
- **Field defaults are evaluated in the struct's own file.** `struct K { a: int = N }` used to read the `N` of the place where
  `K {}` was written, and a module whose defaults use private names could not be used from outside.
- **`str(x)` uses the type's `to_string`**, like `wok(x)`.
- **`--jit`**: reads and writes to freed array memory.
- **`dok::serve`** no longer spins the CPU or drops clients when it runs out of file handles.
- Every `--help` page is complete in English.

### Security

- `jrgm update` checks dependencies with the same rules as `build`: a git package cannot pull in a folder outside its copy.
- A malicious `tar` archive no longer kills the program.

### Platforms

- Linux binaries run on glibc 2.35 and newer (Ubuntu 22.04, Debian 12), and the Windows binary needs no Visual C++
  package. A release is stopped if either changes.

### Known limits

- On the interpreter and `--vm`, a `u128` from 2^127 up shows as a negative number. `--emit-llvm` is right.
- `--emit-llvm` on Windows has not been tested.

## 0.6.5

A maintenance release. Program behaviour does not change: the LLVM IR produced for 667 test programs is byte-for-byte
identical to 0.6.4.

- **The `--emit-llvm` backend becomes JRG's main engine.** Further development is focused there; the interpreter, the
  VM, the JIT and WebAssembly stay supported and tested, but get no new features for now.
- **A first step towards selectable integer widths.** The width of a program's `int` is now decided in one place
  inside the LLVM compiler, preparing for `i32` and `i128` next to the 64-bit `int`. For now `int` stays 64-bit on
  that backend.
- Source repository: `cargo test` in the public copy no longer fails because messages default to English.

## 0.6.4

0.6.4 brings `--bebas` (a JRG program as a kernel with no operating system), an `--emit-llvm` backend much closer to
the interpreter and the VM, a faster `--jit`, and about a hundred security fixes from the audit. Some changes can make
old programs behave differently; they are listed below.

### New

- **`--bebas`: a JRG program becomes an x86_64 kernel with no operating system.** `jrgc f.jrg --bebas` builds a kernel
  that boots in QEMU; `--img` makes a UEFI image for a USB stick, `--layar` uses a framebuffer console, `--berkas DIR`
  embeds a RAM file system. `asli::` reaches ports, memory, MSRs, interrupts, page tables and the screen; PS/2 and USB
  (xHCI) keyboards are read through `tok()`.
- **`Option` can be ordered**, as in Rust: `None < Some(..)`, two `Some` compare their contents. `<`, `sort`,
  `sort_desc`, `min`/`max` over lists of results that may be empty now work.
- **`jrgm lint` warns about SQL built from data** (`"SELECT .. " + name`, templates) **and commands run through
  `sh -c`**, with a location and the way out (`?` and separate arguments).
- **LSP**: `references`, `documentHighlight`, `prepareRename`, `rename`.
- **Guidance for habits from other languages** (`elif`, `def`, `function`, `for (;;)`, `?:` ternary): one error that
  names the JRG equivalent, not a cascade.
- The [Practice](../index.html) engine on this site runs the bytecode VM in WebAssembly, so deep recursion works in the
  browser.

### Can break old programs

- **`json::stringify`, `json::pretty` and `dok::json_encode` refuse a struct with private fields.** Private fields used
  to be written to the JSON (e.g. a password hash) even though `json::get`/`keys` hide them. Now nothing leaks and
  nothing is dropped silently: the message names the field and the way out (add `pub`, or build a dict holding the
  fields that may leave).
- **`int` against `float` compares exactly.** `9007199254740993 == 9007199254740992.0` used to be `true`, because the
  integer was rounded to a `float` first; so `==` was not transitive and `sort` over mixed numbers could misorder.
- **`a |> f(x)` means `f(a, x)` on every engine, and `a` is evaluated first.** `--vm`/`--jit` used to run it as
  `(f(x))(a)`; named and spread arguments (`a |> f(b: 1)`, `a |> f(...xs)`) are now right too.
- **`spawn |x| { .. }` refuses a name that does not exist yet**, and `spawn { .. }` always carries a COPY of variables.
- **Negative widths, lengths and counts are named as such** (`str::center: the width cannot be negative`), not as
  "the index cannot be negative".

### Faster and more consistent

- `--emit-llvm` answers the same as the interpreter and the VM on 651 of 690 test programs (629 before); the rest are
  refused loudly with the reason named, mostly the 64-bit `int` of that backend. Among them `a.fill(v)`, which used to
  answer wrongly without a message, `s.parse_int()`, spreading an enum variant into a struct, and `defer` with named
  arguments.
- `--jit`: seven of nine reference kernels within 1.3 times the time of `--emit-llvm`; figures in
  [Benchmark](benchmark.html).

### Security

About a hundred audit findings closed since 0.6.1, among them:

- `--emit-llvm` and `--bebas`: several use-after-free bugs (an arena restored inside a loop, alternative patterns
  captured by a closure, releasing FFI handles), `let` values changed through a shallow copy, private fields read
  through a mixed container, and calling an unassigned `var f: fn`.
- `--bebas`: `asli::` can no longer free or remap frames still in use or guard pages; the RAM file system keeps no
  stale pointers; `--berkas` does not follow symbolic links out of the folder.
- `dok::serve`/WebSocket: one connection can no longer use up the server's body budget; `HEAD`/`204` carry no body.
- `dok::render` can no longer be bypassed through `<!-- <script>` inside `<script>` or numeric entities (`&#58`).
- `re::` no longer freezes on nested repetition of an empty pattern; `jwt::verify` is no longer quadratic.
- `wasm::batas_langkah` can no longer be bypassed; overlong LEB128 is rejected.
- Private fields can no longer be copied by spreading into another struct or variant.
- `let`/`const` can no longer be reassigned inside `select ... default`, a `make_chan` capacity or a field default.

Full details in [CHANGELOG.md](https://github.com/Olsyren/jrg/blob/main/CHANGELOG.md).

## Installing

See [Install](pasang.html). Binaries are available for Linux (x86_64, aarch64), macOS (Intel, Apple Silicon), Windows
(x86_64), and Termux, each with a SHA-256 checksum. The archives carry the runtime for `--emit-llvm`, so the only thing
to install yourself is `clang`.

## Not yet

See [Not done yet](batasan.html).
