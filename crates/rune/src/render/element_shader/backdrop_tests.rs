use crate::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use crate::{Color, Cx, El, ElementShader, Env, Runtime, el};

const MULTIPLY_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let src = rune_sample_srgb(in.uv);
    let under = rune_to_srgb(rune_backdrop(in.pos));
    let mixed = (1.0 - under.a) * src.rgb + under.a * src.rgb * under.rgb;
    return rune_from_srgb(vec4<f32>(mixed, src.a));
}
"#;

fn pixel_at(rgba: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * 64 + x) * 4) as usize;
    [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
}

fn assert_near(actual: [u8; 4], expected: [u8; 4], label: &str) {
    for ch in 0..4 {
        assert!(
            actual[ch].abs_diff(expected[ch]) <= 2,
            "{label}: {actual:?} is not {expected:?}"
        );
    }
}

/// A multiplying square over an orange ground whose left half is all it covers, on the frame or
/// inside a group that isolates.
fn view(grouped: &bool, _: &mut Cx<bool>) -> El {
    let ground = el()
        .absolute(0.0, 0.0)
        .size(32.0, 64.0)
        .fill(Color::srgb_u8(255, 128, 0));
    let square = el()
        .absolute(16.0, 16.0)
        .size(32.0, 32.0)
        .fill(Color::srgb_u8(128, 255, 255))
        .shader(ElementShader::new(MULTIPLY_WGSL).backdrop(true));
    let both = el().size(64.0, 64.0).child(ground).child(square);
    let both = if *grouped { both.opacity(0.999) } else { both };
    el().size(64.0, 64.0).child(both)
}

#[test]
fn gpu_backdrop_shader_reads_what_is_under_the_element() {
    let Some(gpu) = Gpu::test_headless() else {
        return;
    };
    for grouped in [false, true] {
        let mut rt = Runtime::new(grouped, view, (64.0, 64.0), Env::new(true, 1.0));
        rt.transparent = true;
        let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
        let target = Offscreen::new(&gpu.device, 64, 64);
        // Twice: the second frame reuses the layer's textures and backdrop.
        for time in [0.0, 1.0] {
            rt.frame(time);
            renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, &mut rt);
            renderer.wait_element_shaders();
        }
        rt.frame(2.0);
        renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, &mut rt);
        let rgba = target.read(&gpu.device);
        let label = format!("grouped {grouped}");
        // 128/255 of the orange's red, all of its green, none of its blue.
        assert_near(pixel_at(&rgba, 24, 32), [128, 128, 0, 255], &label);
        // Over nothing the square shows its own colour.
        assert_near(pixel_at(&rgba, 40, 32), [128, 255, 255, 255], &label);
        // The ground outside the square is untouched.
        assert_near(pixel_at(&rgba, 8, 8), [255, 128, 0, 255], &label);
    }
}
