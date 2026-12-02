//! Decoding of `<image>` raster data into PNG.

use std::io::Cursor;

use base64::{
    alphabet,
    engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig},
    Engine,
};
use image::{GrayImage, ImageFormat, Luma};

/// Base64 decoder that tolerates missing or extra padding.
const BASE64: GeneralPurpose = GeneralPurpose::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// Refuse rasters larger than this to keep memory bounded.
const MAX_PIXELS: u64 = 4096 * 65_536;

/// Attributes of an `<image>` element that matter for decoding.
#[derive(Debug, Default)]
pub struct RasterSpec<'a> {
    pub width: Option<&'a str>,
    pub height: Option<&'a str>,
    pub mode: Option<&'a str>,
    pub compress: Option<&'a str>,
}

#[derive(Debug)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub png: Vec<u8>,
    /// Non-fatal issues a real printer would show (user facing).
    pub warnings: Vec<String>,
}

/// Decode a monochrome ePOS raster (1 bit per dot, rows padded to a byte).
pub fn decode(spec: &RasterSpec, data: &str, paper_dots: u32) -> Result<Raster, String> {
    let width = dimension(spec.width, "width")?;
    let height = dimension(spec.height, "height")?;
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(format!(
            "The image is too large to display ({width}×{height})."
        ));
    }

    let mode = spec.mode.unwrap_or("mono");
    if mode != "mono" {
        return Err(format!("Images in \"{mode}\" mode are not supported yet."));
    }
    let compress = spec.compress.unwrap_or("none");
    if !matches!(compress, "none" | "auto") {
        return Err(format!(
            "Compressed images (\"{compress}\") are not supported yet."
        ));
    }

    let cleaned: String = data.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = BASE64
        .decode(cleaned)
        .map_err(|_| "The image data is corrupted.".to_string())?;

    let mut warnings = Vec::new();
    // Like a real Epson, each raster row ends on a byte boundary.
    let bytes_per_row = width.div_ceil(8) as usize;
    let expected = bytes_per_row * height as usize;
    if bytes.len() < expected {
        warnings.push(format!(
            "Part of the image is missing ({} of {expected} bytes received). The end of the ticket may be blank.",
            bytes.len()
        ));
    }
    if width % 8 != 0 {
        warnings.push(format!(
            "The image width ({width} px) is not a multiple of 8. A real Epson printer may print this ticket slanted."
        ));
    }
    if width > paper_dots {
        warnings.push(format!(
            "This ticket is wider than the selected paper ({width} px instead of {paper_dots} px). A real printer would cut off the right side."
        ));
    }

    let img = GrayImage::from_fn(width, height, |x, y| {
        let byte = bytes
            .get(y as usize * bytes_per_row + x as usize / 8)
            .copied()
            .unwrap_or(0);
        let black = (byte >> (7 - x % 8)) & 1 == 1;
        Luma([if black { 0 } else { 255 }])
    });

    let mut png = Vec::new();
    img.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .map_err(|e| format!("Could not encode the image: {e}"))?;

    Ok(Raster {
        width,
        height,
        png,
        warnings,
    })
}

fn dimension(value: Option<&str>, name: &str) -> Result<u32, String> {
    value
        .and_then(|v| v.parse::<u32>().ok())
        .filter(|v| *v > 0)
        .ok_or_else(|| format!("The image has an invalid {name}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec<'a>(width: &'a str, height: &'a str) -> RasterSpec<'a> {
        RasterSpec {
            width: Some(width),
            height: Some(height),
            ..Default::default()
        }
    }

    fn pixels(raster: &Raster) -> GrayImage {
        image::load_from_memory(&raster.png).unwrap().to_luma8()
    }

    #[test]
    fn decodes_mono_rows() {
        // 8x2: first row black, second row white.
        let raster = decode(&spec("8", "2"), "/wA=", 576).unwrap();
        assert!(raster.warnings.is_empty());
        let img = pixels(&raster);
        assert_eq!(img.get_pixel(3, 0)[0], 0);
        assert_eq!(img.get_pixel(3, 1)[0], 255);
    }

    #[test]
    fn rows_are_byte_aligned() {
        // 4 px wide: each row still uses a full byte (0xF0, 0x0F).
        let raster = decode(&spec("4", "2"), "8A8=", 576).unwrap();
        let img = pixels(&raster);
        assert_eq!(img.get_pixel(0, 0)[0], 0);
        assert_eq!(img.get_pixel(0, 1)[0], 255);
        assert!(raster.warnings.iter().any(|w| w.contains("multiple of 8")));
    }

    #[test]
    fn warns_when_wider_than_paper() {
        let raster = decode(&spec("16", "1"), "AAA=", 8).unwrap();
        assert!(raster.warnings.iter().any(|w| w.contains("wider than")));
    }

    #[test]
    fn warns_when_truncated() {
        let raster = decode(&spec("8", "4"), "/w==", 576).unwrap();
        assert!(raster.warnings.iter().any(|w| w.contains("missing")));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(decode(&spec("0", "1"), "", 576).is_err());
        assert!(decode(&spec("8", "1"), "!!", 576).is_err());
        let gray = RasterSpec {
            mode: Some("gray16"),
            ..spec("8", "1")
        };
        assert!(decode(&gray, "AA==", 576).is_err());
    }
}
