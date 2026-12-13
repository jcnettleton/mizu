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

    // Average across the block to reduce abrupt color changes as edges move through it.
    let visible_extent = min(vec2<u32>(block_size), textureDimensions(scene) - block_start);
    let sample_count = min(visible_extent, vec2<u32>(4u));
    var color = vec4<f32>(0.0);
    for (var y = 0u; y < sample_count.y; y++) {
        for (var x = 0u; x < sample_count.x; x++) {
            // Sample the center of each subdivision, including in partial blocks at the window edge.
            let offset = (2u * vec2<u32>(x, y) + 1u) * visible_extent / (2u * sample_count);
            color += textureLoad(scene, vec2<i32>(block_start + offset), 0);
        }
    }
    return color / f32(sample_count.x * sample_count.y);
}
