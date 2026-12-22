# Arctify

Arctify merupakan turunan SpotX (c) amd64fox, dengan lisensi MIT asli di [LICENSE](LICENSE). Repositori ini berisi patch pengurangan risiko dan alat pemeriksaan keamanan statis, bukan installer Spotify.

## Isi repositori

| File | Fungsi |
|---|---|
| [security-review/README.md](security-review/README.md) | Catatan keamanan patch |
| [security-review/README-scanner.md](security-review/README-scanner.md) | Dokumentasi pemeriksaan sumber |
| [security-review/scan.py](security-review/scan.py) | Scanner indikator keamanan statis (read-only) |
| [security-review/tests/test_scan.py](security-review/tests/test_scan.py) | Pengujian scanner |
| [security-review/spotx-source-findings.json](security-review/spotx-source-findings.json) | Hasil audit snapshot SpotX yang diperiksa |
| [security-review/Arctify-remove-legacy-login.patch](security-review/Arctify-remove-legacy-login.patch) | Penghapusan mekanisme penggantian login lama |
| [security-review/Arctify-v2-remove-unused-login.patch](security-review/Arctify-v2-remove-unused-login.patch) | Penghapusan bundle login yang tidak terpakai |

## Status

- 10/10 pengujian scanner lulus pada 22 Desember 2026; pengujian ini bukan pengujian Spotify atau installer.
- Audit menggunakan analisis statis terhadap snapshot tertentu; hasilnya tidak memastikan keamanan perangkat, akun, atau versi lain.
- **Bukan installer siap pakai, belum diuji runtime, dan tidak dijamin aman.**

Sumber asli: [SpotX-Official/SpotX](https://github.com/SpotX-Official/SpotX).
