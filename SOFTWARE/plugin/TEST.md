# M466 Compressor - Limiter: tests of the plug-in

All checks run on your own computer. GitHub runs them again only at a release tag.

## Before a tag

Run this in a clone of this repository alone, **outside** a WBSps.ca checkout:

```bash
cd SOFTWARE/plugin
cargo test --locked --no-default-features
```

It must pass. The release job starts with the same command, so a lock file that does not fit stops the release there.

Why outside: `WBSps.ca/.cargo/config.toml` points every build inside that checkout at the local Plugin-Core. Cargo then
rewrites `Cargo.lock` without the Plugin-Core commit, and `--locked` fails in a clone alone. Do not commit a lock file
that cargo changed inside the WBSps.ca checkout.

## All tests

| Command (in `SOFTWARE/plugin`) | What it tests |
|---|---|
| `cargo test --locked --no-default-features` | The signal path alone. Needs no window libraries. |
| `cargo test --locked` | The signal path, the panel wiring, the parameters and the check-in with the Audio Tap. |

`cargo test --locked` builds the panel. On Linux this needs the X11/XCB and JACK development files
(`libx11-xcb-dev`, `libjack-jackd2-dev`), or the shims of Plugin-Core: run `build-shims/linux/links.sh` once in a
Ward-Beck-Plugin-Core clone, then set `PKG_CONFIG_PATH=<clone>/build-shims/linux` and
`LIBRARY_PATH=<clone>/build-shims/linux/lib`.

The check-in tests never reach the Audio Tap that runs on the computer. One uses a stand-in in the program. The other
starts the real check-in against a listener on a free port of 127.0.0.1: three starts by the host give one check-in,
and removal of the plug-in stops it.

## The Plugin-Core commit is pinned

`Cargo.lock` names one commit of [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core)
for `wbs-panel` (the `source` line of that package). A release builds with that commit, not with the newest one.

To move the pin, in a clone outside a WBSps.ca checkout:

```bash
cd SOFTWARE/plugin
cargo update -p wbs-panel --precise <full commit of Ward-Beck-Plugin-Core main>
cargo test --locked
```

Then commit `Cargo.lock`.

## By a person

These are not automated: load the VST3 and the CLAP in an audio workstation on Linux, Windows and macOS; see the
instance in the M5212 DOWNLOADS module of the XTM while a Ward-Beck Audio Tap runs, and see it leave within 90 seconds
after you remove it; `clap-validator` and `pluginval`.

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
