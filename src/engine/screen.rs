//! A fixed 4:3 game screen, scaled to fit the window with black bars.

use macroquad::prelude::*;

/// Game resolution. All game drawing uses 0..800 x 0..600 coordinates.
pub const SIZE: Vec2 = Vec2::new(800.0, 600.0);

pub struct Screen {
    size: Vec2,
    target: RenderTarget,
    camera: Camera2D,
}

impl Screen {
    pub fn new(size: Vec2) -> Self {
        let target = render_target(size.x as u32, size.y as u32);
        target.texture.set_filter(FilterMode::Nearest);

        let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, size.x, size.y));
        camera.render_target = Some(target.clone());

        Self { size, target, camera }
    }

    /// Start drawing the game (into the off-screen target).
    pub fn begin(&self) {
        set_camera(&self.camera);
    }

    /// The last game frame at game resolution (no letterbox bars), e.g. for screenshots.
    #[cfg(debug_assertions)]
    pub fn capture(&self) -> Image {
        self.target.texture.get_texture_data()
    }

    /// Draw the finished game frame to the window, letterboxed.
    pub fn present(&self) {
        set_default_camera();
        clear_background(BLACK);
        let r = letterbox(self.size);
        draw_texture_ex(&self.target.texture, r.x, r.y, WHITE, DrawTextureParams {
            dest_size: Some(r.size()),
            flip_y: true, // render targets come out upside down
            ..Default::default()
        });
    }
}

/// Largest rect with `size`'s aspect ratio that fits the window, centered.
fn letterbox(size: Vec2) -> Rect {
    let screen = vec2(screen_width(), screen_height());
    let fit = size * (screen / size).min_element();
    let pos = (screen - fit) / 2.0;
    Rect::new(pos.x, pos.y, fit.x, fit.y)
}

/// Draws into `target` in game coordinates, then returns to the default
/// camera. Colors blend as usual, but the target's alpha never drops below
/// what's already there (alpha blend: one, one − src alpha). Without this, a
/// half-transparent edge (text, outlines) leaves the target half-transparent
/// there, and whatever is under the target when it's drawn shows through
/// (T024: the title outline looked blue during the intro dissolve).
pub fn draw_offscreen(target: &RenderTarget, draw: impl FnOnce()) {
    let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, SIZE.x, SIZE.y));
    camera.render_target = Some(target.clone());
    set_camera(&camera);
    OPAQUE.with(|m| gl_use_material(m));
    draw();
    gl_use_default_material();
    set_default_camera();
}

/// Runs `draw` (on the current camera) with the blend that keeps opaque
/// pixels opaque, so half-transparent overlays (shadows) darken the frame
/// instead of thinning its alpha.
pub fn keep_opaque(draw: impl FnOnce()) {
    OPAQUE.with(|m| gl_use_material(m));
    draw();
    gl_use_default_material();
}

thread_local! {
    /// The default shaders with an alpha blend that keeps opaque pixels opaque.
    static OPAQUE: Material = {
        use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
        let blend = |src| Some(BlendState::new(Equation::Add, src, BlendFactor::OneMinusValue(BlendValue::SourceAlpha)));
        load_material(
            ShaderSource::Glsl { vertex: OPAQUE_VERTEX, fragment: OPAQUE_FRAGMENT },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: blend(BlendFactor::Value(BlendValue::SourceAlpha)),
                    alpha_blend: blend(BlendFactor::One),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .expect("opaque off-screen material")
    };
}

/// macroquad's own default shaders (quad_gl.rs), unchanged.
const OPAQUE_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}"#;

const OPAQUE_FRAGMENT: &str = r#"#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}"#;
