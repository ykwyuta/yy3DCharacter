use crate::{
    mesh::{Mesh, Vec3},
    model::{Result, srgb_to_linear},
};
use serde_json::{Value, json};
use std::io::Write;

pub fn encode(mesh: &Mesh, name: &str) -> Result<Vec<u8>> {
    let mut buffer = Buffer::default();
    let mut primitives = Vec::new();
    let mut materials = Vec::new();
    for surface in mesh
        .surfaces
        .iter()
        .filter(|surface| !surface.triangles.is_empty())
    {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for vertex in &surface.vertices {
            for (i, value) in vertex.position.array().into_iter().enumerate() {
                min[i] = min[i].min(value);
                max[i] = max[i].max(value);
            }
        }
        let positions =
            buffer.vertex_floats(surface.vertices.iter().map(|v| v.position.array()), "VEC3");
        buffer.accessors[positions]["min"] = json!(min);
        buffer.accessors[positions]["max"] = json!(max);
        let normals =
            buffer.vertex_floats(surface.vertices.iter().map(|v| v.normal.array()), "VEC3");
        let joints = buffer.add(
            5123,
            "VEC4",
            surface.vertices.len(),
            Some(34962),
            surface
                .vertices
                .iter()
                .flat_map(|v| v.bind.0)
                .flat_map(u16::to_le_bytes),
        );
        let weights = buffer.vertex_floats(surface.vertices.iter().map(|v| v.bind.1), "VEC4");
        let indices = buffer.add(
            5125,
            "SCALAR",
            surface.triangles.len() * 3,
            Some(34963),
            surface
                .triangles
                .iter()
                .flatten()
                .copied()
                .flat_map(u32::to_le_bytes),
        );
        let mut attributes = json!({"POSITION": positions, "NORMAL": normals, "JOINTS_0": joints, "WEIGHTS_0": weights});
        if surface.vertices.iter().any(|v| v.tone < 1.0) {
            let tones = surface.vertices.iter().map(|v| [srgb_to_linear(v.tone); 3]);
            attributes["COLOR_0"] = json!(buffer.vertex_floats(tones, "VEC3"));
        }
        primitives.push(json!({
            "attributes": attributes,
            "indices": indices, "material": materials.len(),
        }));
        let [r, g, b] = surface.color.linear();
        materials.push(json!({
            "name": surface.name,
            "pbrMetallicRoughness": {"baseColorFactor":[r,g,b,1.0],"metallicFactor":0.0,"roughnessFactor":0.82}
        }));
    }
    let matrices = mesh.joints.iter().flat_map(|joint| {
        let Vec3(x, y, z) = joint.center;
        [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -x, -y, -z, 1.0,
        ]
    });
    let inverse = buffer.add(
        5126,
        "MAT4",
        mesh.joints.len(),
        None,
        matrices.flat_map(f32::to_le_bytes),
    );
    let mut nodes: Vec<_> = mesh
        .joints
        .iter()
        .enumerate()
        .map(|(index, joint)| {
            let parent = joint
                .parent
                .map(|i| mesh.joints[i as usize].center)
                .unwrap_or_default();
            let children: Vec<_> = mesh
                .joints
                .iter()
                .enumerate()
                .filter_map(|(i, child)| (child.parent == Some(index as u16)).then_some(i))
                .collect();
            let mut node =
                json!({"name": joint.name, "translation": (joint.center-parent).array()});
            if !children.is_empty() {
                node["children"] = json!(children);
            }
            node
        })
        .collect();
    let mesh_node = nodes.len();
    nodes.push(json!({"name": name, "mesh": 0, "skin": 0}));
    let root = json!({
        "asset": {"version":"2.0","generator":concat!("yy3DCharacter ", env!("CARGO_PKG_VERSION"))},
        "scene": 0,
        "scenes": [{"name":name,"nodes":[0, mesh_node]}],
        "nodes": nodes,
        "skins": [{"name":"Humanoid","joints":(0..mesh.joints.len()).collect::<Vec<_>>(),"skeleton":0,"inverseBindMatrices":inverse}],
        "meshes": [{"name": name, "primitives": primitives}],
        "materials": materials,
        "buffers": [{"byteLength":buffer.bytes.len()}],
        "bufferViews": buffer.views,
        "accessors": buffer.accessors
    });
    let mut document = serde_json::to_vec(&root)?;
    document.resize(document.len().next_multiple_of(4), b' ');
    buffer
        .bytes
        .resize(buffer.bytes.len().next_multiple_of(4), 0);
    let total = 12 + 8 + document.len() + 8 + buffer.bytes.len();
    let mut file = Vec::with_capacity(total);
    file.write_all(b"glTF")?;
    file.write_all(&2u32.to_le_bytes())?;
    file.write_all(&u32::try_from(total)?.to_le_bytes())?;
    for (kind, data) in [(b"JSON", document), (b"BIN\0", buffer.bytes)] {
        file.write_all(&u32::try_from(data.len())?.to_le_bytes())?;
        file.write_all(kind)?;
        file.write_all(&data)?;
    }
    Ok(file)
}

#[derive(Default)]
struct Buffer {
    bytes: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Buffer {
    fn vertex_floats<const N: usize>(
        &mut self,
        values: impl ExactSizeIterator<Item = [f32; N]>,
        kind: &str,
    ) -> usize {
        self.add(
            5126,
            kind,
            values.len(),
            Some(34962),
            values.flatten().flat_map(f32::to_le_bytes),
        )
    }

    fn add(
        &mut self,
        component: u32,
        kind: &str,
        count: usize,
        target: Option<u32>,
        bytes: impl Iterator<Item = u8>,
    ) -> usize {
        let offset = self.bytes.len().next_multiple_of(4);
        self.bytes.resize(offset, 0);
        self.bytes.extend(bytes);
        let mut view = json!({"buffer":0,"byteOffset":offset,"byteLength":self.bytes.len()-offset});
        if let Some(target) = target {
            view["target"] = json!(target);
        }
        self.accessors.push(json!({"bufferView":self.views.len(),"componentType":component,"count":count,"type":kind}));
        self.views.push(view);
        self.accessors.len() - 1
    }
}
