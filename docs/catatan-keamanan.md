# Arctify — catatan keamanan versi PowerShell

Dokumen ini menjelaskan perubahan defensif terhadap arsip Arctify yang diperiksa secara statis pada 22 Desember 2026. Ini bukan distribusi installer atau rilis yang siap dijalankan.

- `../patches/Arctify-remove-legacy-login.patch`: menghapus 27 baris terkait penggantian bundle autentikasi lama dari versi pertama.
- `../patches/Arctify-v2-remove-unused-login.patch`: menghapus bundle lama yang tidak lagi dirujuk oleh versi kedua. Patch tidak berisi isi biner bundle tersebut.

Kedua perubahan telah diuji penerapannya terhadap salinan sumber yang sesuai, tanpa menjalankan installer. File login milik instalasi Spotify resmi tidak boleh dihapus.

Arsip versi kedua masih memuat mekanisme modifikasi tanda tangan digital. Tanda tangan asli penerbit tidak tetap valid setelah biner yang ditandatangani diubah; mempertahankan verifikasi integritas dan memakai biner resmi merupakan pilihan yang lebih tepercaya. Tidak ada klaim bahwa versi PowerShell aman atau kompatibel. Proyek Rust terdahulu dipindahkan keluar dari versi terkini melalui commit pembersihan; riwayatnya tetap tersedia di Git.

Lihat juga [dokumentasi scanner](scanner.md) untuk cakupan pemeriksaan dan pengujian statis.
