use bevy::{
    core_pipeline::{
        core_2d::graph::{Core2d, Node2d},
        fullscreen_material::FullscreenMaterial,
    },
    prelude::*,
    render::{
        extract_component::ExtractComponent,
        render_graph::{InternedRenderLabel, InternedRenderSubGraph, RenderLabel, RenderSubGraph},
        render_resource::ShaderType,
    },
    shader::ShaderRef,
};

#[derive(Component, ExtractComponent, Clone, Copy, PartialEq, Eq, ShaderType)]
pub struct Pixelation {
    pub block_size: u32,
}

impl Default for Pixelation {
    fn default() -> Self {
        Self { block_size: 4 }
    }
}

impl FullscreenMaterial for Pixelation {
    fn fragment_shader() -> ShaderRef {
        "shaders/pixelation.wgsl".into()
    }

    fn sub_graph() -> Option<InternedRenderSubGraph> {
        Some(Core2d.intern())
    }

    fn node_edges() -> Vec<InternedRenderLabel> {
        vec![
            Node2d::Tonemapping.intern(),
            Self::node_label().intern(),
            Node2d::EndMainPassPostProcessing.intern(),
        ]
    }
}
