//! The dimensions offered before a picture is placed, and the pixels kept at each quality.

use super::*;

type Size = (usize, usize);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    /// Keep the original behaviour for existing scripts and projects.
    #[default]
    Standard,
    /// Use as many pixels as the project can hold at the picture's aspect ratio.
    High,
    /// Refuse a reduction, for callers that haven't agreed to one.
    Original,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ImageSizes {
    pub original: Size,
    pub standard: Size,
    pub high: Size,
}

impl ImageSizes {
    /// For an upright picture. Compute the sizes before allocating any pixels.
    pub fn new(w: usize, h: usize) -> Result<Self, String> {
        too_big(w as u64, h as u64, MAX_IMPORT_PIXELS)?;
        Ok(Self::checked(w, h))
    }

    /// The decoder has already checked the dimensions and available memory.
    pub(super) fn checked(w: usize, h: usize) -> Self {
        let original = (w, h);
        let mut standard = original;
        while !fits(standard, MAX_PLACED_SIDE) {
            standard = halved(standard);
        }
        // The shorter side is rounded to the nearest pixel. Check the rounded size against both limits:
        // even a 4096 px square has too many pixels for a project.
        let long = w.max(h);
        let scaled = |side: usize| {
            let scale = |n: usize| ((n as u64 * side as u64 + long as u64 / 2) / long as u64).max(1) as usize;
            (scale(w), scale(h))
        };
        let (mut lo, mut hi) = (1, long.min(MAX_PLACED_SIDE));
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if fits(scaled(mid), MAX_PLACED_SIDE) {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        Self { original, standard, high: scaled(lo) }
    }

    /// Read only the headers. A phone's photo is shown the same way up as it will be placed.
    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_BYTES {
            return Err(format!("it's {} bytes; up to {MAX_BYTES}", bytes.len()));
        }
        let (w, h, turn) = if bytes.starts_with(&PNG) {
            let (w, h) = png_size(bytes)?;
            (w as usize, h as usize, 1)
        } else if is_jpeg(bytes) {
            let (decoder, w, h) = jpeg_header(bytes)?;
            (w, h, decoder.exif().map_or(1, |e| orientation(e)))
        } else if is_webp(bytes) {
            let (decoder, turn) = webp_header(bytes)?;
            let (w, h) = decoder.dimensions();
            (w as usize, h as usize, turn)
        } else {
            return Err(foreign(bytes));
        };
        if turn >= 5 { Self::new(h, w) } else { Self::new(w, h) }
    }

    pub fn reduced(self) -> bool {
        self.standard != self.original
    }

    pub(super) fn resize(self, level: Level, quality: Quality) -> Result<Level, String> {
        if !self.reduced() {
            return Ok(level);
        }
        match quality {
            Quality::Standard => Ok(shrunk_to(level, MAX_PLACED_SIDE)),
            Quality::High => Ok(resample(&level, self.high)),
            Quality::Original => {
                let (w, h) = self.original;
                let (x, y) = self.high;
                Err(format!("the original is {w} by {h} px; at most {x} by {y} px fit. Choose high or standard quality to reduce it"))
            }
        }
    }
}

/// Average each output pixel's exact area of the original. A thin line between sample centres still contributes.
/// Coordinates are in units of 1/w and 1/h of a source pixel, so every output pixel has area src.w * src.h.
fn resample(src: &Level, (w, h): Size) -> Level {
    let mut rgb = Vec::with_capacity(w * h * 3);
    let area = (src.w * src.h) as u64;
    for y in 0..h {
        let (top, bottom) = (y * src.h, (y + 1) * src.h);
        for x in 0..w {
            let (left, right) = (x * src.w, (x + 1) * src.w);
            let mut sum = [0_u64; 3];
            for row in top / h..bottom.div_ceil(h) {
                let dy = bottom.min((row + 1) * h) - top.max(row * h);
                for col in left / w..right.div_ceil(w) {
                    let dx = right.min((col + 1) * w) - left.max(col * w);
                    let i = (row * src.w + col) * 3;
                    for (k, channel) in sum.iter_mut().enumerate() {
                        *channel += u64::from(src.rgb[i + k]) * (dx * dy) as u64;
                    }
                }
            }
            rgb.extend(sum.map(|v| ((v + area / 2) / area) as u8));
        }
    }
    Level { w, h, rgb }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_respects_both_limits_and_never_enlarges_the_source() {
        for (source, standard, high) in [
            ((5100, 6600), (2550, 3300), (3165, 4096)),
            ((4096, 4096), (2048, 2048), (4000, 4000)),
            ((8000, 8000), (4000, 4000), (4000, 4000)),
            ((16384, 1), (4096, 1), (4096, 1)),
            ((4096, 20), (4096, 20), (4096, 20)),
        ] {
            let sizes = ImageSizes::new(source.0, source.1).unwrap();
            assert_eq!((sizes.standard, sizes.high), (standard, high));
            assert!(fits(sizes.high, MAX_PLACED_SIDE));
        }
        assert!(ImageSizes::new(8001, 8000).is_err());
        assert!(ImageSizes::new(0, 10).is_err());
        for file in [&include_bytes!("../../testdata/corner-turned.jpg")[..], &include_bytes!("../../testdata/corner-turned.webp")[..]] {
            assert_eq!(ImageSizes::read(file).unwrap().original, (32, 16));
        }
    }
}
