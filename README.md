# Pembuat Invoice

CLI Rust berbahasa Indonesia untuk admin kantor dan outlet: buat invoice rapi dari daftar item, lengkap dengan hitungan diskon dan pajak (misalnya PPN 11%). Tanpa dependensi eksternal, hanya standard library Rust.

## Cara pakai

```bash
cargo run -- --pelanggan "Toko Berkah" --item "Kertas A4:2:55000" --item "Tinta printer:1:85000" --diskon 5 --pajak 11
```

Hasilnya:

```
========================================
              INVOICE
========================================
Pelanggan : Toko Berkah
----------------------------------------
1. Kertas A4
   2 x Rp55.000 = Rp110.000
2. Tinta printer
   1 x Rp85.000 = Rp85.000
----------------------------------------
Subtotal  : Rp195.000
Diskon 5% : -Rp9.750
Pajak 11%  : Rp20.378
----------------------------------------
TOTAL     : Rp205.628
========================================
Terima kasih atas kepercayaan Anda.
```

## Opsi

| Opsi | Keterangan |
|---|---|
| `--pelanggan "Nama"` | Nama pelanggan di invoice |
| `--item "Nama:jumlah:harga"` | Satu baris item, bisa diulang. Harga rupiah bulat, boleh `55000` atau `55.000`. Jumlah boleh desimal (`1,5`) |
| `--diskon persen` | Diskon persen dari subtotal (0-100) |
| `--pajak persen` | Pajak persen dari subtotal setelah diskon (0-100) |
| `--simpan file.txt` | Simpan invoice ke file teks, siap dicetak atau dikirim |
| `--help` | Tampilkan bantuan |

Contoh simpan ke file:

```bash
cargo run -- --pelanggan "Budi" --item "Jasa desain:1:300000" --simpan invoice-budi.txt
```

## Tes

```bash
cargo test
```

6 unit test: format rupiah, parse item, penolakan input salah, hitungan diskon + pajak, dan validasi persen.

## Lisensi

MIT

## Versi Android

Pembuat Invoice juga tersedia sebagai aplikasi Android. Unduh APK dari [GitHub Releases](https://github.com/indonlol123/pembuat-invoice/releases/latest), lalu pasang berkas `pembuat-invoice-v1.0.0.apk`. Kode sumber Android dan cara build ulang ada di folder [`android/`](android/).
