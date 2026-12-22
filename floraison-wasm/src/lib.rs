//! WebAssembly bindings of the flower generator.

use floraison_components::{flower, FlowerParams, PetalParams, TubeParams};
use floraison_core::{Frame, Mesh, Vec3};
use floraison_inflorescence::{assemble, InflorescenceParams, LeafParams};
use js_sys::{Float32Array, Uint32Array};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
}

/// Everything that is necessary to generate one model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlantParams {
    /// Flower models in ascending order of age. The last one is fully open.
    pub flowers: Vec<FlowerParams>,
    /// Without it, the output is one flower with no stem.
    #[serde(default)]
    pub inflorescence: Option<InflorescenceParams>,
}

impl PlantParams {
    pub fn generate(&self) -> Result<Mesh, String> {
        let open = self.flowers.last().ok_or("no flower model")?;
        Ok(match &self.inflorescence {
            Some(params) => assemble(params, &self.flowers),
            None => {
                // The same orientation as at the end of a stem.
                let up = Frame::facing(Vec3::ZERO, Vec3::Y).matrix(1.0);
                let mut mesh = Mesh::default();
                mesh.append_transformed(&flower::generate(open), &up);
                mesh
            }
        })
    }
}

/// Generate a mesh from a [`PlantParams`] JSON string.
#[wasm_bindgen]
pub fn generate(params_json: &str) -> Result<MeshData, JsError> {
    let params: PlantParams = serde_json::from_str(params_json)?;
    let mesh = params.generate().map_err(|e| JsError::new(&e))?;
    Ok(MeshData(mesh))
}

/// Default parameters as JSON, with all optional parts present. The UI tests compare their defaults with it.
#[wasm_bindgen]
pub fn default_params() -> String {
    let params = PlantParams {
        flowers: vec![FlowerParams {
            tube: Some(TubeParams::default()),
            ..Default::default()
        }],
        inflorescence: Some(InflorescenceParams {
            leaves: Some(LeafParams::default()),
            bract: Some(PetalParams::default()),
            sub: Some(Box::default()),
            ..Default::default()
        }),
    };
    serde_json::to_string(&params).expect("defaults are serializable")
}

fn to_linear(srgb: Vec3) -> Vec3 {
    let channel = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    Vec3::new(channel(srgb.x), channel(srgb.y), channel(srgb.z))
}

/// Mesh buffers. Each getter copies its buffer once into a JavaScript array.
#[wasm_bindgen]
pub struct MeshData(Mesh);

#[wasm_bindgen]
impl MeshData {
    pub fn positions(&self) -> Float32Array {
        Float32Array::from(bytemuck::cast_slice::<_, f32>(&self.0.positions))
    }

    pub fn normals(&self) -> Float32Array {
        Float32Array::from(bytemuck::cast_slice::<_, f32>(&self.0.normals))
    }

    pub fn uvs(&self) -> Float32Array {
        Float32Array::from(bytemuck::cast_slice::<_, f32>(&self.0.uvs))
    }

    /// Vertex colors, linear. The renderer and glTF expect this. The parameters
    /// and the color blends are in sRGB.
    pub fn colors(&self) -> Float32Array {
        let linear: Vec<Vec3> = self.0.colors.iter().map(|c| to_linear(*c)).collect();
        Float32Array::from(bytemuck::cast_slice::<_, f32>(&linear))
    }

    pub fn indices(&self) -> Uint32Array {
        Uint32Array::from(self.0.indices.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_params_round_trip() {
        let params: PlantParams = serde_json::from_str(&default_params()).unwrap();
        assert!(params.generate().unwrap().triangle_count() > 0);
    }

    #[test]
    fn missing_flower_is_an_error() {
        let params: PlantParams = serde_json::from_str(r#"{"flowers":[]}"#).unwrap();
        assert!(params.generate().is_err());
    }
}
