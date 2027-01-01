<div align="center">

<img src="assets/logo.png" width="96" alt="Logo LanaVyn">

# LanaVyn

**Editor video gratis dan open source untuk Windows dan Android, berbahasa Indonesia. Ekspor tanpa watermark, tanpa wajib punya akun.**

Dikembangkan oleh **Rakha Andrian Maulana**

[English](README.en.md)

</div>

## Kenapa LanaVyn

- **File Anda tetap di perangkat.** Subtitle otomatis, hapus latar, dan bingkai otomatis diproses di komputer atau HP Anda sendiri.
- **Tidak ada watermark dan tidak wajib masuk.** Semua fitur edit bisa dipakai tanpa akun.
- **AI pilihan Anda sendiri.** Agent AI bisa memakai Claude, OpenAI, Gemini, OpenRouter, atau server lokal. Anda menentukan data apa yang boleh dikirim.
- **Kodenya terbuka.** Ditulis dengan Rust, dan satu basis kode dipakai untuk Windows dan Android.

## Isinya

| | |
|---|---|
| **Pustaka** | 120 efek, 118 filter, 106 transisi, 52 gaya caption |
| **Suara** | 72 musik dan 71 efek suara yang dibuat dari kode, rekam suara, teks jadi suara |
| **Subtitle** | Otomatis dari ucapan, impor dan simpan SRT, edit video lewat teks |
| **Gambar** | Hapus latar, retouch wajah, lacak objek, kurva kecepatan, keyframe |
| **Ekspor** | 480p sampai 8K, MP4 atau MOV, H.264 atau HEVC |

## Mulai membangun

- Android: lihat `android/buat.py` (sudah mendukung Linux/AndroidIDE/Termux dan Windows). Pastikan komponen `vendor/` (FFmpeg, whisper.cpp, model ONNX, dan `NotoColorEmoji.ttf`) sudah disiapkan di folder `vendor/`.
- Windows: jalankan `cargo run --release` atau buat installer lewat `python installer/buat.py FOLDER_NSIS`.

Subtitle otomatis mengunduh model suara saat pertama kali dipakai.

## Yang belum ada

- Versi macOS, Linux, dan iOS.
- Tampilan dalam bahasa selain Indonesia.
- Login Google dan sinkronisasi cloud memerlukan pengenal OAuth di `assets/google.txt`.
- Kerja tim dalam satu proyek, pustaka templat online, dan pembuatan gambar atau video dengan AI.

## Cara kerjanya

Antarmukanya memakai [egui](https://github.com/emilk/egui). Efek, filter, dan transisi digambar GPU lewat wgpu, dengan compositor yang sama untuk pratinjau dan ekspor. FFmpeg membaca dan menulis video sebagai program terpisah, dan whisper.cpp mengubah ucapan menjadi teks.

Rincian kode, tes, dan cara membuat rilis ada di [catatan pengembangan](docs/PENGEMBANGAN.md).

## Ikut membantu

Laporan bug, ide, dan pull request diterima. Mulai dari [CONTRIBUTING.md](CONTRIBUTING.md).

## Lisensi

Kode **LanaVyn** berlisensi [GPL-3.0](LICENSE), © 2026 **Rakha Andrian Maulana** (versi modifikasi/rebrand dari basis kode open source CanCut 0.5.3, © 2026 Vexana Digital, GPL-3.0-only).

Anda boleh memakai, mengubah, dan membagikannya; versi ubahan yang dibagikan harus tetap open source dengan lisensi GPL-3.0 yang sama serta mempertahankan pemberitahuan hak cipta dan atribusi asli sesuai ketentuan lisensi. Komponen lain memakai lisensinya masing-masing, termasuk FFmpeg (GPL); daftar lengkapnya ada di [LISENSI.md](LISENSI.md).

LanaVyn adalah proyek independen dan tidak terkait dengan CapCut atau ByteDance.
