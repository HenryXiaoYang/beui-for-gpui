//! Compares the player's images with Chrome's.

use crate::parity;
use anyhow::{Context as _, Result};
use image::{Rgb, RgbImage};
use std::fs;

/// Prints one line per image and saves `<name>.diff.png` next to it: Chrome, GPUI, and the
/// difference, side by side.
///
/// `mean` is the average channel difference out of 255 over the whole image. `over 24` and
/// `over 64` are how many of 10,000 pixels differ by more than that in some channel; text and
/// curve edges stay below the first, and misplaced things exceed the second. `box` is where the
/// large differences are, in CSS pixels.
pub fn compare(key: &str) -> Result<()> {
    let out = parity().join("out").join(key);
    println!(
        "{:<34} {:>7} {:>8} {:>8}  box over 64",
        "image", "mean", "over 24", "over 64"
    );
    let mut count = 0;
    for theme in ["light", "dark"] {
        let Ok(entries) = fs::read_dir(out.join(theme)) else {
            continue;
        };
        let mut names: Vec<(std::time::SystemTime, String)> = Vec::new();
        for entry in entries {
            let entry = entry?;
            let file = entry.file_name().to_string_lossy().into_owned();
            if let Some(name) = file.strip_suffix(".chrome.png") {
                names.push((entry.metadata()?.modified()?, name.to_string()));
            }
        }
        names.sort();
        for (_, name) in names {
            let open = |side: &str| {
                let path = out.join(theme).join(format!("{name}.{side}.png"));
                image::open(&path)
                    .map(|image| image.to_rgb8())
                    .with_context(|| format!("opening {}", path.display()))
            };
            let (chrome, gpui) = (open("chrome")?, open("gpui")?);
            anyhow::ensure!(
                chrome.dimensions() == gpui.dimensions(),
                "{theme}/{name}: sizes differ, {:?} and {:?}",
                chrome.dimensions(),
                gpui.dimensions()
            );
            report(&format!("{theme}/{name}"), &chrome, &gpui)
                .save(out.join(theme).join(format!("{name}.diff.png")))?;
            count += 1;
        }
    }
    anyhow::ensure!(count > 0, "no images from Chrome in {}", out.display());
    Ok(())
}

fn report(label: &str, chrome: &RgbImage, gpui: &RgbImage) -> RgbImage {
    let (width, height) = chrome.dimensions();
    let mut sheet = RgbImage::new(width * 3, height);
    let (mut sum, mut over_24, mut over_64) = (0u64, 0u64, 0u64);
    let mut area: Option<[u32; 4]> = None;
    for (x, y, a) in chrome.enumerate_pixels() {
        let b = gpui.get_pixel(x, y);
        let difference: [u8; 3] = std::array::from_fn(|i| a[i].abs_diff(b[i]));
        let worst = difference.into_iter().max().unwrap_or(0);
        sum += difference.iter().map(|d| u64::from(*d)).sum::<u64>();
        over_24 += u64::from(worst > 24);
        if worst > 64 {
            over_64 += 1;
            let [l, t, r, b] = area.unwrap_or([x, y, x, y]);
            area = Some([l.min(x), t.min(y), r.max(x), b.max(y)]);
        }
        sheet.put_pixel(x, y, *a);
        sheet.put_pixel(width + x, y, *b);
        // Amplified, since most differences are too small to see.
        let shown = 255 - worst.saturating_mul(3);
        sheet.put_pixel(2 * width + x, y, Rgb([255, shown, shown]));
    }
    let pixels = u64::from(width) * u64::from(height);
    let share = |n: u64| n as f64 * 10_000. / pixels as f64;
    let area = area.map_or(String::from("-"), |[l, t, r, b]| {
        format!("x {}..{} y {}..{}", l / 2, r / 2, t / 2, b / 2)
    });
    println!(
        "{label:<34} {:>7.3} {:>8.1} {:>8.1}  {area}",
        sum as f64 / (pixels * 3) as f64,
        share(over_24),
        share(over_64)
    );
    sheet
}
