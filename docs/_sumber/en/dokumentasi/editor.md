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

[JRG IDE++](https://github.com/Olsyren/jrg-ide) is a code editor for JRG, JavaScript, Python, C, and other languages, and
its server is written in JRG itself. It has typing suggestions, a Problems panel, a terminal, a Git panel, and packaging
of projects into APKs.

| System | What to download |
|---|---|
| Android 8 and newer (arm64) | an APK, installed directly |
| Linux x86_64 (Ubuntu 22.04, Debian 12, or newer) | a `.tar.gz` archive |
| macOS 11 and newer (Apple Silicon, Intel) | a `.tar.gz` archive |
| Windows 10/11 | a `.zip` archive |

They are all on the [Releases](https://github.com/Olsyren/jrg-ide/releases/latest) page. On a computer the IDE opens in the
browser you already have; on Android it can install Ubuntu or Debian inside the app, without root.
