//! Native profile metadata on synthetic Unity objects, without game data.

#![cfg(feature = "pjsk-profile")]

use sekai_convert::{
    Chunk, Content, Context, ConvertError, Converter, Object, ObjectId, PPtr, Value,
};
use sekai_moesekai::pjsk_profile::PjskProfile;
use serde_json::{Value as Json, json};

struct Bundle(Vec<Object>);

impl Context for Bundle {
    fn object(&self, id: ObjectId) -> Result<Object, ConvertError> {
        self.0
            .iter()
            .find(|o| o.id == id)
            .cloned()
            .ok_or_else(|| ConvertError::new("missing_object", "synthetic object absent"))
    }
    fn resolve(&self, _: ObjectId, pointer: PPtr) -> Result<Option<ObjectId>, ConvertError> {
        if pointer.path_id == 0 {
            return Ok(None);
        }
        self.object(id(pointer.path_id)).map(|o| Some(o.id))
    }
    fn resource(&self, _: ObjectId, name: &str, _: u64, _: u64) -> Result<Chunk<'_>, ConvertError> {
        Err(ConvertError::new("missing_resource", name))
    }
    fn container(&self, _: ObjectId) -> Result<Vec<(String, ObjectId)>, ConvertError> {
        Ok(Vec::new())
    }
    fn file_name(&self, _: ObjectId) -> Result<&str, ConvertError> {
        Ok("CAB-synthetic")
    }
}

fn id(path_id: i64) -> ObjectId {
    ObjectId {
        bundle: 0,
        file: 0,
        path_id,
    }
}
fn s(fields: Vec<(&str, Value)>) -> Value {
    Value::Struct(fields.into_iter().map(|(n, v)| (n.into(), v)).collect())
}
fn text(value: &str) -> Value {
    Value::String(value.into())
}
fn f(value: f32) -> Value {
    Value::Float(value.into())
}
fn i(value: i64) -> Value {
    Value::Int(value)
}
fn a(values: Vec<Value>) -> Value {
    Value::Array(values)
}
fn r(path_id: i64) -> Value {
    Value::PPtr(PPtr {
        file_id: 0,
        path_id,
    })
}
fn xyz(x: f32, y: f32, z: f32) -> Value {
    s(vec![("x", f(x)), ("y", f(y)), ("z", f(z))])
}
fn rgba(x: f32, y: f32, z: f32, w: f32) -> Value {
    s(vec![("r", f(x)), ("g", f(y)), ("b", f(z)), ("a", f(w))])
}
fn obj(path_id: i64, class_id: i32, class: &str, script: Option<&str>, fields: Value) -> Object {
    Object {
        id: id(path_id),
        class_id,
        class: class.into(),
        script: script.map(str::to_owned),
        fields,
    }
}
fn go(path_id: i64, name: &str, components: &[i64], active: bool) -> Object {
    obj(
        path_id,
        1,
        "GameObject",
        None,
        s(vec![
            ("m_Name", text(name)),
            ("m_IsActive", Value::Bool(active)),
            ("m_Layer", i(7)),
            (
                "m_Component",
                a(components
                    .iter()
                    .map(|&c| s(vec![("component", r(c))]))
                    .collect()),
            ),
        ]),
    )
}
fn transform(path_id: i64, owner: i64, children: &[i64]) -> Object {
    obj(
        path_id,
        4,
        "Transform",
        None,
        s(vec![
            ("m_GameObject", r(owner)),
            ("m_LocalPosition", xyz(1., 2., 3.)),
            (
                "m_LocalRotation",
                s(vec![
                    ("x", f(0.)),
                    ("y", f(0.6)),
                    ("z", f(0.)),
                    ("w", f(0.8)),
                ]),
            ),
            ("m_LocalScale", xyz(1., 1., 1.)),
            ("m_Children", a(children.iter().map(|&c| r(c)).collect())),
        ]),
    )
}
fn component(
    path_id: i64,
    owner: i64,
    class_id: i32,
    class: &str,
    script: Option<&str>,
    mut fields: Vec<(&str, Value)>,
) -> Object {
    let mut engine = vec![("m_GameObject", r(owner)), ("m_Enabled", i(1))];
    if script.is_some() {
        engine.extend([("m_Script", r(0)), ("m_Name", text(""))]);
    }
    engine.append(&mut fields);
    obj(path_id, class_id, class, script, s(engine))
}
fn behaviour(path_id: i64, owner: i64, script: &str, fields: Vec<(&str, Value)>) -> Object {
    component(path_id, owner, 114, "MonoBehaviour", Some(script), fields)
}
fn state_value(name: &str, val: f32) -> Value {
    s(vec![("name", text(name)), ("val", f(val))])
}
fn tag_map(values: &[(&str, &str)]) -> Value {
    s(vec![(
        "tags",
        Value::Map(values.iter().map(|&(k, v)| (text(k), text(v))).collect()),
    )])
}
fn property(name: &str, kind: i64, values: [f32; 4]) -> Value {
    s(vec![
        ("m_Name", text(name)),
        ("m_Type", i(kind)),
        ("m_DefValue[0]", f(values[0])),
        ("m_DefValue[1]", f(values[1])),
        ("m_DefValue[2]", f(values[2])),
        ("m_DefValue[3]", f(values[3])),
        (
            "m_DefTexture",
            s(vec![("m_DefaultName", text("white")), ("m_TexDim", i(2))]),
        ),
    ])
}
fn shader() -> Object {
    let blend = s([
        "colMask",
        "srcBlend",
        "destBlend",
        "srcBlendAlpha",
        "destBlendAlpha",
        "blendOp",
        "blendOpAlpha",
    ]
    .into_iter()
    .map(|n| (n, state_value("<noninit>", 1.)))
    .collect());
    let state = s(vec![
        ("m_Name", text("Outline")),
        ("m_Tags", tag_map(&[("LightMode", "SRPDefaultUnlit")])),
        ("culling", state_value("_Cull", 2.)),
        ("zTest", state_value("<noninit>", 4.)),
        ("zWrite", state_value("<noninit>", 1.)),
        ("rtBlend0", blend),
        ("stencilRef", state_value("_StencilRef", 1.)),
        ("stencilOp", s(vec![("pass", state_value("<noninit>", 2.))])),
    ]);
    obj(
        301,
        48,
        "Shader",
        None,
        s(vec![(
            "m_ParsedForm",
            s(vec![
                ("m_Name", text("Synthetic/Toon")),
                (
                    "m_PropInfo",
                    s(vec![(
                        "m_Props",
                        a(vec![
                            property("_SkinColor", 0, [0.2, 0.3, 0.4, 1.]),
                            property("_HeadOffset", 1, [0.1, 0.2, 0.3, 0.4]),
                            property("_Cutoff", 2, [0.25, 0., 0., 0.]),
                            property("_Width", 3, [0.5, 0., 0., 0.]),
                            property("_MainTex", 4, [0.; 4]),
                            property("_StencilRef", 5, [2., 0., 0., 0.]),
                        ]),
                    )]),
                ),
                (
                    "m_SubShaders",
                    a(vec![s(vec![
                        ("m_Tags", tag_map(&[("Queue", "Geometry")])),
                        ("m_Passes", a(vec![s(vec![("m_State", state)])])),
                    ])]),
                ),
            ]),
        )]),
    )
}
fn material() -> Object {
    obj(
        302,
        21,
        "Material",
        None,
        s(vec![
            ("m_Name", text("SyntheticMat")),
            ("m_Shader", r(301)),
            ("m_CustomRenderQueue", i(2450)),
            ("m_ColorSpace", i(0)),
            ("m_ValidKeywords", a(vec![text("FACE_SDF")])),
            ("m_InvalidKeywords", a(vec![text("OLD")])),
            ("disabledShaderPasses", a(vec![text("Outline")])),
            (
                "m_SavedProperties",
                s(vec![
                    ("m_Floats", Value::Map(vec![(text("_Cutoff"), f(0.75))])),
                    ("m_Ints", Value::Map(vec![(text("_StencilRef"), i(4))])),
                    (
                        "m_Colors",
                        Value::Map(vec![(text("_SkinColor"), rgba(0.6, 0.7, 0.8, 1.))]),
                    ),
                    (
                        "m_TexEnvs",
                        Value::Map(vec![(
                            text("_MainTex"),
                            s(vec![
                                ("m_Texture", r(303)),
                                ("m_Scale", s(vec![("x", f(2.)), ("y", f(3.))])),
                                ("m_Offset", s(vec![("x", f(0.25)), ("y", f(0.5))])),
                            ]),
                        )]),
                    ),
                ]),
            ),
        ]),
    )
}
fn accessory_data() -> Object {
    let pose = |x| {
        s(vec![
            ("pos", xyz(x, 2., 3.)),
            ("rot", xyz(10., 20., 30.)),
            ("scale", xyz(-1., 2., 3.)),
        ])
    };
    obj(
        201,
        114,
        "MonoBehaviour",
        Some("Assembly-CSharp/Sekai.CharacterAccessoryTransformData"),
        s(vec![
            ("m_GameObject", r(0)),
            ("m_Enabled", i(1)),
            ("m_Script", r(0)),
            ("m_Name", text("SyntheticOffsets")),
            (
                "_faceIdAccessoryTransformDict",
                s(vec![
                    ("m_Keys", a(vec![text("char/hair-a"), text("char/hair-b")])),
                    ("m_Values", a(vec![pose(1.), pose(4.)])),
                ]),
            ),
            ("linkedData", r(202)),
        ]),
    )
}
fn part() -> Bundle {
    Bundle(vec![
        go(1, "body", &[2, 10, 11, 12, 13, 14, 15], true),
        transform(2, 1, &[4, 6, 8]),
        behaviour(
            10,
            1,
            "ThirdParty.SpringBone/UTJ.SpringManager",
            vec![("springBones", a(vec![r(19), r(19)]))],
        ),
        behaviour(
            11,
            1,
            "ThirdParty.SpringBone/UTJ.SpringPanelCollider",
            vec![
                ("width", f(0.25)),
                ("height", f(0.5)),
                ("linkedRenderer", r(16)),
            ],
        ),
        behaviour(
            12,
            1,
            "Assembly-CSharp/Sekai.ExtraBone",
            vec![
                ("referenceBone", r(6)),
                ("rotationOrder", i(4)),
                ("coefficient", f(0.5)),
                ("defaultEulerAngles", xyz(1., 2., 3.)),
                ("axisX", Value::Bool(true)),
            ],
        ),
        component(
            13,
            1,
            2014,
            "ScaleConstraint",
            None,
            vec![
                ("m_ScaleAtRest", xyz(1., 2., 3.)),
                (
                    "m_Sources",
                    a(vec![s(vec![
                        ("sourceTransform", r(4)),
                        ("weight", f(0.75)),
                    ])]),
                ),
            ],
        ),
        component(
            14,
            1,
            2013,
            "LookAtConstraint",
            None,
            vec![
                ("m_WorldUpObject", r(6)),
                ("m_UseUpObject", Value::Bool(true)),
            ],
        ),
        behaviour(
            15,
            1,
            "Assembly-CSharp/Sekai.CharacterAccessoryTransformController",
            vec![("_characterAccessoryTransformData", r(201))],
        ),
        go(3, "Mesh", &[4, 16, 17, 18, 19], false),
        transform(4, 3, &[]),
        component(
            16,
            3,
            137,
            "SkinnedMeshRenderer",
            None,
            vec![
                ("m_Mesh", r(0)),
                ("m_Materials", a(vec![r(302), r(302), r(0)])),
                ("m_Bones", a(vec![r(6), r(8)])),
                ("m_RootBone", r(6)),
                ("m_SortingOrder", i(8)),
                ("m_RenderingLayerMask", Value::UInt(4)),
                ("m_BlendShapeWeights", a(vec![f(25.), f(50.)])),
                (
                    "m_AABB",
                    s(vec![
                        ("m_Center", xyz(1., 2., 3.)),
                        ("m_Extent", xyz(0.1, 0.2, 0.3)),
                    ]),
                ),
            ],
        ),
        behaviour(
            17,
            3,
            "Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.SekaiCharacterHair",
            vec![("headTransform", r(6)), ("offset", xyz(0.1, 0.2, 0.3))],
        ),
        behaviour(
            18,
            3,
            "Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.SekaiCharacterEye",
            vec![],
        ),
        behaviour(
            19,
            3,
            "Assembly-CSharp/Sekai.SekaiSpringBone",
            vec![
                ("pivotNode", r(6)),
                ("panelColliders", a(vec![r(11), r(11), r(20)])),
                ("lengthLimitTargets", a(vec![r(4), r(8)])),
            ],
        ),
        go(5, "Head", &[6], true),
        transform(6, 5, &[]),
        go(7, "Mesh", &[8, 20], true),
        transform(8, 7, &[]),
        behaviour(
            20,
            7,
            "ThirdParty.SpringBone/UTJ.SpringPanelCollider",
            vec![
                ("linkedRenderer", r(16)),
                ("width", f(1.)),
                ("height", f(2.)),
            ],
        ),
        accessory_data(),
        obj(
            202,
            114,
            "MonoBehaviour",
            Some("Synthetic/Data"),
            s(vec![
                ("m_GameObject", r(0)),
                ("m_Name", text("Linked")),
                ("peer", r(201)),
                ("spring", r(19)),
            ]),
        ),
        shader(),
        material(),
        obj(
            303,
            28,
            "Texture2D",
            None,
            s(vec![
                ("m_Name", text("SyntheticTexture")),
                ("m_ColorSpace", i(1)),
            ]),
        ),
    ])
}
fn field_mut<'a>(value: &'a mut Value, name: &str) -> &'a mut Value {
    let Value::Struct(fields) = value else {
        panic!("structure")
    };
    &mut fields.iter_mut().find(|(n, _)| n == name).expect("field").1
}
fn obj_mut(bundle: &mut Bundle, path_id: i64) -> &mut Value {
    &mut bundle
        .0
        .iter_mut()
        .find(|o| o.id.path_id == path_id)
        .expect("object")
        .fields
}
fn bytes(bundle: &Bundle) -> Result<Vec<u8>, ConvertError> {
    let asset = PjskProfile
        .convert(id(1), bundle)?
        .expect("profile asset is emitted");
    assert_eq!(asset.members.len(), 1);
    assert_eq!(asset.members[0].role, "profile");
    match &asset.members[0].content {
        Content::File { extension, bytes } => {
            assert_eq!(extension, "json");
            Ok(bytes.clone())
        }
        _ => panic!("profile is JSON"),
    }
}
fn profile(bundle: &Bundle) -> Result<Json, ConvertError> {
    Ok(serde_json::from_slice(&bytes(bundle)?).expect("valid profile JSON"))
}

#[test]
fn urp_extra_bone_keeps_original_identity_fields_and_references() {
    let mut bundle = part();
    let script = "Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.ExtraBone";
    bundle
        .0
        .iter_mut()
        .find(|object| object.id == id(12))
        .unwrap()
        .script = Some(script.into());
    *field_mut(obj_mut(&mut bundle, 12), "m_Enabled") = i(0);
    let doc = profile(&bundle).unwrap();
    let components = doc["components"].as_array().unwrap();
    assert_eq!(components.len(), 11);
    let extra = &components[2];
    assert_eq!(extra["script"], script);
    assert_eq!(extra["source"]["pathId"], "12");
    assert_eq!(extra["nodeIndex"], 0);
    assert_eq!(extra["enabled"], false);
    assert_eq!(
        extra["fields"],
        json!({
            "referenceBone": {"$ref":{"node":"Head","nodeIndex":2}},
            "rotationOrder": 4,
            "coefficient": 0.5,
            "defaultEulerAngles": {"x":1.,"y":2.,"z":3.},
            "axisX": true
        })
    );
    assert!(
        !doc["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|diagnostic| {
                diagnostic["code"] == "unsupported_component"
                    && diagnostic["source"]["pathId"] == "12"
            })
    );
    assert_eq!(
        components[0]["fields"]["springBones"],
        json!([{"$ref":{"component":9}}, {"$ref":{"component":9}}])
    );
}

#[test]
fn unknown_extra_bone_namespaces_remain_unsupported() {
    for script in [
        "Unrelated.Plugin/Sekai.Rendering.ExtraBone",
        "Unity.RenderPipelines.Universal.Runtime/Unrecognized.ExtraBone",
        "Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.UnknownBehaviour",
    ] {
        let mut bundle = part();
        bundle
            .0
            .iter_mut()
            .find(|object| object.id == id(12))
            .unwrap()
            .script = Some(script.into());
        let doc = profile(&bundle).unwrap();
        assert!(
            !doc["components"]
                .as_array()
                .unwrap()
                .iter()
                .any(|component| { component["source"]["pathId"] == "12" })
        );
        assert!(
            doc["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|diagnostic| {
                    diagnostic["code"] == "unsupported_component"
                        && diagnostic["source"]["pathId"] == "12"
                        && diagnostic["message"].as_str().unwrap().contains(script)
                })
        );
    }
}

#[test]
fn new_effect_components_keep_duplicate_references_and_original_order() {
    let doc = profile(&part()).unwrap();
    let components = doc["components"].as_array().unwrap();
    assert_eq!(components.len(), 11);
    assert_eq!(
        components[1]["script"],
        "ThirdParty.SpringBone/UTJ.SpringPanelCollider"
    );
    assert_eq!(components[2]["script"], "Assembly-CSharp/Sekai.ExtraBone");
    assert_eq!(components[3]["class"], "ScaleConstraint");
    assert_eq!(components[4]["class"], "LookAtConstraint");
    assert_eq!(
        components[0]["fields"]["springBones"],
        json!([{"$ref":{"component":9}}, {"$ref":{"component":9}}])
    );
    assert_eq!(
        components[9]["fields"]["panelColliders"],
        json!([{"$ref":{"component":1}}, {"$ref":{"component":1}}, {"$ref":{"component":10}}])
    );
    assert_eq!(
        components[1]["fields"]["linkedRenderer"],
        json!({"$ref":{"component":6}})
    );
    assert_eq!(
        components[2]["fields"]["referenceBone"],
        json!({"$ref":{"node":"Head","nodeIndex":2}})
    );
    assert_eq!(
        components[3]["fields"]["m_Sources"][0]["sourceTransform"],
        json!({"$ref":{"node":"Mesh","nodeIndex":1}})
    );
}

#[test]
fn equal_sibling_paths_retain_distinct_node_identity_and_unity_local_coordinates() {
    let doc = profile(&part()).unwrap();
    assert_eq!(doc["nodes"][1]["path"], "Mesh");
    assert_eq!(doc["nodes"][3]["path"], "Mesh");
    assert_eq!(
        doc["components"][9]["fields"]["lengthLimitTargets"],
        json!([
            {"$ref":{"node":"Mesh","nodeIndex":1}}, {"$ref":{"node":"Mesh","nodeIndex":3}}
        ])
    );
    assert_eq!(doc["nodes"][1]["local"]["position"], json!([1., 2., 3.]));
    assert_eq!(
        doc["nodes"][1]["local"]["rotation"],
        json!([0., 0.6, 0., 0.8])
    );
    assert_eq!(doc["nodes"][1]["parent"], 0);
}

#[test]
fn external_scriptable_data_is_separate_with_source_and_cycle_references() {
    let doc = profile(&part()).unwrap();
    assert_eq!(
        doc["components"][5]["fields"]["_characterAccessoryTransformData"],
        json!({"$ref":{"object":0}})
    );
    assert_eq!(doc["objects"].as_array().unwrap().len(), 2);
    assert_eq!(
        doc["objects"][0]["source"],
        json!({"file":"CAB-synthetic","pathId":"201"})
    );
    assert_eq!(
        doc["objects"][0]["fields"]["linkedData"],
        json!({"$ref":{"object":1}})
    );
    assert_eq!(
        doc["objects"][1]["fields"]["peer"],
        json!({"$ref":{"object":0}})
    );
    assert_eq!(
        doc["objects"][1]["fields"]["spring"],
        json!({"$ref":{"component":9}})
    );
    assert_eq!(
        doc["objects"][0]["fields"]["_faceIdAccessoryTransformDict"]["m_Values"][0]["scale"],
        json!({"x":-1.,"y":2.,"z":3.})
    );
    assert_eq!(doc["attachments"][0]["data"], json!({"$ref":{"object":0}}));
}

#[test]
fn shader_defaults_and_saved_overrides_remain_separate_and_keep_full_vectors() {
    let doc = profile(&part()).unwrap();
    let material = &doc["materials"][0];
    assert_eq!(
        material["defaults"]["floats"],
        json!({"_Cutoff":0.25,"_Width":0.5})
    );
    assert_eq!(material["defaults"]["ints"], json!({"_StencilRef":2}));
    assert_eq!(
        material["defaults"]["colors"],
        json!({"_SkinColor":[0.2,0.3,0.4,1.],"_HeadOffset":[0.1,0.2,0.3,0.4]})
    );
    assert_eq!(
        material["defaults"]["textures"],
        json!({"_MainTex":{"name":"white","dimension":2}})
    );
    assert_eq!(
        material["savedOverrides"]["floats"],
        json!({"_Cutoff":0.75})
    );
    assert_eq!(material["savedOverrides"]["ints"], json!({"_StencilRef":4}));
    assert_eq!(
        material["savedOverrides"]["colors"]["_SkinColor"],
        json!([0.6, 0.7, 0.8, 1.])
    );
    assert_eq!(material["colorSpace"], 0);
    assert_eq!(
        material["savedOverrides"]["textures"]["_MainTex"],
        json!({"source":{"file":"CAB-synthetic","pathId":"303"},"colorSpace":1,"scale":[2.,3.],"offset":[0.25,0.5]})
    );
}

#[test]
fn renderer_visibility_hair_eye_and_material_slots_are_preserved() {
    let mut bundle = part();
    *field_mut(obj_mut(&mut bundle, 16), "m_Enabled") = i(0);
    let doc = profile(&bundle).unwrap();
    let renderer = &doc["renderers"][0];
    assert_eq!(renderer["enabled"], false);
    assert_eq!(renderer["active"], false);
    assert_eq!(renderer["layer"], 7);
    assert_eq!(renderer["materials"], json!([0, 0, null]));
    assert_eq!(renderer["hair"], json!({"$ref":{"component":7}}));
    assert_eq!(renderer["eye"], json!({"$ref":{"component":8}}));
    assert_eq!(doc["components"][6]["fields"]["m_SortingOrder"], 8);
    assert_eq!(
        doc["components"][6]["fields"]["m_RootBone"],
        json!({"$ref":{"node":"Head","nodeIndex":2}})
    );
    assert_eq!(
        doc["components"][7]["fields"]["headTransform"],
        json!({"$ref":{"node":"Head","nodeIndex":2}})
    );
}

#[test]
fn disabled_pass_names_and_original_stencil_state_are_preserved() {
    let doc = profile(&part()).unwrap();
    let material = &doc["materials"][0];
    assert_eq!(material["disabledShaderPasses"], json!(["Outline"]));
    assert_eq!(material["renderQueue"], 2450);
    assert_eq!(
        material["keywords"],
        json!({"valid":["FACE_SDF"],"invalid":["OLD"]})
    );
    assert_eq!(
        material["passes"][0]["renderState"]["culling"],
        json!({"name":"_Cull","val":2.})
    );
    assert_eq!(
        material["passes"][0]["state"]["stencilRef"],
        json!({"name":"_StencilRef","val":1.})
    );
}

#[test]
fn missing_source_context_is_explicit_and_never_guessed_from_prefab_names() {
    let doc = profile(&part()).unwrap();
    assert_eq!(doc["format"], "pjsk-profile");
    assert_eq!(doc["version"], 1);
    assert_eq!(
        doc["source"],
        json!({"root":{"file":"CAB-synthetic","pathId":"1"},"region":null,"version":null,"bundleHashes":[]})
    );
    assert_eq!(doc["character"], Json::Null);
    let codes: Vec<_> = doc["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"source_context_required"));
    assert!(codes.contains(&"character_profile_required"));
}

#[test]
fn malformed_accessory_key_value_lengths_fail_the_asset() {
    let mut bundle = part();
    let dict = field_mut(obj_mut(&mut bundle, 201), "_faceIdAccessoryTransformDict");
    *field_mut(dict, "m_Keys") = a(vec![text("only-one")]);
    assert_eq!(profile(&bundle).unwrap_err().code, "malformed");
}

#[test]
fn an_external_scene_component_is_not_misrepresented_as_scriptable_data() {
    let mut bundle = part();
    bundle
        .0
        .push(behaviour(400, 401, "Synthetic/LiveComponent", vec![]));
    bundle.0.push(go(401, "Outside", &[], true));
    *field_mut(obj_mut(&mut bundle, 15), "_characterAccessoryTransformData") = r(400);
    assert_eq!(profile(&bundle).unwrap_err().code, "unsupported");
}

#[test]
fn missing_shader_is_a_named_asset_error() {
    let mut bundle = part();
    *field_mut(obj_mut(&mut bundle, 302), "m_Shader") = r(0);
    assert_eq!(profile(&bundle).unwrap_err().code, "malformed");
}

#[test]
fn missing_external_data_and_component_bytes_are_reported() {
    let mut bundle = part();
    *field_mut(obj_mut(&mut bundle, 15), "_characterAccessoryTransformData") = r(999);
    assert_eq!(profile(&bundle).unwrap_err().code, "missing_object");
    let mut bundle = part();
    let Value::Struct(fields) = obj_mut(&mut bundle, 12) else {
        panic!("structure")
    };
    fields.push(("unsupportedBytes".into(), Value::Bytes(vec![1, 2, 3])));
    assert_eq!(profile(&bundle).unwrap_err().code, "unsupported");
}

#[test]
fn unsupported_shader_property_types_and_fractional_int_defaults_fail() {
    let mut bundle = part();
    let form = field_mut(obj_mut(&mut bundle, 301), "m_ParsedForm");
    let props = field_mut(field_mut(form, "m_PropInfo"), "m_Props");
    let Value::Array(properties) = props else {
        panic!("properties")
    };
    *field_mut(&mut properties[0], "m_Type") = i(99);
    assert_eq!(profile(&bundle).unwrap_err().code, "unsupported");
    let mut bundle = part();
    let form = field_mut(obj_mut(&mut bundle, 301), "m_ParsedForm");
    let props = field_mut(field_mut(form, "m_PropInfo"), "m_Props");
    let Value::Array(properties) = props else {
        panic!("properties")
    };
    *field_mut(&mut properties[5], "m_DefValue[0]") = f(2.5);
    assert_eq!(profile(&bundle).unwrap_err().code, "malformed");
}

#[test]
fn reversing_object_storage_does_not_change_profile_bytes() {
    let bundle = part();
    let expected = bytes(&bundle).unwrap();
    let mut reordered = part();
    reordered.0.reverse();
    assert_eq!(bytes(&reordered).unwrap(), expected);
}

#[test]
fn multiple_renderers_on_one_node_are_diagnosed_for_the_paired_glb() {
    let mut bundle = part();
    let Value::Array(components) = field_mut(obj_mut(&mut bundle, 3), "m_Component") else {
        panic!("components")
    };
    components.push(s(vec![("component", r(21))]));
    bundle.0.push(component(
        21,
        3,
        23,
        "MeshRenderer",
        None,
        vec![("m_Materials", a(vec![r(302)]))],
    ));
    let doc = profile(&bundle).unwrap();
    assert_eq!(doc["renderers"].as_array().unwrap().len(), 2);
    assert!(
        doc["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "multiple_renderers")
    );
}

#[test]
fn primitive_slots_follow_nonempty_submeshes_and_extra_material_draws() {
    let mut bundle = part();
    *field_mut(obj_mut(&mut bundle, 16), "m_Mesh") = r(304);
    *field_mut(obj_mut(&mut bundle, 16), "m_Materials") = a(vec![r(302), r(302), r(0), r(302)]);
    bundle.0.push(obj(
        304,
        43,
        "Mesh",
        None,
        s(vec![(
            "m_SubMeshes",
            a(vec![
                s(vec![("indexCount", i(3))]),
                s(vec![("indexCount", i(0))]),
                s(vec![("indexCount", i(6))]),
            ]),
        )]),
    ));
    let doc = profile(&bundle).unwrap();
    assert_eq!(doc["renderers"][0]["primitiveSlots"], json!([0, 2, 3]));
}

#[test]
fn an_empty_last_submesh_does_not_create_extra_material_primitives() {
    let mut bundle = part();
    *field_mut(obj_mut(&mut bundle, 16), "m_Mesh") = r(304);
    bundle.0.push(obj(
        304,
        43,
        "Mesh",
        None,
        s(vec![(
            "m_SubMeshes",
            a(vec![
                s(vec![("indexCount", i(3))]),
                s(vec![("indexCount", i(0))]),
            ]),
        )]),
    ));
    let doc = profile(&bundle).unwrap();
    assert_eq!(doc["renderers"][0]["primitiveSlots"], json!([0]));
}

#[test]
fn a_mesh_renderer_reads_primitive_slots_from_its_mesh_filter() {
    let mut bundle = part();
    let renderer = bundle.0.iter_mut().find(|o| o.id.path_id == 16).unwrap();
    renderer.class_id = 23;
    renderer.class = "MeshRenderer".into();
    let Value::Array(components) = field_mut(obj_mut(&mut bundle, 3), "m_Component") else {
        panic!("components")
    };
    components.push(s(vec![("component", r(305))]));
    bundle.0.push(component(
        305,
        3,
        33,
        "MeshFilter",
        None,
        vec![("m_Mesh", r(304))],
    ));
    bundle.0.push(obj(
        304,
        43,
        "Mesh",
        None,
        s(vec![(
            "m_SubMeshes",
            a(vec![s(vec![("indexCount", i(3))])]),
        )]),
    ));
    let doc = profile(&bundle).unwrap();
    assert_eq!(doc["renderers"][0]["primitiveSlots"], json!([0, 1, 2]));
}
