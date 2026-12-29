//! Core scene types and Wavefront OBJ import/export.
//!
//! This is the Rust port of `native/zmodeler_core.cpp`. Behaviour is kept
//! identical to the C++ version: same error strings, same group handling,
//! same negative-index support and the same fan triangulation.

use std::fmt;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Uv {
    pub u: f32,
    pub v: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Face {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub name: String,
    pub positions: Vec<Vec3>,
    pub uvs: Vec<Uv>,
    pub faces: Vec<Face>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub meshes: Vec<Mesh>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObjError {
    Io(String),
    Parse(&'static str),
}

impl fmt::Display for ObjError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ObjError::Io(message) => write!(f, "{message}"),
            ObjError::Parse(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for ObjError {}

/// Demo cube used by the viewport when no file has been loaded yet.
pub fn demo_scene() -> Scene {
    let mut mesh = Mesh {
        name: "DemoCube".to_string(),
        ..Mesh::default()
    };
    mesh.positions = vec![
        Vec3 {
            x: -1.0,
            y: -1.0,
            z: -1.0,
        },
        Vec3 {
            x: 1.0,
            y: -1.0,
            z: -1.0,
        },
        Vec3 {
            x: 1.0,
            y: 1.0,
            z: -1.0,
        },
        Vec3 {
            x: -1.0,
            y: 1.0,
            z: -1.0,
        },
        Vec3 {
            x: -1.0,
            y: -1.0,
            z: 1.0,
        },
        Vec3 {
            x: 1.0,
            y: -1.0,
            z: 1.0,
        },
        Vec3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
        Vec3 {
            x: -1.0,
            y: 1.0,
            z: 1.0,
        },
    ];
    mesh.faces = vec![
        Face { a: 0, b: 1, c: 2 },
        Face { a: 0, b: 2, c: 3 },
        Face { a: 4, b: 6, c: 5 },
        Face { a: 4, b: 7, c: 6 },
        Face { a: 0, b: 4, c: 5 },
        Face { a: 0, b: 5, c: 1 },
        Face { a: 3, b: 2, c: 6 },
        Face { a: 3, b: 6, c: 7 },
        Face { a: 0, b: 3, c: 7 },
        Face { a: 0, b: 7, c: 4 },
        Face { a: 1, b: 5, c: 6 },
        Face { a: 1, b: 6, c: 2 },
    ];
    Scene { meshes: vec![mesh] }
}

fn parse_index(token: &str, vertex_count: usize) -> Result<u32, ObjError> {
    let raw = token.split('/').next().unwrap_or("");
    let value: i64 = raw
        .parse()
        .map_err(|_| ObjError::Parse("Invalid OBJ face"))?;
    if value == 0 {
        return Err(ObjError::Parse("Invalid OBJ face"));
    }
    let index = if value > 0 {
        value - 1
    } else {
        vertex_count as i64 + value
    };
    if index < 0 || index as usize >= vertex_count {
        return Err(ObjError::Parse("Invalid OBJ face"));
    }
    Ok(index as u32)
}

/// Parse OBJ text. `default_name` is used for the first mesh when the file
/// has no `o`/`g` group name.
pub fn import_obj_str(text: &str, default_name: &str) -> Result<Scene, ObjError> {
    let mut scene = Scene::default();
    let mut mesh = Mesh {
        name: default_name.to_string(),
        ..Mesh::default()
    };

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(2, char::is_whitespace);
        let tag = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("").trim();

        match tag {
            "o" | "g" => {
                if !rest.is_empty() && (!mesh.positions.is_empty() || !mesh.faces.is_empty()) {
                    scene.meshes.push(std::mem::take(&mut mesh));
                }
                if !rest.is_empty() {
                    mesh.name = rest.to_string();
                }
            }
            "v" => {
                let mut it = rest.split_whitespace();
                let x = it.next().and_then(|v| v.parse::<f32>().ok());
                let y = it.next().and_then(|v| v.parse::<f32>().ok());
                let z = it.next().and_then(|v| v.parse::<f32>().ok());
                match (x, y, z) {
                    (Some(x), Some(y), Some(z)) => mesh.positions.push(Vec3 { x, y, z }),
                    _ => return Err(ObjError::Parse("Invalid vertex")),
                }
            }
            "vt" => {
                let mut it = rest.split_whitespace();
                let u = it.next().and_then(|v| v.parse::<f32>().ok());
                let v = it.next().and_then(|v| v.parse::<f32>().ok());
                match (u, v) {
                    (Some(u), Some(v)) => mesh.uvs.push(Uv { u, v }),
                    _ => return Err(ObjError::Parse("Invalid UV")),
                }
            }
            "f" => {
                let tokens: Vec<&str> = rest.split_whitespace().collect();
                if tokens.len() < 3 {
                    return Err(ObjError::Parse("Face needs at least three vertices"));
                }
                let first = parse_index(tokens[0], mesh.positions.len())?;
                for pair in tokens.windows(2).skip(1) {
                    let b = parse_index(pair[0], mesh.positions.len())?;
                    let c = parse_index(pair[1], mesh.positions.len())?;
                    mesh.faces.push(Face { a: first, b, c });
                }
            }
            _ => {}
        }
    }

    if !mesh.positions.is_empty() || !mesh.faces.is_empty() {
        scene.meshes.push(mesh);
    }
    if scene.meshes.is_empty() {
        return Err(ObjError::Parse("OBJ contains no mesh data"));
    }
    for mesh in &scene.meshes {
        let count = mesh.positions.len() as u32;
        for face in &mesh.faces {
            if face.a >= count || face.b >= count || face.c >= count {
                return Err(ObjError::Parse("Face index exceeds mesh vertex count"));
            }
        }
    }
    Ok(scene)
}

pub fn import_obj(path: &str) -> Result<Scene, ObjError> {
    let text = fs::read_to_string(path).map_err(|_| ObjError::Io("Cannot open OBJ".to_string()))?;
    let name = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("mesh")
        .to_string();
    import_obj_str(&text, &name)
}

/// Serialize a scene as Wavefront OBJ text.
pub fn export_obj_str(scene: &Scene) -> String {
    let mut out = String::new();
    let mut base: u32 = 1;
    for mesh in &scene.meshes {
        let name = if mesh.name.is_empty() {
            "mesh"
        } else {
            &mesh.name
        };
        out.push_str(&format!("o {name}\n"));
        for v in &mesh.positions {
            out.push_str(&format!("v {} {} {}\n", v.x, v.y, v.z));
        }
        for uv in &mesh.uvs {
            out.push_str(&format!("vt {} {}\n", uv.u, uv.v));
        }
        for f in &mesh.faces {
            out.push_str(&format!("f {} {} {}\n", f.a + base, f.b + base, f.c + base));
        }
        base += mesh.positions.len() as u32;
    }
    out
}

pub fn export_obj(path: &str, scene: &Scene) -> Result<(), ObjError> {
    fs::write(path, export_obj_str(scene))
        .map_err(|_| ObjError::Io("Failed while writing OBJ".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_scene_is_a_closed_cube() {
        let scene = demo_scene();
        assert_eq!(scene.meshes.len(), 1);
        let mesh = &scene.meshes[0];
        assert_eq!(mesh.name, "DemoCube");
        assert_eq!(mesh.positions.len(), 8);
        assert_eq!(mesh.faces.len(), 12);
        for face in &mesh.faces {
            assert!(face.a < 8 && face.b < 8 && face.c < 8);
        }
    }

    #[test]
    fn demo_scene_roundtrips_through_obj() {
        let scene = demo_scene();
        let text = export_obj_str(&scene);
        let parsed = import_obj_str(&text, "fallback").expect("roundtrip parse");
        assert_eq!(parsed, scene);
    }

    #[test]
    fn parses_groups_and_triangulates_quads() {
        let obj = "\
o First
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 0
vt 0 0
vt 1 0
f 1 2 3 4
g Second
v 2 2 2
v 3 2 2
v 3 3 2
f 1/1 2/1 3/1
";
        let scene = import_obj_str(obj, "fallback").unwrap();
        assert_eq!(scene.meshes.len(), 2);
        assert_eq!(scene.meshes[0].name, "First");
        assert_eq!(scene.meshes[0].faces.len(), 2);
        assert_eq!(scene.meshes[0].uvs.len(), 2);
        assert_eq!(scene.meshes[0].faces[1], Face { a: 0, b: 2, c: 3 });
        assert_eq!(scene.meshes[1].name, "Second");
        assert_eq!(scene.meshes[1].positions.len(), 3);
        assert_eq!(scene.meshes[1].faces, vec![Face { a: 0, b: 1, c: 2 }]);
    }

    #[test]
    fn supports_negative_indices() {
        let obj = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\n";
        let scene = import_obj_str(obj, "neg").unwrap();
        assert_eq!(scene.meshes[0].faces, vec![Face { a: 0, b: 1, c: 2 }]);
    }

    #[test]
    fn rejects_broken_input() {
        assert_eq!(
            import_obj_str("v 1 2\n", "x").unwrap_err(),
            ObjError::Parse("Invalid vertex")
        );
        assert_eq!(
            import_obj_str("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2\n", "x").unwrap_err(),
            ObjError::Parse("Face needs at least three vertices")
        );
        assert_eq!(
            import_obj_str("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 9\n", "x").unwrap_err(),
            ObjError::Parse("Invalid OBJ face")
        );
        assert_eq!(
            import_obj_str("# nothing here\n", "x").unwrap_err(),
            ObjError::Parse("OBJ contains no mesh data")
        );
        assert_eq!(
            import_obj_str("v 0 0 0\nv 1 0 0\nf 0 1 2\n", "x").unwrap_err(),
            ObjError::Parse("Invalid OBJ face")
        );
    }

    #[test]
    fn exports_multiple_meshes_with_running_base() {
        let scene = Scene {
            meshes: vec![
                Mesh {
                    name: "A".into(),
                    positions: vec![Vec3::default(); 3],
                    uvs: vec![Uv::default()],
                    faces: vec![Face { a: 0, b: 1, c: 2 }],
                },
                Mesh {
                    name: "B".into(),
                    positions: vec![Vec3::default(); 4],
                    uvs: vec![],
                    faces: vec![Face { a: 0, b: 1, c: 2 }],
                },
            ],
        };
        let text = export_obj_str(&scene);
        assert!(text.contains("o A\n"));
        assert!(text.contains("o B\n"));
        assert!(text.contains("f 1 2 3\n"));
        assert!(text.contains("f 4 5 6\n"));
    }

    #[test]
    fn file_roundtrip_uses_stem_as_mesh_name() {
        let dir = std::env::temp_dir();
        let path = dir.join("zmodeler_rs_roundtrip.obj");
        let path_str = path.to_str().unwrap();
        export_obj(path_str, &demo_scene()).unwrap();
        let scene = import_obj(path_str).unwrap();
        assert_eq!(scene.meshes.len(), 1);
        // The exported group name wins over the file stem.
        assert_eq!(scene.meshes[0].name, "DemoCube");
        assert_eq!(scene.meshes[0].faces.len(), 12);

        // A group-less file falls back to the file stem.
        fs::write(path_str, "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n").unwrap();
        let scene = import_obj(path_str).unwrap();
        assert_eq!(scene.meshes[0].name, "zmodeler_rs_roundtrip");
        let _ = fs::remove_file(&path);
        assert_eq!(
            import_obj("/nonexistent/zmodeler.obj").unwrap_err(),
            ObjError::Io("Cannot open OBJ".to_string())
        );
    }
}
