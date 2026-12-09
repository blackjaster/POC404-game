//! Looping MP4 background frame player for the POC404 Liquid Glass UI theme.
use crate::hud::{HudAtlas, HudBatch, POC404_BG_SIZE, POC404_BG_SPRITE, rgba};
use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering},
};

const BG_BIN: &[u8] = include_bytes!("poc404_bg.bin");
const BG_FPS: f32 = 12.0;

static FRAMES: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
static LAST_FRAME: AtomicUsize = AtomicUsize::new(usize::MAX);

fn frames() -> &'static [Vec<u8>] {
    FRAMES
        .get_or_init(|| {
            if BG_BIN.len() < 4 {
                return Vec::new();
            }
            let count = u32::from_le_bytes([BG_BIN[0], BG_BIN[1], BG_BIN[2], BG_BIN[3]]) as usize;
            let mut pos = 4usize;
            let mut out = Vec::with_capacity(count);
            for _ in 0..count {
                if pos + 4 > BG_BIN.len() {
                    break;
                }
                let len = u32::from_le_bytes([
                    BG_BIN[pos],
                    BG_BIN[pos + 1],
                    BG_BIN[pos + 2],
                    BG_BIN[pos + 3],
                ]) as usize;
                pos += 4;
                if pos + len > BG_BIN.len() {
                    break;
                }
                if let Ok((w, h, rgba_bytes)) = crate::hud::decode_bytes(&BG_BIN[pos..pos + len]) {
                    if w == POC404_BG_SIZE && h == POC404_BG_SIZE {
                        out.push(rgba_bytes);
                    }
                }
                pos += len;
            }
            out
        })
        .as_slice()
}

pub fn reset_upload() {
    LAST_FRAME.store(usize::MAX, Ordering::Relaxed);
}

pub fn draw(
    atlas: &HudAtlas,
    batch: &mut HudBatch,
    w: f32,
    h: f32,
    elapsed: std::time::Duration,
) {
    // Pure #000000 backdrop
    batch.fill(atlas, 0.0, 0.0, w, h, rgba(0, 0, 0, 255));
    let list = frames();
    if list.is_empty() {
        return;
    }
    let idx = (elapsed.as_secs_f32() * BG_FPS) as usize % list.len();
    if let Some(rect) = atlas.sprites.get(POC404_BG_SPRITE) {
        let prev = LAST_FRAME.swap(idx, Ordering::Relaxed);
        if prev != idx {
            batch.patches.push(crate::font::Patch {
                x: (rect.u0 * atlas.width as f32).round() as u32,
                y: (rect.v0 * atlas.height as f32).round() as u32,
                width: POC404_BG_SIZE,
                height: POC404_BG_SIZE,
                rgba: list[idx].clone(),
            });
        }
        // Cover the viewport cleanly
        let side = w.max(h);
        let dx = (w - side) / 2.0;
        let dy = (h - side) / 2.0;
        batch.sprite_scaled(atlas, POC404_BG_SPRITE, dx, dy, side, side, u32::MAX);
    }
}
