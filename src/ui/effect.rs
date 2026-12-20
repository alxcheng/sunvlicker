//! A frame animation from a horizontal strip, played once, drawn as one
//! opaque color (the strip is white; the color tints it). Nearest filtering,
//! scaled by whole numbers. Spec: docs/spec/effects.md.

use macroquad::prelude::*;

pub struct FrameAnim {
    texture: Texture2D,
    pub frames: usize,
    /// One frame's size in strip pixels.
    pub frame: Vec2,
}

impl FrameAnim {
    pub fn from_png(png: &[u8], frame_w: f32) -> Self {
        let texture = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
        texture.set_filter(FilterMode::Nearest);
        let frames = ((texture.width() / frame_w).round() as usize).max(1);
        Self { frame: vec2(frame_w, texture.height()), frames, texture }
    }

    /// Seconds to play once at `fps`.
    pub fn duration(&self, fps: f32) -> f32 {
        self.frames as f32 / fps.max(0.1)
    }

    /// Draws `frame` centered on `center`, `scale` screen pixels per strip pixel.
    pub fn draw_frame(&self, frame: usize, center: Vec2, scale: f32, color: Color) {
        let size = self.frame * scale;
        let at = (center - size / 2.0).round();
        let src = Rect::new(frame.min(self.frames - 1) as f32 * self.frame.x, 0.0, self.frame.x, self.frame.y);
        draw_texture_ex(&self.texture, at.x, at.y, color, DrawTextureParams { dest_size: Some(size), source: Some(src), ..Default::default() });
    }

    /// Draws the frame for `t` seconds in; nothing once it's over.
    pub fn draw_at(&self, t: f32, fps: f32, center: Vec2, scale: f32, color: Color) {
        if let Some(f) = frame_at(t, fps, self.frames) {
            self.draw_frame(f, center, scale, color);
        }
    }
}

/// Frame shown `t` seconds in at `fps`, or None before 0 or after the last.
pub fn frame_at(t: f32, fps: f32, frames: usize) -> Option<usize> {
    if t < 0.0 {
        return None;
    }
    let f = (t * fps) as usize;
    (f < frames).then_some(f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_each_frame_once() {
        assert_eq!(frame_at(-0.01, 12.0, 4), None);
        assert_eq!(frame_at(0.0, 12.0, 4), Some(0));
        assert_eq!(frame_at(0.09, 12.0, 4), Some(1));
        assert_eq!(frame_at(0.32, 12.0, 4), Some(3));
        assert_eq!(frame_at(0.34, 12.0, 4), None);
    }
}
