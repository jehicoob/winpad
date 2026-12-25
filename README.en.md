# winpad

[Español](README.md)

A plain text notepad for macOS, written in Rust. Tabs, any encoding and line ending, a status
bar and a Markdown formatting bar. In English and Spanish.

![winpad with three tabs and a note with headings, bold text and lists](docs/img/winpad-en.png)

## What winpad does on your Mac

- **macOS sandbox** with two permissions only: the files you choose, and printing. No network,
  no telemetry, no automatic updates.
- **Your files change only when you save.** A file you open and save untouched stays identical,
  byte for byte. winpad warns you first when that is not possible: mixed line endings, invalid
  bytes or files that look binary.
- **No silent losses.** If a character does not exist in the file’s encoding, winpad refuses to
  save, tells you which one and on which line, and leaves the file as it was.
- **Unsaved text is kept.** Recovery copies live in winpad’s own container until you save or
  discard those changes. You can turn this off in Settings.
- **Public Apple APIs only.**

Releases carry an ad-hoc signature: they are not signed or notarized by Apple, so macOS blocks
the app the first time. Allow it in System Settings › Privacy & Security › “Open Anyway”. You
never need to disable Gatekeeper. Verify the download first:

```bash
shasum -a 256 -c winpad-<version>.dmg.sha256
gh attestation verify winpad-<version>.dmg --repo jehicoob/winpad \
  --signer-workflow jehicoob/winpad/.github/workflows/release.yml
```

## Requirements

macOS 14 or later, Apple Silicon or Intel. To build it you need the Rust version pinned in
`rust-toolchain.toml`:

```bash
./scripts/install.sh       # build and copy to Applications
cargo test                 # core tests
./scripts/selftest.sh      # drive the real app in a separate bundle (opens windows)
```

The [Spanish README](README.md) covers shortcuts, architecture and uninstalling in detail.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
