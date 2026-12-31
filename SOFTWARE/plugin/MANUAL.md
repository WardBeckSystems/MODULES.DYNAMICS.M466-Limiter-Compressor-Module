# M466 Compressor - Limiter — plugin manual

The Ward-Beck M466 (1976|9) is a console module with a compressor and a limiter that work on their own thresholds
and release times, a de-esser, and LIMIT 6 / 12 dB lamps; its stereo tie linked the control circuits of several
units. This plugin is that module as a VST3 / CLAP plugin and a standalone program, drawn as its front panel.
The same DSP runs as an insert in the Ward-Beck Audio Tap and the XTM.

## Install

Free. No key, no activation.

| OS | VST3 | CLAP |
|---|---|---|
| Linux | `~/.vst3` | `~/.clap` |
| Windows | `C:\Program Files\Common Files\VST3` | `C:\Program Files\Common Files\CLAP` |
| macOS | `/Library/Audio/Plug-Ins/VST3` or `~/Library/Audio/Plug-Ins/VST3` | `/Library/Audio/Plug-Ins/CLAP` or `~/Library/Audio/Plug-Ins/CLAP` |

Copy `wbs-m466.vst3` and `wbs-m466.clap` there and rescan in the host. Release builds are on the
[releases page](https://github.com/WardBeckSystems/MODULES.DYNAMICS.M466-Limiter-Compressor-Module/releases/latest).

Standalone: `wbs-m466-standalone` opens the panel in a window without a DAW. It uses JACK when JACK is running and
falls back to no audio otherwise. Useful flags (`--help` lists all):

- `--backend dummy` runs the panel with no audio device; `--backend alsa` (Linux), `coreaudio` (macOS), `wasapi` (Windows)
- `--input-device` / `--output-device` pick the devices for ALSA, CoreAudio and WASAPI (no input is connected unless one is named)
- `--connect-jack-inputs system:capture_1,system:capture_2` wires the JACK inputs
- `--sample-rate` (default 48000) and `--period-size` (default 512); JACK sets its own

Build from this folder:

```bash
cargo xtask bundle wbs-m466 --release                                   # target/bundled/wbs-m466.vst3 and .clap
cargo run --release --features standalone --bin wbs-m466-standalone      # the standalone
```

## The panel

![The M466 panel at its default settings, controls numbered](manual/panel.png)

The panel stands upright as in the console: the WBS badge and model number at the top, the WBS logo at the bottom
right (a click opens ward-beck.ca).

## Controls

Panel dB are dBFS + 20: 0 on the panel is −20 dBFS, the console's nominal level.

| # | Control | Range | Default | What it does |
|---|---|---|---|---|
| 1 | GR / OUT readout | text | GR 0.0 dB | Gain reduction (compressor + limiter, the most in the last audio block), or with GR / VU (11) in, the output peak in dBFS. |
| 2 | LIMIT 6 lamp (green) | lamp | off | Lit while the limiter takes 6 dB or more. |
| 3 | LIMIT 12 lamp (amber) | lamp | off | Lit while the limiter takes 12 dB or more. If it stays lit, the limiter is doing the compressor's job: lower SENS or the COMP THLD. |
| 4 | SENS | −8 … +10 dB | 0.0 dB | Gain ahead of both the detector and the gain element. It raises or lowers what the thresholds hear and the output level with it. |
| 5 | LIMIT THLD | 0 … +20 dB | +12.0 dB (−8 dBFS) | Limiter threshold. The limiter is 50:1 with a 50 µs attack: a ceiling for peaks. |
| 6 | LIMIT RLS (yellow) | 0.1 … 5 s | 0.50 s | Limiter release. Short lets the level come back fast; long avoids pumping on dense material. |
| 7 | LIM lamp (red) | lamp | off | Lit while the limiter takes 1 dB or more (LIM and INS in). |
| 8 | LIM | in / out | in | Limiter in. |
| 9 | D S | in / out | out | De-esser. The detector hears only a band round DS-NG (band-pass, Q 1.8, lifted 2.5 times) and the compressor release is halved. The gain still acts on the whole signal. |
| 10 | DS-NG | 1 … 8 kHz | 4.0 kHz | Centre of the de-esser's band. Set it on the sibilance (often 5 … 8 kHz for voices). |
| 11 | GR / VU | in / out | out | Out: the readout shows gain reduction. In: output peak. Audio is unchanged. |
| 12 | SLOPE | 1.5, 2, 3, 5, 10 :1 | 2:1 | Compression ratio above COMP THLD (hard knee). 1.5 and 2 for gentle levelling, 5 and 10 for firm control. |
| 13 | COMP THLD | −20 … 0 dB | −10.0 dB (−30 dBFS) | Compressor threshold. |
| 14 | COMP RLS (green) | 0.1 … 5 s | 0.50 s | Compressor release. The compressor's attack is fixed at 10 ms. |
| 15 | COMP lamp (red) | lamp | off | Lit while the compressor takes 1 dB or more (COMP and INS in). |
| 16 | COMP | in / out | in | Compressor in. |
| 17 | INS | in / out | in | Insert. Out is a hard bypass: the audio passes untouched and the lamps go out. |

## Pressed in

![The M466 panel with D S and GR / VU pressed in](manual/panel-pressed.png)

D S and GR / VU are in (INS, COMP and LIM were in already). The readout now reads OUT in dBFS; with no audio it shows −120.0.

## Signal flow

```mermaid
flowchart LR
  IN[input] --> INS{INS}
  INS -- out --> OUT[output]
  INS -- in --> SENS[SENS gain]
  SENS --> DET[peak detector, all channels linked]
  DET --> DS{D S}
  DS -- in --> BP[band-pass at DS-NG] --> LVL
  DS -- out --> LVL[level, panel dB]
  LVL --> COMP[compressor: COMP THLD, SLOPE, 10 ms attack, COMP RLS]
  COMP --> LIM[limiter on the level less the compressor's reduction: LIMIT THLD, 50:1, 50 µs, LIMIT RLS]
  COMP --> GAIN
  LIM --> GAIN[one gain element: compressor + limiter reduction]
  SENS --> GAIN
  GAIN --> OUT
```

## Operating tips

- Knobs: drag up / down; hold Shift for fine moves; scroll moves a pot 1 % per notch and SLOPE one position; double-click returns the default. Hovering shows the name and value.
- Push-buttons latch: click to toggle. Pressed in is on; the cap sits lower and darker.
- Set the compressor first with LIM out, then bring LIM in with LIMIT THLD above where the compressor works, so the limiter only catches what gets past.
- The detector is linked: a peak on one channel turns both down, so the stereo image holds still.
- With D S in, the limiter hears the de-esser's band too. For broadband peak protection while de-essing, follow with a second limiter.
- There is no make-up gain knob. Use SENS to set the level into and out of the module.

## In the Ward-Beck Audio Tap

The Tap and the XTM's COMPRESSOR rack run this crate's DSP (`wbs-m466` built with `default-features = false`) through
Ward-Beck-Plugin-Core `inserts` as module `M466`; the XTM runs it as WebAssembly on a router input. Same controls and
meters, plus two deep settings not on the plugin panel: the compressor attack (0.1 … 100 ms, default 10 ms) and a
knee (0 … 20 dB, default 0 = hard). The inserts also offer M466L (limiter), M466D (de-esser) and M466C (compressor),
each this DSP with one circuit switched in.

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

## Specifications

| | |
|---|---|
| Formats | VST3, CLAP, standalone |
| Channels | stereo in / out, or mono in / out |
| Sample rates | any the host runs (filters and time constants follow the rate) |
| Latency | 0 samples |
| Parameters | 12 |
| Automation | read once per audio block |
| Version | 26.12.30 |
| IDs | CLAP `ca.ward-beck.m466`; VST3 category Fx / Dynamics |

## Troubleshooting

- **No gain reduction, lamps dark.** INS or COMP is out, or the level is below COMP THLD. Remember 0 on the panel is −20 dBFS: the default COMP THLD of −10 is −30 dBFS.
- **Output louder or quieter than the input with no reduction.** SENS is not at 0 dB: it is a gain in the signal path as well as into the detector.
- **The limiter misses peaks.** D S is in, so the detector hears only the DS-NG band.
- **The host does not list the plugin.** Check the file is in the VST3 / CLAP folder above (the `.vst3` is a folder bundle; copy all of it) and rescan.
- **Standalone shows the panel but passes no audio (Linux).** JACK is not running, so it fell back to no audio. Start JACK, or run `--backend alsa --input-device <name> --output-device <name>`.

Anthony Peter Kuzub — Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Licensed under the Apache License 2.0; maintainer: i@like.audio
