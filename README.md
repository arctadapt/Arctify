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

## Syarat

- Windows 10 atau 11.
- Spotify desktop dari [spotify.com](https://www.spotify.com/download/), **bukan** versi Microsoft Store.
- Versi Spotify **1.3.14 atau lebih lama**. Cek di Spotify: Settings → About.

## Cara install

Tidak perlu mengetik perintah apa pun.

1. Pasang Spotify, buka sekali, login, **cek versinya**, lalu tutup.
2. Di halaman repo ini klik **Code → Download ZIP**.
3. Klik kanan file ZIP → **Extract All**. Jangan jalankan dari dalam ZIP.
4. Buka folder `app`, klik dua kali `Arctify.bat`. Tidak perlu "Run as administrator". File ini menjalankan `run.ps1` dengan PowerShell.
5. Jawab pertanyaan `[Y/N]` yang muncul.
6. Tunggu sampai muncul `installation completed`, lalu buka Spotify.

## Kalau Spotify update

Arctify memblokir update otomatis Spotify, tetapi patch-nya hanya dibuat untuk versi tertentu. Kalau kamu memasang Spotify belakangan, versinya bisa sudah lebih baru.

- Kalau versimu lebih baru dari 1.3.14, **jangan jalankan Arctify**. Patch bisa gagal, iklan muncul lagi, atau Spotify tidak mau terbuka.
- Arctify tidak update otomatis. Tunggu sampai repo ini diperbarui.
- Memblokir update juga berarti perbaikan keamanan Spotify tidak masuk.

## Masalah umum

| Gejala | Yang dilakukan |
|---|---|
| Spotify tidak ditemukan | Pasang versi dari spotify.com, bukan Microsoft Store |
| Unduhan installer dinonaktifkan | Pertahankan versi yang terpasang saat ditanya |
| Spotify error atau tidak terbuka | Uninstall, lalu pasang ulang Spotify |
| Iklan masih muncul | Cek versi Spotify, patch mungkin tidak cocok |
| Diblokir antivirus | Jangan matikan antivirus atau menambah pengecualian |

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
