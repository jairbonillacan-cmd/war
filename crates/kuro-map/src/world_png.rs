//! Strict lossless RGBA8 PNG decoder for `world_ids.png` (`R2-01`, `R2-02`, `R2-03`).
//!
//! Enforces bounded allocations (`MAX_WORLD_PIXELS`, `png::Limits`), binary alpha `{0, 255}`,
//! rejection of opaque `0xFFFF`, full trailing Adler-32 / IDAT CRC / `IEND` verification, and
//! hierarchical 256-pixel fast-path decoding in pure integer Rust.

use crate::{MapLoadError, NO_LOCATION_ID};
use png::{BitDepth, ColorType, Decoder, Limits};
use std::io::Cursor;

/// Maximum supported global overlay resolution (`16_384 x 8_192` = 134,217,728 pixels).
pub(crate) const MAX_WORLD_PIXELS: usize = 16_384 * 8_192;

/// Upper bound on internal `png` crate decoder memory allocations before rejecting malformed headers.
const MAX_PNG_DECODE_LIMIT_BYTES: usize = 16 << 20;

/// 256 consecutive ocean / Mexico-interior RGBA8 pixels (`[255, 255, 0, 0]` repeated 256 times).
const OCEAN_256PX_RGBA: [u8; 1024] = {
    let mut buf = [0u8; 1024];
    let mut i = 0;
    while i < 1024 {
        buf[i] = 255;
        buf[i + 1] = 255;
        i += 4;
    }
    buf
};

const OCEAN_256PX_U16: [u16; 256] = [NO_LOCATION_ID; 256];

fn invalid(path: &str, message: impl Into<String>) -> MapLoadError {
    MapLoadError::Invalid {
        path: path.to_string(),
        message: message.into(),
    }
}

#[inline]
fn is_uniform_rgba(slice: &[u8]) -> bool {
    let mut step = slice.len() / 2;
    while step >= 4 {
        if slice[..step] != slice[step..step * 2] {
            return false;
        }
        step /= 2;
    }
    true
}

fn decode_pow2_span(
    ids_path: &str,
    slice: &[u8],
    x0: usize,
    y: u32,
    valid_range: (u16, usize),
    raster: &mut Vec<u16>,
) -> Result<(), MapLoadError> {
    let px_count = slice.len() / 4;
    if slice == &OCEAN_256PX_RGBA[..slice.len()] {
        raster.extend_from_slice(&OCEAN_256PX_U16[..px_count]);
        return Ok(());
    }
    if px_count >= 16 && is_uniform_rgba(slice) {
        let raw_id = decode_rgba_pixel(
            ids_path,
            (x0, y),
            [slice[0], slice[1], slice[2], slice[3]],
            valid_range,
        )?;
        raster.resize(raster.len() + px_count, raw_id);
        return Ok(());
    }
    if px_count > 16 {
        let quarter = slice.len() / 4;
        for q in 0..4 {
            let sub = &slice[q * quarter..(q + 1) * quarter];
            decode_pow2_span(
                ids_path,
                sub,
                x0 + q * (px_count / 4),
                y,
                valid_range,
                raster,
            )?;
        }
        return Ok(());
    }
    for (k, &px) in slice.as_chunks::<4>().0.iter().enumerate() {
        raster.push(decode_rgba_pixel(ids_path, (x0 + k, y), px, valid_range)?);
    }
    Ok(())
}

#[inline]
fn decode_rgba_pixel(
    ids_path: &str,
    xy: (usize, u32),
    px: [u8; 4],
    valid_range: (u16, usize),
) -> Result<u16, MapLoadError> {
    match px[3] {
        0 => return Ok(NO_LOCATION_ID),
        255 => {}
        alpha => {
            return Err(invalid(
                ids_path,
                format!(
                    "world raster pixel ({}, {}) has non-binary alpha {alpha} (expected 0 or 255)",
                    xy.0, xy.1
                ),
            ));
        }
    }
    let raw_id = u16::from_le_bytes([px[0], px[1]]);
    if raw_id == NO_LOCATION_ID {
        return Err(invalid(
            ids_path,
            format!(
                "world raster pixel ({}, {}) has opaque sentinel id {NO_LOCATION_ID}",
                xy.0, xy.1
            ),
        ));
    }
    if raw_id < valid_range.0 || usize::from(raw_id) >= valid_range.1 {
        return Err(invalid(
            ids_path,
            format!(
                "world raster pixel ({}, {}) has out-of-bounds id {raw_id} (expected {}..{})",
                xy.0, xy.1, valid_range.0, valid_range.1
            ),
        ));
    }
    Ok(raw_id)
}

pub(crate) fn decode_world_ids_png(
    ids_path: &str,
    png_bytes: &[u8],
    expected_width: u32,
    expected_height: u32,
    base_count: u16,
    country_count: usize,
) -> Result<Vec<u16>, MapLoadError> {
    if expected_width == 0 || expected_height == 0 {
        return Err(invalid(ids_path, "PNG dimensions must be non-zero"));
    }
    let width = expected_width as usize;
    let height = expected_height as usize;
    let pixel_count = width
        .checked_mul(height)
        .ok_or_else(|| invalid(ids_path, "PNG dimensions overflow pixel count"))?;
    if pixel_count > MAX_WORLD_PIXELS {
        return Err(invalid(
            ids_path,
            format!("PNG pixel count {pixel_count} exceeds max {MAX_WORLD_PIXELS}"),
        ));
    }
    let expected_row_bytes = width
        .checked_mul(4)
        .ok_or_else(|| invalid(ids_path, "PNG row byte length overflow"))?;

    let mut decoder = Decoder::new(Cursor::new(png_bytes));
    decoder.set_limits(Limits {
        bytes: MAX_PNG_DECODE_LIMIT_BYTES,
    });
    decoder.ignore_checksums(false);
    let mut reader = decoder
        .read_info()
        .map_err(|err| invalid(ids_path, format!("PNG header decode failed: {err}")))?;

    let info = reader.info();
    if info.width != expected_width || info.height != expected_height {
        return Err(invalid(
            ids_path,
            format!(
                "PNG dimensions {}x{} do not match world_meta.ron {}x{}",
                info.width, info.height, expected_width, expected_height
            ),
        ));
    }
    if info.color_type != ColorType::Rgba || info.bit_depth != BitDepth::Eight {
        return Err(invalid(
            ids_path,
            format!(
                "expected RGBA8 PNG, got {:?} {:?}",
                info.color_type, info.bit_depth
            ),
        ));
    }
    if info.interlaced {
        return Err(invalid(
            ids_path,
            "interlaced PNG is not supported for world_ids.png",
        ));
    }

    let valid_range = (base_count, usize::from(base_count) + country_count);
    let mut raster = Vec::with_capacity(pixel_count);

    for y in 0..expected_height {
        let Some(row) = reader
            .next_row()
            .map_err(|err| invalid(ids_path, format!("PNG decode failed at row {y}: {err}")))?
        else {
            return Err(invalid(
                ids_path,
                format!("PNG ended prematurely at row {y} of {expected_height}"),
            ));
        };
        let data = row.data();
        if data.len() != expected_row_bytes {
            return Err(invalid(
                ids_path,
                format!(
                    "PNG row {y} byte length {} != expected {expected_row_bytes}",
                    data.len()
                ),
            ));
        }

        let (chunks256, rem) = data.as_chunks::<1024>();
        for (c256_idx, chunk256) in chunks256.iter().enumerate() {
            decode_pow2_span(
                ids_path,
                chunk256,
                c256_idx * 256,
                y,
                valid_range,
                &mut raster,
            )?;
        }

        let rem_x0 = chunks256.len() * 256;
        for (k, &px) in rem.as_chunks::<4>().0.iter().enumerate() {
            raster.push(decode_rgba_pixel(
                ids_path,
                (rem_x0 + k, y),
                px,
                valid_range,
            )?);
        }
    }

    if reader
        .next_row()
        .map_err(|err| invalid(ids_path, format!("PNG trailing decode failed: {err}")))?
        .is_some()
    {
        return Err(invalid(
            ids_path,
            format!("PNG contained more than {expected_height} rows"),
        ));
    }
    reader
        .finish()
        .map_err(|err| invalid(ids_path, format!("PNG stream integrity failed: {err}")))?;

    Ok(raster)
}
