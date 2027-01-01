<div align="center">

<img src="assets/logo.png" width="96" alt="LanaVyn logo">

# LanaVyn

**A free, open-source video editor for Windows and Android, written in Rust. No watermark, no account required.**

Developed by **Rakha Andrian Maulana**

[Bahasa Indonesia](README.md)

</div>

> **The interface is in Indonesian only for now.** Help with translation is welcome.

## Why it exists

- **Your files stay on your device.** Auto subtitles, background removal and auto-reframing run locally.
- **No watermark, no sign-in.** Every editing feature works without an account.
- **Bring your own AI.** The optional agent works with Claude, OpenAI, Gemini, OpenRouter or a local server, and you choose what it may see.
- **One Rust codebase** for both Windows and Android.

## What's inside

- 120 effects, 118 filters, 106 transitions and 52 caption styles
- 72 music tracks and 71 sound effects, all generated from code
- Auto subtitles, SRT import and export, text-based editing
- Background removal, face retouching, object tracking, speed curves, keyframes
- Export from 480p to 8K, MP4 or MOV, H.264 or HEVC

## Build

- Android: run `python3 android/buat.py` (supports Linux/Termux and Windows) with `vendor/` dependencies prepared.
- Windows: run `cargo run --release` or `python installer/buat.py NSIS_DIR`.

Auto subtitles download a speech model on first use.

## How it works

The UI uses [egui](https://github.com/emilk/egui). Effects, filters and transitions are rendered on the GPU through wgpu, with the same compositor for preview and export. FFmpeg runs as a separate process for decoding and encoding, and whisper.cpp handles speech recognition.

## Not there yet

macOS, Linux and iOS builds, other interface languages, preconfigured Google sign-in/cloud sync, team editing, and online templates.

## License

**LanaVyn** is licensed under [GPL-3.0](LICENSE), © 2026 **Rakha Andrian Maulana** (modified and rebranded from the open-source CanCut 0.5.3 codebase, © 2026 Vexana Digital, GPL-3.0-only).

Bundled components keep their own licenses, including FFmpeg (GPL); see [LISENSI.md](LISENSI.md).

LanaVyn is an independent project and is not affiliated with CapCut or ByteDance.
