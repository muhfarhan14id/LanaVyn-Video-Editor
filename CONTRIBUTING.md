# Ikut membantu LanaVyn

Dikembangkan oleh **Rakha Andrian Maulana** (berlisensi GPL-3.0).

## Melaporkan bug

Sertakan informasi berikut saat melaporkan bug:

- versi LanaVyn, serta versi Windows atau model HP dan versi Android
- langkah sampai masalahnya muncul, dan apa yang seharusnya terjadi
- tangkapan layar atau pesan errornya

Jangan lampirkan API key atau video pribadi.

## Mengubah kode

Anda membutuhkan Git, Python 3.12, Rust, dan komponen `vendor/` (FFmpeg, whisper.cpp, model ONNX, serta `NotoColorEmoji.ttf` untuk Android).

```bash
python alat/bahan.py buka target/lanavyn-bahan.zip
cargo run --release
```

Sebelum mengirim perubahan, jalankan tes yang berkaitan, misalnya:

```bash
cargo test --lib
cargo test --test tahap1_editor
```

Daftar tes lengkap ada di [catatan pengembangan](docs/PENGEMBANGAN.md). Kode yang dikirim akan berlisensi GPL-3.0, sama seperti proyek ini.
