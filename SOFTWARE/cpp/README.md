# M466: the C++ plugin (2030 suite)

M466's part of the earlier C++ plugin suite (`2030.env/vst` in WBSps.ca, CLAP): everything this project needs to
make the module, copied here so it lives with the module. The suite itself still builds from `2030.env/vst`
(one CMake project for all modules); this folder is the module's own code and data, not a separate build.
Shared with M466M: the suite treats them as one plugin.
The Rust VST3 / CLAP plugin is in [`../plugin`](../plugin).

| | What |
|---|---|
| [`M466.json`](M466.json) | the catalog entry: title, description, circuit summary, signal path (nodes, wires), CLAP id and name, suite index 15 |
| `vst/` | the module's processor (DSP chain, parameters) and editor (GUI), its CMakeLists and README |
| `dsp/` | the DSP cores it includes (filters, saturation, ballistics …) and the shared plugin frame |
| `shell/` | the CLAP shell: `ClapSingleEntry.cpp` (compiled with `WBS_SINGLE_MODULE_INDEX=15`) and `registry.cpp`, the module's descriptor, parameter table and instance |
| `gui/` | `layout.hpp` (control positions on the 176 × 770 faceplate), `circuit.hpp` (the signal-path diagram), and the web console's panel art (`module_15_real/cad/signal.svg`) |
| `notes/` | the build plan |

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
