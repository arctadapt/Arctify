# Arctify

Spotify desktop (Windows) tanpa iklan. Arctify adalah modifikasi [SpotX](https://github.com/SpotX-Official/SpotX) dengan **risiko yang dikurangi**.

## Bedanya dengan SpotX

- Patch dibaca dari folder lokal, tidak diunduh saat dijalankan.
- Unduhan installer Spotify dinonaktifkan.
- Pengiriman laporan ke server pembuat dinonaktifkan.
- Tidak menambah pengecualian Windows Defender.

## Sebelum memakai

- Arctify **tetap memodifikasi Spotify** dan menghapus tanda tangan digitalnya. Ini tidak dijamin aman.
- Memblokir iklan melanggar ketentuan Spotify, jadi akunmu bisa ditindak.
- Ditargetkan untuk Spotify **1.3.14**. Versi lain bisa gagal atau error.

## Cara install

1. Pasang Spotify dari [spotify.com](https://www.spotify.com/download/) (bukan Microsoft Store), buka sekali, lalu tutup.
2. Di halaman repo ini, klik **Code → Download ZIP**, lalu ekstrak.
3. Buka folder `app`, klik dua kali `Arctify.bat`. Tidak perlu "Run as administrator".
4. Jawab pertanyaan yang muncul. Kalau ditawari pasang ulang atau upgrade Spotify, pertahankan versi yang terpasang.

Alternatif lewat PowerShell, dari folder `app`:

```powershell
powershell -ExecutionPolicy Bypass -File .\run.ps1 -new_theme -block_update_on
```

Jangan mematikan antivirus kalau ada peringatan.

## Cara kembali ke Spotify asli

Uninstall Spotify lewat Settings → Apps, lalu pasang ulang dari spotify.com.

## Isi repo

```text
app/       program Arctify
scanner/   scanner keamanan statis
tests/     unit test scanner
reports/   hasil audit SpotX
patches/   dokumentasi perubahan
docs/      dokumentasi scanner dan catatan keamanan
```

Cara menjalankan scanner ada di [docs/scanner.md](docs/scanner.md). Detail keamanan ada di [docs/catatan-keamanan.md](docs/catatan-keamanan.md).

## Lisensi

Turunan SpotX (c) amd64fox, lisensi MIT. Lihat [LICENSE](LICENSE).
