//! Text layout and cache policies independent of the rasterizer and font files.
use std::collections::HashMap;

/// Allocation-free FNV-1a fingerprint for approximate measurement caches.
/// Combine with size and face. Collisions are possible; not an identity check.
pub fn measure_key(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Normalize an interface scale to 1–1.5, resetting non-finite inputs to 1.
pub fn text_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(1.0, 1.5)
    } else {
        1.0
    }
}

/// Scale sizes up to and including `cutoff`, rounding to the nearest pixel.
pub fn scaled_px(px: u32, scale: f32, cutoff: u32) -> u32 {
    if px <= cutoff && scale != 1.0 {
        (px as f32 * scale).round() as u32
    } else {
        px
    }
}

/// Sum advances and take the maximum height, skipping unavailable runs.
pub fn measure_runs<'a>(
    runs: impl IntoIterator<Item = &'a str>,
    mut measure: impl FnMut(&'a str) -> Option<(i32, i32)>,
) -> (i32, i32) {
    let mut width = 0;
    let mut height = 0;
    for run in runs {
        if let Some((run_width, run_height)) = measure(run) {
            width += run_width;
            height = height.max(run_height);
        }
    }
    (width, height)
}

/// Draw runs on a common baseline, advancing by each actual drawn width.
/// A nonpositive primary ascent selects the largest available run ascent.
/// Missing metrics align to the reference. Return total advance and tallest
/// run height, not the bounding box of the shifted pixels.
pub fn draw_runs<'a, C>(
    context: &mut C,
    runs: &[&'a str],
    (x, y): (i32, i32),
    primary_ascent: i32,
    mut ascent_of: impl FnMut(&mut C, &'a str) -> Option<i32>,
    mut draw: impl FnMut(&mut C, &'a str, i32, i32) -> (i32, i32),
) -> (i32, i32) {
    let mut reference = primary_ascent;
    if reference <= 0 {
        reference = runs
            .iter()
            .filter_map(|run| ascent_of(context, run))
            .max()
            .unwrap_or(0);
    }
    let mut cursor = x;
    let mut height = 0;
    for &run in runs {
        let ascent = ascent_of(context, run).unwrap_or(reference);
        let (run_width, run_height) = draw(context, run, cursor, y + (reference - ascent));
        cursor += run_width;
        height = height.max(run_height);
    }
    (cursor - x, height)
}

/// When over the soft limit, release every texture not used this frame.
/// Entries hold (handle, width, height, last drawn frame). Handles must
/// be independently releasable. Current entries survive even above the limit.
pub fn evict_stale<K, H: Copy>(
    textures: &mut HashMap<K, (H, i32, i32, u64)>,
    cap: usize,
    frame: u64,
    mut release: impl FnMut(H),
) -> u32 {
    let mut evicted = 0;
    if textures.len() > cap {
        textures.retain(|_, entry| {
            let keep = entry.3 == frame;
            if !keep {
                release(entry.0);
                evicted += 1;
            }
            keep
        });
    }
    evicted
}
