mod conversion;

use anyhow::Result;
use conversion::{convert_unit, get_history, save_history};

pub fn convert_and_save(from: &str, to: &str, value: f64) -> Result<()> {
    let result = convert_unit(from, to, value)?;
    println!("{value} {from} = {result} {to}");
    save_history(from, to, value, result)?;
    Ok(())
}

pub fn list_units() {
    println!("Satuan yang didukung:");
    println!("1. suhu   : celsius, fahrenheit, kelvin");
    println!("2. panjang: cm, inch, km, miles");
}

pub fn show_history() -> Result<()> {
    let history = get_history()?;
    if history.is_empty() {
        println!("Riwayat kosong");
    } else {
        println!("Riwayat Konversi:");
        for (i, h) in history.iter().enumerate() {
            println!(
                "{}. {} {} = {} {}",
                i + 1,
                h.input,
                h.from_unit,
                h.output,
                h.to_unit
            );
        }
    }
    Ok(())
}
