pub mod video_pass;
pub mod anime4k;
pub mod spatial;
pub mod smooth;

use glow::HasContext;
use std::borrow::Cow;

pub(crate) fn is_gles(gl: &glow::Context) -> bool {
    let ver = unsafe { gl.get_parameter_string(glow::VERSION) };
    ver.starts_with("OpenGL ES")
}

pub(crate) fn has_oes_external(gl: &glow::Context) -> bool {
    is_gles(gl) && gl.supported_extensions().contains("GL_OES_EGL_image_external_essl3")
}

/// Adapts OpenGL ES 3.0/3.1 GLSL shaders to desktop OpenGL 3.3/4.3 Core when running on desktop GL.
/// On OpenGL ES, returns the shader source unchanged.
pub(crate) fn adapt_glsl<'a>(gl: &glow::Context, src: &'a str) -> Cow<'a, str> {
    if is_gles(gl) {
        return Cow::Borrowed(src);
    }
    let mut out = String::with_capacity(src.len() + 16);
    for (i, raw_line) in src.lines().enumerate() {
        let line = raw_line.trim_end_matches('\r');
        let trimmed = line.trim();
        if i == 0 && trimmed == "#version 300 es" {
            out.push_str("#version 330 core\n");
        } else if i == 0 && trimmed == "#version 310 es" {
            out.push_str("#version 430 core\n");
        } else if trimmed.starts_with("precision ") && trimmed.ends_with(';') {
            // Desktop GLSL core profiles don't accept ES `precision ...;` statements
            // for opaque types like `usampler2D`; omit standalone precision declarations.
            continue;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    Cow::Owned(out)
}
