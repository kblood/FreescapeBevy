//! Surfaces of one colour, or a colour at each corner, without light. Bevy's own material can draw them too, but its shader has
//! all of its lighting in it, and a browser on Windows needs many seconds to translate that.

use bevy::asset::embedded_asset;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct FlatMaterial {
    #[uniform(0)]
    pub color: LinearRgba,
}

impl FlatMaterial {
    pub fn new(color: Color) -> Self {
        FlatMaterial { color: color.to_linear() }
    }
}

impl Material for FlatMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://freescape_engine/flat.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Faces show from both sides.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

pub struct FlatPlugin;

impl Plugin for FlatPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "flat.wesl");
        app.add_plugins(MaterialPlugin::<FlatMaterial>::default());
    }
}
