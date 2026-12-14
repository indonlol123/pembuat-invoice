//! Pembuat invoice sederhana untuk admin kantor dan outlet.
//!
//! Contoh:
//!   cargo run -- --pelanggan "Toko Berkah" --item "Kertas A4:2:55000" --item "Tinta printer:1:85000" --diskon 5 --pajak 11
//!   cargo run -- --pelanggan "Budi" --item "Jasa desain:1:300000" --simpan invoice.txt

use std::env;
use std::fs;
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
struct Item {
    nama: String,
    jumlah: f64,
    harga: i64,
}

impl Item {
    fn subtotal(&self) -> i64 {
        (self.jumlah * self.harga as f64).round() as i64
    }
}

#[derive(Debug, PartialEq)]
struct Invoice {
    pelanggan: String,
    items: Vec<Item>,
    diskon_persen: f64,
    pajak_persen: f64,
}

impl Invoice {
    fn subtotal(&self) -> i64 {
        self.items.iter().map(|i| i.subtotal()).sum()
    }
    fn diskon(&self) -> i64 {
        (self.subtotal() as f64 * self.diskon_persen / 100.0).round() as i64
    }
    fn dasar_pajak(&self) -> i64 {
        self.subtotal() - self.diskon()
    }
    fn pajak(&self) -> i64 {
        (self.dasar_pajak() as f64 * self.pajak_persen / 100.0).round() as i64
    }
    fn total(&self) -> i64 {
        self.dasar_pajak() + self.pajak()
    }

    fn render(&self) -> String {
        let mut out = String::new();
        out.push_str("========================================\n");
        out.push_str("              INVOICE\n");
        out.push_str("========================================\n");
        out.push_str(&format!("Pelanggan : {}\n", self.pelanggan));
        out.push_str("----------------------------------------\n");
        for (idx, item) in self.items.iter().enumerate() {
            out.push_str(&format!(
                "{}. {}\n   {} x {} = {}\n",
                idx + 1,
                item.nama,
                format_jumlah(item.jumlah),
                format_rupiah(item.harga),
                format_rupiah(item.subtotal())
            ));
        }
        out.push_str("----------------------------------------\n");
        out.push_str(&format!("Subtotal  : {}\n", format_rupiah(self.subtotal())));
        if self.diskon_persen > 0.0 {
            out.push_str(&format!(
                "Diskon {}% : -{}\n",
                format_jumlah(self.diskon_persen),
                format_rupiah(self.diskon())
            ));
        }
        if self.pajak_persen > 0.0 {
            out.push_str(&format!(
                "Pajak {}%  : {}\n",
                format_jumlah(self.pajak_persen),
                format_rupiah(self.pajak())
            ));
        }
        out.push_str("----------------------------------------\n");
        out.push_str(&format!("TOTAL     : {}\n", format_rupiah(self.total())));
        out.push_str("========================================\n");
        out.push_str("Terima kasih atas kepercayaan Anda.\n");
        out
    }
}

/// Format angka rupiah dengan pemisah ribuan titik: 195000 -> "Rp195.000"
fn format_rupiah(n: i64) -> String {
    let negatif = n < 0;
    let digits = n.unsigned_abs().to_string();
    let mut hasil = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            hasil.push('.');
        }
        hasil.push(c);
    }
    if negatif {
        format!("-Rp{}", hasil)
    } else {
        format!("Rp{}", hasil)
    }
}

fn format_jumlah(x: f64) -> String {
    if x.fract() == 0.0 {
        format!("{}", x as i64)
    } else {
        format!("{}", x).replace('.', ",")
    }
}

/// Parse item "Nama:jumlah:harga". Nama boleh mengandung spasi.
fn parse_item(s: &str) -> Result<Item, String> {
    let bagian: Vec<&str> = s.rsplitn(3, ':').collect();
    if bagian.len() != 3 {
        return Err(format!(
            "format item salah: '{}' (pakai Nama:jumlah:harga, contoh Kertas A4:2:55000)",
            s
        ));
    }
    let harga_str = bagian[0].trim().replace('.', "").replace(',', "");
    let jumlah_str = bagian[1].trim().replace(',', ".");
    let nama = bagian[2].trim().to_string();
    if nama.is_empty() {
        return Err("nama item tidak boleh kosong".to_string());
    }
    let jumlah: f64 = jumlah_str
        .parse()
        .map_err(|_| format!("jumlah tidak valid: '{}'", bagian[1]))?;
    let harga: i64 = harga_str
        .parse()
        .map_err(|_| format!("harga tidak valid: '{}'", bagian[0]))?;
    if jumlah <= 0.0 {
        return Err("jumlah harus lebih dari 0".to_string());
    }
    if harga < 0 {
        return Err("harga tidak boleh negatif".to_string());
    }
    Ok(Item { nama, jumlah, harga })
}

fn parse_persen(s: &str, nama: &str) -> Result<f64, String> {
    let v: f64 = s
        .replace(',', ".")
        .parse()
        .map_err(|_| format!("{} tidak valid: '{}'", nama, s))?;
    if !(0.0..=100.0).contains(&v) {
        return Err(format!("{} harus antara 0 sampai 100", nama));
    }
    Ok(v)
}

fn bantuan() {
    println!(
        "Pembuat Invoice - alat admin berbahasa Indonesia\n\n\
         Cara pakai:\n  \
         pembuat-invoice --pelanggan \"Nama\" --item \"Nama barang:jumlah:harga\" [--item ...] [--diskon persen] [--pajak persen] [--simpan file.txt]\n\n\
         Contoh:\n  \
         pembuat-invoice --pelanggan \"Toko Berkah\" --item \"Kertas A4:2:55000\" --item \"Tinta printer:1:85000\" --diskon 5 --pajak 11\n  \
         pembuat-invoice --pelanggan \"Budi\" --item \"Jasa desain:1:300000\" --simpan invoice-budi.txt\n\n\
         Catatan:\n  \
         - Item bisa diulang sebanyak yang dibutuhkan.\n  \
         - Harga dalam rupiah bulat, boleh ditulis 55000 atau 55.000.\n  \
         - Jumlah boleh desimal, contoh 1,5 untuk jasa per jam.\n  \
         - Diskon dihitung dari subtotal, pajak dari subtotal setelah diskon."
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h" || a == "bantuan") {
        bantuan();
        return ExitCode::SUCCESS;
    }

    let mut pelanggan = String::from("Pelanggan");
    let mut items: Vec<Item> = Vec::new();
    let mut diskon = 0.0;
    let mut pajak = 0.0;
    let mut simpan: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        let ambil = |i: &mut usize| -> Result<String, String> {
            *i += 1;
            args.get(*i)
                .cloned()
                .ok_or_else(|| format!("nilai untuk {} belum diisi", args[*i - 1]))
        };
        let hasil: Result<(), String> = (|| {
            match args[i].as_str() {
                "--pelanggan" => pelanggan = ambil(&mut i)?,
                "--item" => items.push(parse_item(&ambil(&mut i)?)?),
                "--diskon" => diskon = parse_persen(&ambil(&mut i)?, "diskon")?,
                "--pajak" => pajak = parse_persen(&ambil(&mut i)?, "pajak")?,
                "--simpan" => simpan = Some(ambil(&mut i)?),
                lain => return Err(format!("opsi tidak dikenal: {}", lain)),
            }
            Ok(())
        })();
        if let Err(e) = hasil {
            eprintln!("Error: {}", e);
            return ExitCode::FAILURE;
        }
        i += 1;
    }

    if items.is_empty() {
        eprintln!("Error: minimal satu --item harus diisi.");
        bantuan();
        return ExitCode::FAILURE;
    }

    let invoice = Invoice {
        pelanggan,
        items,
        diskon_persen: diskon,
        pajak_persen: pajak,
    };
    let teks = invoice.render();
    print!("{}", teks);

    if let Some(path) = simpan {
        match fs::write(&path, &teks) {
            Ok(()) => println!("Invoice disimpan ke {}", path),
            Err(e) => {
                eprintln!("Error: gagal menyimpan ke {}: {}", path, e);
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_rupiah_pemisah_ribuan() {
        assert_eq!(format_rupiah(0), "Rp0");
        assert_eq!(format_rupiah(500), "Rp500");
        assert_eq!(format_rupiah(55_000), "Rp55.000");
        assert_eq!(format_rupiah(1_234_567), "Rp1.234.567");
        assert_eq!(format_rupiah(-1_500), "-Rp1.500");
    }

    #[test]
    fn parse_item_biasa_dan_ribuan() {
        let a = parse_item("Kertas A4:2:55000").unwrap();
        assert_eq!(a.nama, "Kertas A4");
        assert_eq!(a.subtotal(), 110_000);
        let b = parse_item("Tinta printer:1:85.000").unwrap();
        assert_eq!(b.harga, 85_000);
        let c = parse_item("Jasa per jam:1,5:100000").unwrap();
        assert_eq!(c.subtotal(), 150_000);
    }

    #[test]
    fn parse_item_salah_ditolak() {
        assert!(parse_item("tanpa titik dua").is_err());
        assert!(parse_item("Barang:0:1000").is_err());
        assert!(parse_item("Barang:1:-500").is_err());
        assert!(parse_item(":1:1000").is_err());
    }

    #[test]
    fn hitung_diskon_dan_pajak() {
        // Subtotal 195.000, diskon 5% = 9.750, dasar 185.250,
        // pajak 11% = 20.378 (pembulatan), total 205.628.
        let inv = Invoice {
            pelanggan: "Toko Berkah".to_string(),
            items: vec![
                parse_item("Kertas A4:2:55000").unwrap(),
                parse_item("Tinta printer:1:85000").unwrap(),
            ],
            diskon_persen: 5.0,
            pajak_persen: 11.0,
        };
        assert_eq!(inv.subtotal(), 195_000);
        assert_eq!(inv.diskon(), 9_750);
        assert_eq!(inv.pajak(), 20_378);
        assert_eq!(inv.total(), 205_628);
    }

    #[test]
    fn tanpa_diskon_pajak_total_sama_subtotal() {
        let inv = Invoice {
            pelanggan: "Budi".to_string(),
            items: vec![parse_item("Jasa desain:1:300000").unwrap()],
            diskon_persen: 0.0,
            pajak_persen: 0.0,
        };
        assert_eq!(inv.total(), 300_000);
        assert!(inv.render().contains("TOTAL     : Rp300.000"));
    }

    #[test]
    fn persen_di_luar_rentang_ditolak() {
        assert!(parse_persen("101", "diskon").is_err());
        assert!(parse_persen("-1", "pajak").is_err());
        assert_eq!(parse_persen("11", "pajak").unwrap(), 11.0);
    }
}
