# Changelog

## 0.1.4 — 2026-12-28

- Control characters in a file name or in a file's contents are drawn (`␛`,
  `␍`, and `�` for the ones without a picture) instead of sent to the terminal.
  A log full of colour codes no longer wipes the screen the moment the cursor
  lands on it. In the writer a tab now shows as `␉`, one cell wide. Only the
  drawing changed: the file, and a name you copy, keep every byte.
- Long names with an emoji like ❤️ in them are cut to the room there is; they
  used to push the type and size columns aside. Cutting the front of a path no
  longer leaves a loose accent on the `…`, and ✅ ❌ ⭐ ⚡ and the coloured
  circles and squares count as the two cells they take.
- Keys after a broken-off escape sequence or a stray byte are no longer lost or
  read as letters, and F1 to F5 on the bare Linux console no longer type A to E.
- Wide characters keep the borders straight in the preview, the look window and
  the writer, and where a window covers half of one. An accent in a text no
  longer takes a cell of its own.
- The characters that turn the reading direction (U+202A–202E, U+2066–2069) show
  as `�`. Obeyed, one of them makes a name that ends in `fdp.exe` look like one
  that ends in `exe.pdf`.
- The writer keeps Windows line endings (CRLF) when it saves; it used to turn
  them into LF without a word. In a file that mixes the two, the `\r` shows as
  `␍` and stays where it was.
- The macOS binary is no longer notarized by Apple; the README says what that
  means for a download. Checksums and build attestations stay.

## 0.1.3 — 2026-08-05

- `e` writes from the look window too: the same file, without the detour
  past the listing. The writer takes the window's place — never the pane —
  and closing it puts the reading back, freshly read. A member shown out
  of an archive refuses — there is no file on disk to write to.
- Every shift-leap is one size: J K, the ctrl-arrows, and now D F sideways
  in the look window. Ten by default; `FSCTL_LEAP` picks another ten.
- The help is one aligned grid — a row per key, the tree marks included,
  and the leap distance printed as it actually is.

## 0.1.2 — 2026-08-05

- `fsctl --help` (and `-h`) now prints usage, the arguments, and the
  environment variables that steer the tool. It answers without a terminal,
  so `fsctl --help | less` works like any other tool's. The keys stay behind
  `?` inside.
- First release published to crates.io by the pipeline itself, over OIDC
  trusted publishing — no token stored anywhere.

## 0.1.1 — 2026-08-05

- Two fixes out of a full review. Lowercasing an HTML page could grow a
  letter ('İ' becomes two) and shift the heading scan off its indices; and
  a wide or decomposed character in a window title bent the border row.
  Both carry a regression test now.
- The help window lists Esc, and x admits that Del does the same.
- Install by `cargo install --path .`, which works on both systems the
  tool runs on.
- The releases build themselves: a universal macOS binary, signed and
  notarized, a Linux x86_64 build, checksums, and build-provenance
  attestations — the same route sshctl takes. Clippy stands at zero and
  rustfmt owns the layout; CI holds both.

## 0.1.0 — 2026-08-05

The first release: a file manager for the terminal, in two columns, that
asks the system instead of reimplementing it — `cp` and `mv` move the
bytes, `git` knows the repositories, and the preview is read by the tools
the machine already has.

- Three sources over the same files: the folder tree, every git repository
  under your roots, and only the ones with unsaved work.
- A preview that reads the file: JSON, XML and plists formatted, markdown
  rendered, HTML read as a page, pictures as half-block thumbnails,
  archives as a tree — none of it parsed by us.
- Copy, move, pack, rename, delete — clashes counted before anything
  moves, deletes go to the trash your desktop understands.
- A small writer that never leaves a file half-written, and three layouts
  on one key.
- macOS and Linux; `fsctl --doctor` says in one screen what this machine
  can do.

Built in collaboration with Claude (Anthropic): the first version together
with Claude Opus 5; the review, the fixes and the release pipeline with
Claude Fable 5.
