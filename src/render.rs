//! Glow-based 3D renderer: flat-shaded faces, screen-space expanded line quads,
//! background gradient, ground grid, axes and simple ground shadows.

use eframe::egui_glow::glow as gl;
use gl::HasContext;

use crate::math::{Mat4, Vec3};
use crate::model::{Context, Document, Guide, Instance};

#[allow(dead_code)]
pub const DEFAULT_FACE_COLOR: [f32; 4] = [0.88, 0.875, 0.85, 1.0];

/// Everything drawn this frame. Buffers are f32 streams built by the app.
#[derive(Default, Clone)]
#[allow(dead_code)]
pub struct SceneBuffers {
    /// [pos3, normal3, color4] * 3 per triangle
    pub faces: Vec<f32>,
    /// translucent face overlays (selection / hover tints), same layout
    pub overlay_faces: Vec<f32>,
    /// [pos3, other3, side1, color4, width1] * 6 per line segment
    pub lines: Vec<f32>,
    /// overlays drawn after geometry without depth writes (selection edges)
    pub overlay_lines: Vec<f32>,
    /// ground shadows (same layout as faces)
    pub shadows: Vec<f32>,
    pub bg_top: [f32; 4],
    pub bg_bottom: [f32; 4],
    /// NDC y of the horizon for the gradient
    pub horizon_y: f32,
    pub clear_depth: bool,
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct DrawOpts {
    pub show_faces: bool,
    pub show_edges: bool,
    pub show_guides: bool,
    pub line_width: f32,
    /// global alpha multiplier (ghost mode = ~0.25)
    pub alpha: f32,
    /// selected entity highlight
    pub sel_color: [f32; 4],
}

impl Default for DrawOpts {
    fn default() -> Self {
        DrawOpts {
            show_faces: true,
            show_edges: true,
            show_guides: true,
            line_width: 1.5,
            alpha: 1.0,
            sel_color: [0.10, 0.40, 0.90, 1.0],
        }
    }
}

pub struct Renderer {
    face_prog: gl::Program,
    face_vao: gl::VertexArray,
    face_vbo: gl::Buffer,
    line_prog: gl::Program,
    line_vao: gl::VertexArray,
    line_vbo: gl::Buffer,
    bg_prog: gl::Program,
    bg_vao: gl::VertexArray,
    #[allow(dead_code)]
    bg_vbo: gl::Buffer,
    // face uniforms
    f_vp: Option<gl::UniformLocation>,
    f_light: Option<gl::UniformLocation>,
    f_ambient: Option<gl::UniformLocation>,
    f_diffuse: Option<gl::UniformLocation>,
    f_unlit: Option<gl::UniformLocation>,
    // line uniforms
    l_vp: Option<gl::UniformLocation>,
    l_viewport: Option<gl::UniformLocation>,
    // bg uniforms
    b_top: Option<gl::UniformLocation>,
    b_bottom: Option<gl::UniformLocation>,
    b_horizon: Option<gl::UniformLocation>,
}

const FACE_VS: &str = r#"
#version 330 core
uniform mat4 uVP;
in vec3 aPos;
in vec3 aNormal;
in vec4 aColor;
out vec4 vColor;
out vec3 vNormal;
void main() {
    vColor = aColor;
    vNormal = aNormal;
    gl_Position = uVP * vec4(aPos, 1.0);
}
"#;

const FACE_FS: &str = r#"
#version 330 core
uniform vec3 uLightDir;
uniform float uAmbient;
uniform float uDiffuse;
uniform float uUnlit;
in vec4 vColor;
in vec3 vNormal;
out vec4 frag;
void main() {
    vec4 c = vColor;
    if (uUnlit < 0.5) {
        vec3 n = normalize(vNormal);
        if (!gl_FrontFacing) n = -n;
        float diff = max(dot(n, uLightDir), 0.0);
        float light = uAmbient + diff * uDiffuse;
        c = vec4(c.rgb * light, c.a);
    }
    // premultiplied alpha (egui blend mode)
    frag = vec4(c.rgb * c.a, c.a);
}
"#;

const LINE_VS: &str = r#"
#version 330 core
uniform mat4 uVP;
uniform vec2 uViewport; // pixels
in vec3 aPos;
in vec3 aOther;
in float aSide;
in vec4 aColor;
in float aWidth;
out vec4 vColor;
void main() {
    vColor = aColor;
    vec4 cp = uVP * vec4(aPos, 1.0);
    vec4 co = uVP * vec4(aOther, 1.0);
    float wp = max(abs(cp.w), 1e-6);
    float wo = max(abs(co.w), 1e-6);
    vec2 np = cp.xy / cp.w;
    vec2 no = co.xy / co.w;
    vec2 d = np - no;
    d.x *= uViewport.x / uViewport.y;
    float len = length(d);
    if (len < 1e-9) {
        gl_Position = cp;
        return;
    }
    d /= len;
    vec2 nrm = vec2(-d.y, d.x);
    nrm.x /= uViewport.x / uViewport.y;
    vec2 off = nrm * (aWidth * 0.5) * aSide / uViewport * 2.0;
    gl_Position = cp;
    gl_Position.xy += off * cp.w;
}
"#;

const LINE_FS: &str = r#"
#version 330 core
in vec4 vColor;
out vec4 frag;
void main() {
    frag = vec4(vColor.rgb * vColor.a, vColor.a);
}
"#;

const BG_VS: &str = r#"
#version 330 core
in vec2 aPos; // ndc
out vec2 vPos;
void main() {
    vPos = aPos;
    gl_Position = vec4(aPos, 0.0, 1.0);
}
"#;

const BG_FS: &str = r#"
#version 330 core
uniform vec4 uTop;
uniform vec4 uBottom;
uniform float uHorizon;
in vec2 vPos;
out vec4 frag;
void main() {
    float t = clamp((vPos.y - uHorizon) * 1.6 + 0.5, 0.0, 1.0);
    vec4 c = mix(uBottom, uTop, t);
    frag = vec4(c.rgb, 1.0);
}
"#;

impl Renderer {
    pub fn new(gl: &gl::Context) -> Result<Renderer, String> {
        unsafe {
            let face_prog = compile_program(
                gl,
                FACE_VS,
                FACE_FS,
                &[("aPos", 0), ("aNormal", 1), ("aColor", 2)],
            )?;
            let line_prog = compile_program(
                gl,
                LINE_VS,
                LINE_FS,
                &[("aPos", 0), ("aOther", 1), ("aSide", 2), ("aColor", 3), ("aWidth", 4)],
            )?;
            let bg_prog =
                compile_program(gl, BG_VS, BG_FS, &[("aPos", 0)])?;

            let (face_vao, face_vbo) = make_vao(gl);
            // face layout: pos3 normal3 color4 = 10 floats
            bind_attrib(gl, face_vao, face_vbo, 0, 3, 10, 0);
            bind_attrib(gl, face_vao, face_vbo, 1, 3, 10, 3);
            bind_attrib(gl, face_vao, face_vbo, 2, 4, 10, 6);

            let (line_vao, line_vbo) = make_vao(gl);
            // line layout: pos3 other3 side1 color4 width1 = 12 floats
            bind_attrib(gl, line_vao, line_vbo, 0, 3, 12, 0);
            bind_attrib(gl, line_vao, line_vbo, 1, 3, 12, 3);
            bind_attrib(gl, line_vao, line_vbo, 2, 1, 12, 6);
            bind_attrib(gl, line_vao, line_vbo, 3, 4, 12, 7);
            bind_attrib(gl, line_vao, line_vbo, 4, 1, 12, 11);

            let (bg_vao, bg_vbo) = make_vao(gl);
            let quad: [f32; 12] = [
                -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0,
            ];
            gl.bind_vertex_array(Some(bg_vao));
            gl.bind_buffer(gl::ARRAY_BUFFER, Some(bg_vbo));
            gl.buffer_data_u8_slice(
                gl::ARRAY_BUFFER,
                to_bytes(&quad),
                gl::STATIC_DRAW,
            );
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, gl::FLOAT, false, 8, 0);
            gl.bind_vertex_array(None);

            let r = Renderer {
                face_prog,
                face_vao,
                face_vbo,
                line_prog,
                line_vao,
                line_vbo,
                bg_prog,
                bg_vao,
                bg_vbo,
                f_vp: gl.get_uniform_location(face_prog, "uVP"),
                f_light: gl.get_uniform_location(face_prog, "uLightDir"),
                f_ambient: gl.get_uniform_location(face_prog, "uAmbient"),
                f_diffuse: gl.get_uniform_location(face_prog, "uDiffuse"),
                f_unlit: gl.get_uniform_location(face_prog, "uUnlit"),
                l_vp: gl.get_uniform_location(line_prog, "uVP"),
                l_viewport: gl.get_uniform_location(line_prog, "uViewport"),
                b_top: gl.get_uniform_location(bg_prog, "uTop"),
                b_bottom: gl.get_uniform_location(bg_prog, "uBottom"),
                b_horizon: gl.get_uniform_location(bg_prog, "uHorizon"),
            };
            Ok(r)
        }
    }

    pub fn draw(
        &self,
        gl: &gl::Context,
        info: &eframe::egui::PaintCallbackInfo,
        vp: &Mat4,
        buffers: &SceneBuffers,
        light_dir: Vec3,
        ppp: f32,
    ) {
        let _ = ppp;
        let vpx = info.viewport_in_pixels();
        let (w, h) = (vpx.width_px.max(1), vpx.height_px.max(1));
        unsafe {
            gl.viewport(vpx.left_px, vpx.from_bottom_px, w, h);
            if buffers.clear_depth {
                gl.clear(gl::DEPTH_BUFFER_BIT);
            }

            // ---- background gradient (no depth) ----
            gl.disable(gl::DEPTH_TEST);
            gl.disable(gl::BLEND);
            gl.use_program(Some(self.bg_prog));
            gl.bind_vertex_array(Some(self.bg_vao));
            gl.uniform_4_f32_slice(self.b_top.as_ref(), &buffers.bg_top);
            gl.uniform_4_f32_slice(self.b_bottom.as_ref(), &buffers.bg_bottom);
            gl.uniform_1_f32(self.b_horizon.as_ref(), buffers.horizon_y);
            gl.draw_arrays(gl::TRIANGLES, 0, 6);

            // ---- depth on ----
            gl.enable(gl::DEPTH_TEST);
            gl.depth_mask(true);
            gl.depth_func(gl::LEQUAL);
            gl.disable(gl::BLEND);

            // ---- shadows (unlit, blended, no depth write) ----
            if !buffers.shadows.is_empty() {
                gl.enable(gl::BLEND);
                gl.blend_func_separate(
                    gl::ONE,
                    gl::ONE_MINUS_SRC_ALPHA,
                    gl::ONE,
                    gl::ONE,
                );
                gl.depth_mask(false);
                self.draw_faces(gl, self.face_vao, self.face_vbo, &buffers.shadows, vp, light_dir, true);
                gl.depth_mask(true);
                gl.disable(gl::BLEND);
            }

            // ---- opaque faces ----
            if !buffers.faces.is_empty() {
                self.draw_faces(gl, self.face_vao, self.face_vbo, &buffers.faces, vp, light_dir, false);
            }

            // ---- opaque lines ----
            if !buffers.lines.is_empty() {
                self.draw_lines(gl, self.line_prog, self.line_vao, self.line_vbo, &buffers.lines, vp, w, h);
            }

            // ---- overlays: blended, depth test on, no depth writes ----
            gl.enable(gl::BLEND);
            gl.blend_func_separate(gl::ONE, gl::ONE_MINUS_SRC_ALPHA, gl::ONE, gl::ONE);
            gl.depth_mask(false);
            if !buffers.overlay_faces.is_empty() {
                self.draw_faces(gl, self.face_vao, self.face_vbo, &buffers.overlay_faces, vp, light_dir, true);
            }
            if !buffers.overlay_lines.is_empty() {
                self.draw_lines(gl, self.line_prog, self.line_vao, self.line_vbo, &buffers.overlay_lines, vp, w, h);
            }

            // restore state for egui
            gl.depth_mask(true);
            gl.disable(gl::DEPTH_TEST);
            gl.disable(gl::BLEND);
            gl.bind_vertex_array(None);
            gl.use_program(None);
        }
    }

    unsafe fn draw_faces(
        &self,
        gl: &gl::Context,
        vao: gl::VertexArray,
        vbo: gl::Buffer,
        data: &[f32],
        vp: &Mat4,
        light_dir: Vec3,
        unlit: bool,
    ) {
        gl.use_program(Some(self.face_prog));
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(gl::ARRAY_BUFFER, Some(vbo));
        gl.buffer_data_u8_slice(gl::ARRAY_BUFFER, to_bytes(data), gl::DYNAMIC_DRAW);
        gl.uniform_matrix_4_f32_slice(self.f_vp.as_ref(), false, &vp.m);
        let ld = light_dir.normalized();
        gl.uniform_3_f32(self.f_light.as_ref(), ld.x, ld.y, ld.z);
        gl.uniform_1_f32(self.f_ambient.as_ref(), 0.55);
        gl.uniform_1_f32(self.f_diffuse.as_ref(), 0.50);
        gl.uniform_1_f32(self.f_unlit.as_ref(), if unlit { 1.0 } else { 0.0 });
        gl.draw_arrays(gl::TRIANGLES, 0, (data.len() / 10) as i32);
    }

    unsafe fn draw_lines(
        &self,
        gl: &gl::Context,
        prog: gl::Program,
        vao: gl::VertexArray,
        vbo: gl::Buffer,
        data: &[f32],
        vp: &Mat4,
        w: i32,
        h: i32,
    ) {
        gl.use_program(Some(prog));
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(gl::ARRAY_BUFFER, Some(vbo));
        gl.buffer_data_u8_slice(gl::ARRAY_BUFFER, to_bytes(data), gl::DYNAMIC_DRAW);
        gl.uniform_matrix_4_f32_slice(self.l_vp.as_ref(), false, &vp.m);
        gl.uniform_2_f32(self.l_viewport.as_ref(), w as f32, h as f32);
        gl.draw_arrays(gl::TRIANGLES, 0, (data.len() / 12) as i32);
    }
}

// ---------------------------------------------------------------------------
// GL helpers
// ---------------------------------------------------------------------------

fn to_bytes(data: &[f32]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 4) }
}

unsafe fn compile_program(
    gl: &gl::Context,
    vs_src: &str,
    fs_src: &str,
    attribs: &[(&str, u32)],
) -> Result<gl::Program, String> {
    let vs = gl.create_shader(gl::VERTEX_SHADER).map_err(|e| e.to_string())?;
    gl.shader_source(vs, vs_src);
    gl.compile_shader(vs);
    if !gl.get_shader_compile_status(vs) {
        return Err(gl.get_shader_info_log(vs));
    }
    let fs = gl.create_shader(gl::FRAGMENT_SHADER).map_err(|e| e.to_string())?;
    gl.shader_source(fs, fs_src);
    gl.compile_shader(fs);
    if !gl.get_shader_compile_status(fs) {
        return Err(gl.get_shader_info_log(fs));
    }
    let prog = gl.create_program().map_err(|e| e.to_string())?;
    gl.attach_shader(prog, vs);
    gl.attach_shader(prog, fs);
    for (name, loc) in attribs {
        gl.bind_attrib_location(prog, *loc, name);
    }
    gl.link_program(prog);
    if !gl.get_program_link_status(prog) {
        return Err(gl.get_program_info_log(prog));
    }
    gl.delete_shader(vs);
    gl.delete_shader(fs);
    Ok(prog)
}

unsafe fn make_vao(gl: &gl::Context) -> (gl::VertexArray, gl::Buffer) {
    let vao = gl.create_vertex_array().unwrap();
    let vbo = gl.create_buffer().unwrap();
    (vao, vbo)
}

/// Bind a float attribute with the given stride (in floats) and offset (in floats).
unsafe fn bind_attrib(
    gl: &gl::Context,
    vao: gl::VertexArray,
    vbo: gl::Buffer,
    index: u32,
    size: i32,
    stride: usize,
    offset: usize,
) {
    gl.bind_vertex_array(Some(vao));
    gl.bind_buffer(gl::ARRAY_BUFFER, Some(vbo));
    gl.enable_vertex_attrib_array(index);
    gl.vertex_attrib_pointer_f32(
        index,
        size,
        gl::FLOAT,
        false,
        (stride * 4) as i32,
        (offset * 4) as i32,
    );
    gl.bind_vertex_array(None);
}

// ---------------------------------------------------------------------------
// Buffer builders (pure, testable)
// ---------------------------------------------------------------------------

/// Append a line segment (world space) to a line buffer.
pub fn push_line(buf: &mut Vec<f32>, a: Vec3, b: Vec3, color: [f32; 4], width: f32) {
    // (position, other-endpoint, side): corners of the screen-space quad
    let corners: [(Vec3, Vec3, f32); 6] = [
        (a, b, -1.0),
        (a, b, 1.0),
        (b, a, 1.0),
        (a, b, -1.0),
        (b, a, 1.0),
        (b, a, -1.0),
    ];
    for (p, other, side) in corners {
        buf.extend_from_slice(&[p.x, p.y, p.z]);
        buf.extend_from_slice(&[other.x, other.y, other.z]);
        buf.push(side);
        buf.extend_from_slice(&color);
        buf.push(width);
    }
}

/// Append a dashed line (world space, dash length in world units).
pub fn push_dashed_line(
    buf: &mut Vec<f32>,
    a: Vec3,
    b: Vec3,
    color: [f32; 4],
    width: f32,
    dash: f32,
    gap: f32,
) {
    let total = a.distance(b);
    let mut t = 0.0f32;
    let dir = b.sub(a);
    let len = dir.length();
    if len < 1e-9 {
        return;
    }
    let dir = dir.scale(1.0 / len);
    while t < total {
        let t2 = (t + dash).min(total);
        let p0 = a.add(dir.scale(t));
        let p1 = a.add(dir.scale(t2));
        push_line(buf, p0, p1, color, width);
        t += dash + gap;
    }
}

/// Append a triangle (pos, normal, color) to a face buffer.
pub fn push_tri(buf: &mut Vec<f32>, p: [Vec3; 3], n: Vec3, color: [f32; 4]) {
    for v in p {
        buf.extend_from_slice(&[v.x, v.y, v.z]);
        buf.extend_from_slice(&[n.x, n.y, n.z]);
        buf.extend_from_slice(&color);
    }
}

/// Project a triangle onto the ground plane along the light direction.
pub fn shadow_tri(p: [Vec3; 3], sun: Vec3) -> Option<[Vec3; 3]> {
    if sun.z.abs() < 0.05 {
        return None; // sun too horizontal
    }
    let proj = |v: Vec3| -> Vec3 {
        let t = v.z / sun.z;
        Vec3::new(v.x - sun.x * t, v.y - sun.y * t, 0.0)
    };
    Some([proj(p[0]), proj(p[1]), proj(p[2])])
}

/// Collect all renderable geometry of a context (recursively through instances).
pub fn collect_context(
    doc: &Document,
    ctx: &Context,
    transform: &Mat4,
    opts: &DrawOpts,
    out: &mut SceneBuffers,
) {
    for f in ctx.faces.iter().flatten() {
        if !doc.tag_visible(f.tag) {
            continue;
        }
        let color = doc
            .materials
            .get(f.material)
            .map(|m| m.rgb())
            .unwrap_or([0.88, 0.87, 0.85]);
        let mut alpha = opts.alpha;
        if !opts.show_faces {
            alpha *= 0.0;
        }
        let c = [color[0], color[1], color[2], alpha];
        let n = ctx.face_normal(f);
        // world-space normal if instance is transformed non-uniformly: approximate
        let n = transform.transform_dir(n).normalized();
        for tri in ctx.face_tris(f) {
            let t3 = [
                transform.transform_point(tri[0]),
                transform.transform_point(tri[1]),
                transform.transform_point(tri[2]),
            ];
            if alpha > 0.0 {
                push_tri(&mut out.faces, t3, n, c);
            }
            if opts.alpha > 0.99 {
                if let Some(s) = shadow_tri(t3, Vec3::new(0.4, -0.5, 1.0)) {
                    push_tri(&mut out.shadows, s, Vec3::Z, [0.0, 0.0, 0.0, 0.16]);
                }
            }
        }
    }
    if opts.show_edges {
        for e in ctx.edges.iter().flatten() {
            if !doc.tag_visible(e.tag) {
                continue;
            }
            let (Some(a), Some(b)) = (ctx.vert(e.a), ctx.vert(e.b)) else {
                continue;
            };
            let a = transform.transform_point(a);
            let b = transform.transform_point(b);
            let mut color = [0.11, 0.11, 0.12, opts.alpha];
            if e.soft {
                color = [0.28, 0.28, 0.30, opts.alpha * 0.8];
            }
            push_line(&mut out.lines, a, b, color, opts.line_width);
        }
    }
    if opts.show_guides {
        for g in ctx.guides.iter().flatten() {
            match g {
                Guide::Line { point, dir } => {
                    let p = transform.transform_point(*point);
                    let d = transform.transform_dir(*dir).normalized();
                    let far = 100_000.0;
                    let c = [0.85, 0.45, 0.10, opts.alpha];
                    push_dashed_line(&mut out.lines, p.sub(d.scale(far)), p.add(d.scale(far)), c, 1.0, 0.5, 0.3);
                }
                Guide::Point { pos } => {
                    let p = transform.transform_point(*pos);
                    let c = [0.85, 0.45, 0.10, opts.alpha];
                    let s = 0.06;
                    push_line(&mut out.lines, p.add(Vec3::new(-s, -s, 0.0)), p.add(Vec3::new(s, s, 0.0)), c, 1.0);
                    push_line(&mut out.lines, p.add(Vec3::new(-s, s, 0.0)), p.add(Vec3::new(s, -s, 0.0)), c, 1.0);
                }
            }
        }
    }
    // instances
    for inst in ctx.instances.iter().flatten() {
        let t = transform.mul_mat(inst.transform());
        match inst {
            Instance::Group { data, .. } => {
                collect_context(doc, data, &t, opts, out);
            }
            Instance::Component { def, .. } => {
                if let Some(d) = doc.def(def) {
                    collect_context(doc, &d.data, &t, opts, out);
                }
            }
        }
    }
}

/// Build the ground grid (optional) and SketchUp-style axes:
/// solid positive directions, dashed negative ones, origin dot.
pub fn push_grid(out: &mut SceneBuffers, cam_dist: f32, show_grid: bool, show_axes: bool) {
    if show_grid {
        // spacing adapts to zoom so the grid stays readable
        let mut spacing = 1.0f32;
        while spacing * 120.0 < cam_dist {
            spacing *= 10.0;
        }
        let extent = spacing * 120.0;
        let mut i = -extent;
        while i <= extent {
            let color = [0.72, 0.72, 0.72, 1.0];
            // x lines (along x)
            push_line(&mut out.lines, Vec3::new(i, -extent, 0.0), Vec3::new(i, extent, 0.0), color, 1.0);
            push_line(&mut out.lines, Vec3::new(-extent, i, 0.0), Vec3::new(extent, i, 0.0), color, 1.0);
            i += spacing;
        }
    }
    if show_axes {
        let e = 100_000.0;
        // SketchUp axis colors: red X (178,0,0), green Y (0,178,0), blue Z (0,0,178)
        let red = [178.0 / 255.0, 0.0, 0.0, 1.0];
        let green = [0.0, 178.0 / 255.0, 0.0, 1.0];
        let blue = [0.0, 0.0, 178.0 / 255.0, 1.0];
        // solid positive directions
        push_line(&mut out.lines, Vec3::ZERO, Vec3::new(e, 0.0, 0.0), red, 1.5);
        push_line(&mut out.lines, Vec3::ZERO, Vec3::new(0.0, e, 0.0), green, 1.5);
        push_line(&mut out.lines, Vec3::ZERO, Vec3::new(0.0, 0.0, e), blue, 1.5);
        // dashed negative directions (like SketchUp)
        push_dashed_line(&mut out.lines, Vec3::new(-e, 0.0, 0.0), Vec3::ZERO, red, 1.0, 3.0, 3.0);
        push_dashed_line(&mut out.lines, Vec3::new(0.0, -e, 0.0), Vec3::ZERO, green, 1.0, 3.0, 3.0);
        push_dashed_line(&mut out.lines, Vec3::new(0.0, 0.0, -e), Vec3::ZERO, blue, 1.0, 3.0, 3.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_line_layout() {
        let mut buf = Vec::new();
        push_line(&mut buf, Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), [0.0, 0.0, 0.0, 1.0], 2.0);
        assert_eq!(buf.len(), 6 * 12); // 6 verts * 12 floats
        // all verts colored
        for k in 0..6 {
            let c = 7 + k * 12;
            assert_eq!(buf[c + 3], 1.0);
        }
    }

    #[test]
    fn test_shadow_tri() {
        let s = shadow_tri(
            [
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 1.0),
                Vec3::new(0.0, 1.0, 1.0),
            ],
            Vec3::new(0.5, -0.5, 1.0),
        );
        assert!(s.is_some());
        let s = s.unwrap();
        assert!(s[0].z.abs() < 1e-6);
        assert!(s[1].z.abs() < 1e-6);
    }

    #[test]
    fn test_dashed_line() {
        let mut buf = Vec::new();
        push_dashed_line(&mut buf, Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), [1.0, 0.0, 0.0, 1.0], 1.0, 0.5, 0.5);
        // 10 / (0.5+0.5) = 10 dashes
        assert_eq!(buf.len() / (6 * 12), 10);
    }
}
