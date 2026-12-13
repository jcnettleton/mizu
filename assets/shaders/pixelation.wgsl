#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Pixelation {
    block_size: u32,
};

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(2) var<uniform> settings: Pixelation;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<u32>(in.position.xy);
    let block_size = max(settings.block_size, 1u);
    let block_start = pixel / block_size * block_size;

    // Sample the center even when a block is cut short by the window edge.
    let visible_extent = min(vec2<u32>(block_size), textureDimensions(scene) - block_start);
    let sample_pixel = block_start + visible_extent / 2u;
    return textureLoad(scene, vec2<i32>(sample_pixel), 0);
}
