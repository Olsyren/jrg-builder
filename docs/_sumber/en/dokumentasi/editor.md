---
judul: Editor, REPL, and IDE
menu: Editor and IDE
ringkas: A terminal editor, a language server for your favourite editor, and JRG IDE++ for computers and phones.
---
## jrgedit

`jrgc --sunting` opens a nano-style full-screen editor. It is written in JRG and ships inside `jrgc`, so it is always
there.

```sh
jrgc --sunting program.jrg
jrgc --sunting a.jrg b.jrg:120     # several files; open b.jrg at line 120
jrgc --sunting project/            # browse a folder
```

| Key | What it does |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Q</kbd> | save / quit |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | undo / redo |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>P</kbd> | find / replace |
| <kbd>Ctrl</kbd>+<kbd>R</kbd> | save and run; afterwards the cursor jumps to the error |
| <kbd>Alt</kbd>+<kbd>P</kbd> | check without running |
| <kbd>Ctrl</kbd>+<kbd>O</kbd> | open another file; <kbd>Alt</kbd>+arrow switches files |
| <kbd>Shift</kbd>+arrow, <kbd>Ctrl</kbd>+<kbd>C</kbd>/<kbd>X</kbd>/<kbd>V</kbd> | select, copy, cut, paste |
| <kbd>F1</kbd> or <kbd>Esc</kbd> | the full list of keys |

It has syntax highlighting, self-closing brackets, indentation that follows the previous line, and mouse support.

## REPL

`jrgc` with no arguments opens the REPL. Up/down arrows walk the history, an unclosed block continues on the next
line, and an error does not end the session.

| Command | What it does |
|---|---|
| `:cari word`, `:doc name`, `:daftar ns` | find built-in functions |
| `:tipe expression` | the type, without printing the value |
| `:simpan file.jrg` | write the session out as a runnable program |
| `:riwayat`, `:hapus`, `:keluar` | history, restart, quit |

## Language server (LSP)

`jrgc --lsp` (or `jrgm lsp`) is a Language Server Protocol server. An editor that supports LSP gets: errors and
warnings as you type, name completion (every built-in included), hover information, go to definition, and a file's
symbol list.

For example, in Neovim:

```teks
vim.lsp.start({ name = "jrg", cmd = { "jrgc", "--lsp" }, root_dir = vim.fn.getcwd() })
```

In VS Code, use a generic LSP extension with the command `jrgc --lsp` for `*.jrg` files.

## JRG IDE++

[JRG IDE++](../ide.html) is a code editor for JRG, JavaScript, Python, C, and other languages, and
its server is written in JRG itself. It has typing suggestions, a Problems panel, a terminal, a Git panel, and packaging
of projects into APKs.

| System | What to download | How to open it |
|---|---|---|
| Android 8 and newer (arm64) | an APK | install the APK |
| Linux x86_64 (Ubuntu 22.04, Debian 12, or newer) | a `.tar.gz` archive | extract it, then `./jrg-ide`; `./jrg-ide --menu` adds its icon |
| macOS 11 and newer (Apple Silicon, Intel) | a `.tar.gz` archive | extract it, then open `JRG IDE++.app` |
| Windows 10/11 | a `.zip` archive | extract everything, then open `JRG IDE++.cmd` |

You can download all of them straight from the [JRG IDE++ page](../ide.html#unduh). On a computer the IDE opens in the
browser you already have; on Android it can install Ubuntu or Debian inside the app, without root. The full terminal on
Windows needs [Git for Windows](https://gitforwindows.org).

### Checking the download

The packages aren't certified yet, so Windows and macOS may show a warning the first time you open them. Check the
checksum first: download `SHA256SUMS` from the [JRG IDE++ page](../ide.html#unduh), put it in the same folder as your
download, then:

```sh
sha256sum -c SHA256SUMS --ignore-missing          # Linux, Termux
shasum -a 256 -c SHA256SUMS --ignore-missing      # macOS
```

On Windows, compare the output of this PowerShell command with its line in `SHA256SUMS`:

```teks
Get-FileHash .\file-name.zip -Algorithm SHA256
```

If it matches, allow it: on Windows **More info > Run anyway**, on macOS **System Settings > Privacy & Security > Open
Anyway**. If it doesn't, don't open it; download it again.

### Running from source

There is nothing to compile. All you need is [JRG](pasang.html) 0.7.0 or newer.

```sh
git clone https://github.com/Olsyren/jrg-ide
cd jrg-ide
jrgm run          # then open http://127.0.0.1:8080
```

Run this way, the server isn't locked: other programs on the same computer can use it. The downloadable packages set
up their own lock.
