# Arctify

Analisis keamanan statis terhadap [SpotX](https://github.com/SpotX-Official/SpotX), berisi scanner indikator risiko, hasil audit, dan patch pengurangan risiko.

> Ini **bukan installer**. Tidak diuji runtime dan tidak dijamin aman.

## Struktur

```text
scanner/   scan.py, scanner statis (read-only)
tests/     unit test scanner
reports/   hasil audit snapshot SpotX (JSON)
patches/   dokumentasi perubahan, sumber yang dipatch tidak disertakan
docs/      dokumentasi scanner dan catatan keamanan
```

## Menjalankan

Butuh Python 3.10+. Jalankan dari root repo:

```bash
python scanner/scan.py PATH_FOLDER_ATAU_ZIP
python -m unittest discover -s tests -v
```

Exit code: `0` tidak ada indikator, `1` ada indikator, `2` pemeriksaan tidak lengkap. Indikator bukan bukti malware dan perlu ditinjau manual.

## Dokumentasi

- [Cara kerja dan cakupan scanner](docs/scanner.md)
- [Catatan keamanan patch](docs/catatan-keamanan.md)
- [Hasil audit](reports/spotx-source-findings.json)

## Lisensi

Turunan SpotX (c) amd64fox, lisensi MIT. Lihat [LICENSE](LICENSE).
