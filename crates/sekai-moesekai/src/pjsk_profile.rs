//! Optional source metadata for the native PJSK PJSK runtime.
//!
//! This independent form supplements `costume-model` without changing its GLB, component
//! document or stored result identity. The contract is `docs/spec/pjsk-profile.md`.

mod fields;
mod materials;
mod read;
mod renderers;

use sekai_convert::model::Prefab;
use sekai_convert::{
    Asset, Content, Context, ConvertError, Converter, Member, Object, ObjectId, ObjectIndex, Value,
};
use sekai_format::number::Number;
use serde::Serialize;

use fields::{Diagnostic, ExternalObject, Field, Fields, Graph, Reference, Source};
use materials::{Material, Materials};
use read::{array, field, flag, malformed, optional_integer, reference, vector};

const UTJ_SCRIPTS: &[&str] = &[
    "ThirdParty.SpringBone/UTJ.SpringManager",
    "ThirdParty.SpringBone/UTJ.SpringBone",
    "ThirdParty.SpringBone/UTJ.SpringBonePivot",
    "ThirdParty.SpringBone/UTJ.SpringSphereCollider",
    "ThirdParty.SpringBone/UTJ.SpringCapsuleCollider",
    "ThirdParty.SpringBone/UTJ.SpringPanelCollider",
];
const HAIR: &str = "Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.SekaiCharacterHair";
const EYE: &str = "Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.SekaiCharacterEye";
const EXTRA_BONE: &str = "Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.ExtraBone";
const CONSTRAINTS: &[&str] = &[
    "AimConstraint",
    "ParentConstraint",
    "PositionConstraint",
    "RotationConstraint",
    "ScaleConstraint",
    "LookAtConstraint",
];

/// The optional `pjsk-profile` asset form, with one `profile` JSON member.
#[derive(Debug, Clone, Copy, Default)]
pub struct PjskProfile;

impl Converter for PjskProfile {
    fn name(&self) -> &'static str {
        "pjsk-profile"
    }
    fn version(&self) -> u32 {
        1
    }
    fn is_root(&self, object: &ObjectIndex, script: Option<&str>, paths: &[String]) -> bool {
        crate::roots::costume_model(object, script, paths)
    }
    fn convert(&self, root: ObjectId, cx: &dyn Context) -> Result<Option<Asset>, ConvertError> {
        let document = document(root, cx)?;
        let bytes = serde_json::to_vec(&document)
            .map_err(|e| malformed(format!("profile cannot be written: {e}")))?;
        Ok(Some(Asset {
            members: vec![Member {
                role: "profile".into(),
                content: Content::File {
                    extension: "json".into(),
                    bytes,
                },
            }],
        }))
    }
}

#[derive(Serialize)]
struct Document {
    format: &'static str,
    version: u32,
    source: Provenance,
    model: Model,
    character: Option<()>,
    nodes: Vec<Node>,
    components: Vec<Component>,
    objects: Vec<ExternalObject>,
    materials: Vec<Material>,
    renderers: Vec<Renderer>,
    attachments: Vec<Attachment>,
    diagnostics: Vec<Diagnostic>,
}
#[derive(Serialize)]
struct Provenance {
    root: Source,
    region: Option<String>,
    version: Option<String>,
    #[serde(rename = "bundleHashes")]
    bundle_hashes: Vec<String>,
}
#[derive(Serialize)]
struct Model {
    form: &'static str,
    root: Source,
}
#[derive(Serialize)]
struct Node {
    index: usize,
    path: String,
    name: String,
    source: Source,
    #[serde(rename = "transformSource")]
    transform_source: Source,
    parent: Option<usize>,
    active: bool,
    local: Local,
}
#[derive(Serialize)]
struct Local {
    position: [Number; 3],
    rotation: [Number; 4],
    scale: [Number; 3],
}
#[derive(Serialize)]
struct Component {
    class: String,
    script: Option<String>,
    node: String,
    #[serde(rename = "nodeIndex")]
    node_index: usize,
    source: Source,
    enabled: bool,
    fields: Fields,
}
#[derive(Serialize)]
struct Renderer {
    node: String,
    #[serde(rename = "nodeIndex")]
    node_index: usize,
    component: usize,
    enabled: bool,
    active: bool,
    layer: Option<i64>,
    materials: Vec<Option<usize>>,
    #[serde(rename = "primitiveSlots")]
    primitive_slots: Vec<Option<usize>>,
    hair: Option<Reference>,
    eye: Option<Reference>,
}
#[derive(Serialize)]
struct Attachment {
    node: String,
    #[serde(rename = "nodeIndex")]
    node_index: usize,
    component: usize,
    data: Field,
}

fn is_listed(object: &Object) -> bool {
    match object.script.as_deref() {
        Some(script) => {
            UTJ_SCRIPTS.contains(&script)
                || script == HAIR
                || script == EYE
                || script == EXTRA_BONE
                || game_script(script, "SekaiSpringBone")
                || game_script(script, "ExtraBone")
                || game_script(script, "CharacterAccessoryTransformController")
        }
        None => CONSTRAINTS.contains(&object.class.as_str()) || matches!(object.class_id, 23 | 137),
    }
}

fn game_script(script: &str, class: &str) -> bool {
    script
        .strip_prefix("Assembly-CSharp/")
        .is_some_and(|qualified| qualified.rsplit('.').next() == Some(class))
}

fn document(root: ObjectId, cx: &dyn Context) -> Result<Document, ConvertError> {
    let prefab = Prefab::read(root, cx)?;
    let (paths, parents) = paths(&prefab);
    let chosen: Vec<_> = prefab
        .nodes()
        .iter()
        .enumerate()
        .flat_map(|(n, node)| {
            node.components()
                .iter()
                .filter(|o| is_listed(o))
                .map(move |o| (n, o))
        })
        .collect();
    let mut graph = Graph::new(&prefab, &paths, &chosen, cx);
    graph.diagnostic(
        "source_context_required",
        "region, version and input bundle hashes require verified publication/manifest context",
        root,
    )?;
    graph.diagnostic("character_profile_required", "character identity, height, lighting and closed-eye names require a separate verified character profile", root)?;
    for node in prefab.nodes() {
        if node
            .components()
            .iter()
            .filter(|object| matches!(object.class_id, 23 | 137))
            .count()
            > 1
        {
            graph.diagnostic(
                "multiple_renderers",
                "the standard GLB carries only the first renderer of a game object",
                node.object(),
            )?;
        }
        for object in node.components() {
            if !is_listed(object) && !matches!(object.class_id, 33 | 95) {
                graph.diagnostic(
                    "unsupported_component",
                    format!(
                        "profile does not interpret {} ({})",
                        object.class,
                        object.script.as_deref().unwrap_or("native")
                    ),
                    object.id,
                )?;
            }
        }
    }
    let nodes = prefab
        .nodes()
        .iter()
        .enumerate()
        .map(|(index, node)| {
            let pose = node.pose();
            let [x, y, z] = pose.translation;
            let [qx, qy, qz, qw] = pose.rotation;
            Ok(Node {
                index,
                path: paths[index].clone(),
                name: node.name().to_owned(),
                source: Source::read(node.object(), cx)?,
                transform_source: Source::read(node.transform(), cx)?,
                parent: parents[index],
                active: node.active(),
                // Prefab::pose is in GLB coordinates; undo that basis exactly once for the sidecar.
                local: Local {
                    position: [-x, y, z].map(Number),
                    rotation: [qx, -qy, -qz, qw].map(Number),
                    scale: pose.scale.map(Number),
                },
            })
        })
        .collect::<Result<_, ConvertError>>()?;
    let mut components = Vec::new();
    let mut renderers = Vec::new();
    let mut attachments = Vec::new();
    let mut materials = Materials::default();
    for (component, &(node_index, object)) in chosen.iter().enumerate() {
        components.push(Component {
            class: object.class.clone(),
            script: object.script.clone(),
            node: paths[node_index].clone(),
            node_index,
            source: Source::read(object.id, cx)?,
            enabled: flag(&object.fields, "m_Enabled")?,
            fields: graph.component_fields(object)?,
        });
        if matches!(object.class_id, 23 | 137) {
            let node = &prefab.nodes()[node_index];
            let mut slots = Vec::new();
            for value in array(&object.fields, "m_Materials")? {
                let pointer = value
                    .as_pptr()
                    .ok_or_else(|| malformed("renderer material slot is not a reference"))?;
                slots.push(
                    cx.resolve(object.id, pointer)?
                        .map(|id| materials.get(id, &mut graph, cx))
                        .transpose()?,
                );
            }
            let script_ref = |script| {
                node.components()
                    .iter()
                    .find(|o| o.script.as_deref() == Some(script))
                    .and_then(|o| graph.components.get(&o.id))
                    .map(|&c| Reference::component(c))
            };
            renderers.push(Renderer {
                node: paths[node_index].clone(),
                node_index,
                component,
                enabled: flag(&object.fields, "m_Enabled")?,
                active: node.active(),
                layer: optional_integer(&cx.object(node.object())?.fields, "m_Layer")?,
                primitive_slots: renderers::primitive_slots(node, object, slots.len(), cx)?,
                materials: slots,
                hair: script_ref(HAIR),
                eye: script_ref(EYE),
            });
        }
        if object
            .script
            .as_deref()
            .is_some_and(|s| game_script(s, "CharacterAccessoryTransformController"))
        {
            let value = field(&object.fields, "_characterAccessoryTransformData")?;
            let data = graph.field(object.id, value)?;
            match cx.resolve(
                object.id,
                reference(&object.fields, "_characterAccessoryTransformData")?,
            )? {
                Some(id) => validate_accessory(&cx.object(id)?.fields)?,
                None => graph.diagnostic(
                    "accessory_transform_data_missing",
                    "accessory controller stores no transform data",
                    object.id,
                )?,
            }
            attachments.push(Attachment {
                node: paths[node_index].clone(),
                node_index,
                component,
                data,
            });
        }
    }
    let (objects, diagnostics) = graph.finish();
    let source = Source::read(root, cx)?;
    Ok(Document {
        format: "pjsk-profile",
        version: 1,
        source: Provenance {
            root: source.clone(),
            region: None,
            version: None,
            bundle_hashes: Vec::new(),
        },
        model: Model {
            form: "costume-model",
            root: source,
        },
        character: None,
        nodes,
        components,
        objects,
        materials: materials.rows,
        renderers,
        attachments,
        diagnostics,
    })
}

fn paths(prefab: &Prefab) -> (Vec<String>, Vec<Option<usize>>) {
    let mut parents = vec![None; prefab.nodes().len()];
    for (parent, node) in prefab.nodes().iter().enumerate() {
        for &child in node.children() {
            parents[child] = Some(parent);
        }
    }
    let mut paths = vec![String::new(); prefab.nodes().len()];
    for (index, node) in prefab.nodes().iter().enumerate() {
        if let Some(parent) = parents[index] {
            paths[index] = if paths[parent].is_empty() {
                node.name().to_owned()
            } else {
                format!("{}/{}", paths[parent], node.name())
            };
        }
    }
    (paths, parents)
}

fn validate_accessory(value: &Value) -> Result<(), ConvertError> {
    let dict = field(value, "_faceIdAccessoryTransformDict")?;
    let keys = array(dict, "m_Keys")?;
    let values = array(dict, "m_Values")?;
    if keys.len() != values.len() {
        return Err(malformed(
            "accessory transform keys and values have different lengths",
        ));
    }
    for (key, value) in keys.iter().zip(values) {
        if key.as_str().is_none() {
            return Err(malformed("accessory transform key is not a string"));
        }
        for name in ["pos", "rot", "scale"] {
            let components = vector(field(value, name)?, ["x", "y", "z"])?;
            if components.iter().any(|v| !v.is_finite()) {
                return Err(malformed(format!("accessory {name} is not finite")));
            }
        }
    }
    Ok(())
}
