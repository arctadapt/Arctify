# Scanner

`scanner/scan.py` memeriksa salinan sumber lokal secara read-only. Scanner tidak mengeksekusi sumber yang diperiksa, tidak mengekstrak ZIP, tidak mengunduh apa pun, dan tidak mengubah Defender atau sesi akun. Ini bukan sandbox atau antivirus. Binari dan arsip bersarang hanya ditandai, tidak diperiksa.

## Cakupan audit

- Sumber: SpotX-Official/SpotX, commit `a583e609ef2daf7702663538082043aa66a6b537`.
- 55 file teks, masing-masing diverifikasi dengan hash blob Git.
- Tidak termasuk arsip login, gambar, dan konten biner lain.

## Hasil

- 9 dari 55 file memiliki satu atau lebih indikator.
- 24 kelompok indikator per file dan aturan, 11 di antaranya prioritas tinggi untuk ditinjau.
- 105 kombinasi aturan dan baris yang cocok.

Laporan JSON memuat ID aturan dan lokasi baris, tanpa isi baris maupun kredensial. Indikator tinggi bukan bukti eksploitasi atau malware, karena komentar dan penggunaan sah juga bisa cocok.

## Syarat perbaikan

| Prioritas | Syarat |
|---|---|
| P0 | Tidak mengubah Defender atau perlindungan endpoint |
| P0 | Tidak mengakses token, cookie, atau sesi |
| P0 | Tidak mengirim data keluar tanpa persetujuan |
| P0 | Tidak mengeksekusi kode dari sumber remote |
| P0 | Mempertahankan tanda tangan digital dan integritas aplikasi |
| P1 | Rilis dibangun dari revisi tetap dengan hash terverifikasi |
| P1 | Berhenti dengan aman bila asal file tidak bisa diverifikasi |

Memenuhi sebagian syarat tidak berarti aman dipasang.

## Menjalankan

Butuh Python 3.10+, dari root repo:

```bash
python scanner/scan.py PATH_FOLDER_ATAU_ZIP
python -m unittest discover -s tests -v
```

Exit code: `0` tidak ada indikator, `1` ada indikator, `2` pemeriksaan tidak lengkap.
