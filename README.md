# Arctify

Aplikasi desktop Windows yang mengontrol volume sesi audio Spotify secara lokal.
Ditulis dari awal menggunakan Rust dan API Core Audio Windows, bukan fork SpotX atau salinan aplikasi Spotify.

**Status:** 0.1.0 — source release untuk build dan pengujian lokal. Belum dikompilasi atau diuji pada Windows di lingkungan pengembangan ini.

## Fitur

- Menemukan sesi audio Spotify pada perangkat output Windows yang aktif.
- Temporary mute: membisukan sesi yang sedang tidak muted.
- Restore sound: mencoba memulihkan sesi yang aplikasi sendiri bisukan. Sesi yang sudah muted sebelum penggunaan tidak sengaja di-unmute.
- Volume -10% dan +10% (perubahan 10 poin persentase per sesi).
- Refresh untuk mencari sesi yang baru muncul.
- Status jumlah sesi, rata-rata volume, dan kegagalan operasi.
- Pencegahan instance ganda dalam sesi Windows yang sama.
- Tidak menggunakan installer, daemon, auto-start atau akses administrator.

**Bukan ad blocker:** Tidak memotong, melewati, atau mengenali iklan Spotify secara otomatis. Ini kontrol audio manual yang tidak mengubah stream atau aplikasi Spotify.

## Persyaratan

- Windows 11 x64 (target QA utama; arsitektur lain belum diverifikasi).
- Spotify resmi sudah terpasang dan sudah dipastikan bersih.
- Rust 1.85+ dan toolchain MSVC Windows yang telah terpasang, termasuk Visual Studio C++ Build Tools dan Windows SDK.
- Defender tetap aktif. Tidak perlu PowerShell Administrator.

Jika laptop baru mengalami aktivitas akun tidak wajar, selesaikan langkah keamanan dan gunakan kembali Spotify resmi sebelum mencoba aplikasi ini. Tidak ada kebutuhan memasang atau menjalankan SpotX.

## Portable Windows EXE

GitHub Actions membangun dan menguji source sebelum menyediakan artefak Windows.
Jika workflow berhasil, buka tab Actions pada repository ini, pilih run sukses terbaru
dan unduh artefak Windows x64. Ekstrak ZIP, periksa SHA-256 EXE terhadap
SHA256SUMS.txt di paket, pindai dengan Defender, lalu jalankan Arctify.exe.
Tidak perlu memasang Rust untuk menjalankan hasil build.

## Build lokal dari source

Ekstrak ZIP ke folder sendiri, buka PowerShell biasa di dalam folder `Arctify` yang berisi `Cargo.toml`, kemudian jalankan satu per satu:

```powershell
cargo --version
cargo test --offline --locked
cargo build --release --offline --locked
Get-FileHash .\target\release\arctify.exe -Algorithm SHA256
```

Berhenti jika test atau build gagal. Kirim pesan error yang relevan untuk diperbaiki; jangan mengubah Execution Policy, antivirus, atau mengunduh script perbaikan dari sumber tidak dikenal.

Project tidak memiliki dependency eksternal dan build di atas tidak memerlukan registry Cargo selama toolchain telah tersedia. Hasil executable akan berada di `target/release/arctify.exe`. File tersebut belum ditandatangani; jangan menganggap hash, build lokal ataupun hasil pemindaian sebagai jaminan mutlak keamanan. Gunakan antivirus normal sebelum menjalankan.

## Penggunaan

1. Buka Spotify resmi dan mainkan audio sehingga Windows membuat sesi audio.
2. Jalankan hasil build Arctify dari File Explorer.
3. Pilih **Refresh** bila sesi belum terlihat.
4. Gunakan **Temporary mute** untuk membisukan audio Spotify secara sementara.
5. Pilih **Restore sound** untuk kembali ke kondisi sebelum temporary mute.
6. Tombol volume mengubah volume sesi Spotify, dan perubahan volume manual dapat bertahan seperti pada Windows Volume Mixer.
7. Saat aplikasi ditutup secara normal, pemulihan sesi muted dicoba kembali.

Mute tidak otomatis mengikuti sesi baru setelah restart Spotify, pindah output, atau perubahan stream. Tekan Refresh lalu Temporary mute lagi jika memang ingin membisukan sesi baru. Arctify tidak berjalan di tray setelah ditutup.

Apabila aplikasi atau sistem crash, perangkat terputus, atau restore gagal, buka **Settings > System > Sound > Volume mixer**, cari Spotify, dan pulihkan mute/volume secara manual. Jangan menonaktifkan perlindungan keamanan.

## Sumber

- `src/lib.rs`: kebijakan pemilihan path, kontrol mute/restore/volume, ringkasan status; Rust tanpa unsafe.
- `src/audio.rs`: wrapper COM Core Audio Windows dan akses nama image proses secara terbatas.
- `src/ui.rs`: Windows UI native, pesan status, kontrol eksplisit pengguna.
- `src/main.rs`: entry point.
- `tests/policy.rs`: 14 skenario unit/integration logic dengan audio palsu.
- `docs/SECURITY.md`: desain, batas keamanan, referensi API dan risiko yang diketahui.
- `docs/QA.md`: prosedur QA.
- `tools/check_source.py`: pemeriksaan struktur source statis, bukan pengganti compiler maupun review keamanan.
- `SHA256SUMS.txt`: hash setiap file sumber pada paket ini.

## Independensi

Arctify tidak berafiliasi dengan Spotify atau SpotX. Tidak menyertakan source code, binary, artwork, login screen atau aset proprietary Spotify, dan tidak menggunakan source SpotX. Belum menetapkan lisensi publik; pilih lisensi secara eksplisit sebelum publikasi atau distribusi.
