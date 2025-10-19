use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

#[derive(Serialize, Deserialize)]
pub struct Conversion {
    pub from_unit: String,
    pub to_unit: String,
    pub input: f64,
    pub output: f64,
}

/// Melakukan konversi antar satuan
pub fn convert_unit(from: &str, to: &str, value: f64) -> Result<f64> {
    let suhu = ["celsius", "fahrenheit", "kelvin"];
    let panjang = ["cm", "inch", "km", "miles"];

    if !suhu.contains(&from) {
        return Err(anyhow!("Satuan asal '{}' tidak dikenali", from));
    }

    if !suhu.contains(&to) {
        return Err(anyhow!("Satuan tujuan '{}' tidak dikenali", to));
    }

    if suhu.contains(&from) && suhu.contains(&to) {
        let result = match (from, to) {
        ("celsius", "fahrenheit") => value * 9.0 / 5.0 + 32.0,
        ("fahrenheit", "celsius") => (value - 32.0) * 5.0 / 9.0,
        ("celsius", "kelvin") => value + 273.15,
        ("kelvin", "celsius") => value - 273.15,
        ("kelvin", "fahrenheit") => (value - 273.15) * 9.0 / 5.0 + 32.0,
        ("fahrenheit", "kelvin") => (value - 32.0) * 5.0 / 9.0 + 273.15,
        
        (f, t) if f == t => value,
        
        _ => return Err(anyhow!("Konversi dari '{}' ke '{}' tidak didukung", from, to)),
        };
        Ok(result)
    } else if panjang.contains(&from) && panjang.contains(&to) {
        let cm_value = match from {
            "cm" => value,
            "inch" => value * 2.54,
            "km" => value * 100_000.0,
            "miles" => value * 160_934.4,
            _ => return Err(anyhow!("Satuan asal {from} tidak dikenali")),
        };

        let result = match to {
            "cm" => cm_value,
            "inch" => cm_value / 2.54,
            "km" => cm_value / 100_000.0,
            "miles" => cm_value / 160_934.4,
            _ => return Err(anyhow!("Satuan tujuan {to} tidak dikenali")),
        };

        Ok(result)
    } else {
        Err(anyhow!("Tidak dapat mengonversi antar kategori ({from} → {to})"))
    }
}

pub fn save_history(from: &str, to: &str, input: f64, output: f64) -> Result<()> {
    let mut history = get_history().unwrap_or_default();
    history.push_front(Conversion {
        from_unit: from.to_string(),
        to_unit: to.to_string(),
        input,
        output,
    });

    let json = serde_json::to_string_pretty(&history)?;
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open("conversion.json")
        .context("Gagal membuka file history")?;

    file.write_all(json.as_bytes())
        .context("Gagal menulis riwayat konversi")?;

    Ok(())
}

pub fn get_history() -> Result<VecDeque<Conversion>> {
    let path = Path::new("conversion.json");
    if !path.exists() {
        return Ok(VecDeque::new());
    }

    let data = fs::read_to_string(path).context("Gagal membaca file history")?;
    let history = serde_json::from_str(&data).context("Gagal mem-parse JSON history")?;
    Ok(history)
}
