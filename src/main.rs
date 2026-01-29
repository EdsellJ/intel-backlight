use std::env;
use std::fs::{read_to_string, write};
use std::io::{self, Error};
use std::path::Path;

fn percentage_to_raw(percentage: f32, max: u32) -> u32 {
    if percentage < 0.0 || percentage > 100.0 {
        panic!("Percentage must be between 0 and 100");
    }
    let raw = (percentage / 100.0 * max as f32).round() as u32;
    raw.clamp(0, max)  // Ensure it's within bounds
}

fn main() -> io::Result<()> {
    let backlight_dir = Path::new("/sys/class/backlight/intel_backlight");

    // Read max brightness
    let max_path = backlight_dir.join("max_brightness");
    let max_str = read_to_string(&max_path)?;
    let max: u32 = max_str.trim().parse().map_err(|e| Error::new(io::ErrorKind::InvalidData, e))?;

    // Get desired percentage from command-line argument
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <percentage>  # e.g., 50 for 50%", args[0]);
        return Err(Error::new(io::ErrorKind::InvalidInput, "Missing percentage value"));
    }
    let percentage: f32 = args[1].trim().parse().map_err(|e| Error::new(io::ErrorKind::InvalidInput, e))?;

    // Convert to raw value
    let value = percentage_to_raw(percentage, max);

    // Write to brightness file
    let brightness_path = backlight_dir.join("brightness");
    write(&brightness_path, value.to_string())?;

    println!("Brightness set to {} (raw: {}, max: {})", percentage, value, max);
    Ok(())
}
