# Hilen updater

Check for signed desktop updates on Linux and macOS. The library has no
window dependency. It uses [Hilen](https://github.com/hilen/hilen) with
`program_path`, `can_replace_file` and `replace_file` in `std.file`.

## Application

Add a path dependency on this checkout. Build a source with
`updater.source(name, build_info.version, key)`. Use the application's
embedded Ed25519 public key in hex. The default manifest lives under
`get.vladas.xyz` at the project's `updater.json`. The app name in uppercase
with dashes changed to underscores and the suffix `_UPDATE_URL` selects
an override. Plain HTTP is accepted only on localhost and 127.0.0.1.

Keep an `updater.Updater` on the owner thread. Call `begin_check` and
`poll` while busy. Offer `begin_install` in the available phase. Read
`percent` during installation. In the installed phase, relaunch using
`installed_path` and exit only after a successful start. Report `failure`
when a check or install fails. For a service use the separate `check`,
`install` and `relaunch` functions.

## Release format

The manifest has a semantic version, optional notes and a platforms
dictionary. Each platform supplies a URL, byte size, hexadecimal SHA-256
digest and hexadecimal Ed25519 signature over the complete artifact.
The signature covers the artifact bytes only. Serve the manifest over HTTPS.
Linux AppImages use a platform key ending in `-appimage` and replace the
file named by `APPIMAGE`. Other installs replace the executable.

## Tests

Run `hl test .` for version ordering, signature checks and file operations.
Build `tests` and run `tests/target/update_test` for the loopback test. It
updates a disposable copy with a temporary key and checks the restart.
The [legacy client](tests/legacy) pins the Rust updater used by Clutter.
Build that client in release mode before running the test program with
`legacy` and the path of a Linux Clutter executable.
