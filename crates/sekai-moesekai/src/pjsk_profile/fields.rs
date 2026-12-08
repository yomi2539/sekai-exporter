//! Source fields and exact profile references, including external ScriptableObjects.

use std::collections::{BTreeMap, BTreeSet};

use sekai_convert::model::Prefab;
use sekai_convert::{Context, ConvertError, Object, ObjectId, Value};
use serde::{Serialize, Serializer};

use super::read::{malformed, reference};

const ENGINE_FIELDS: &[&str] = &["m_GameObject", "m_Enabled", "m_Script", "m_Name"];

#[derive(Debug, Clone, Serialize)]
pub(super) struct Source {
    pub file: String,
    #[serde(rename = "pathId")]
    pub path_id: String,
}

impl Source {
    pub(super) fn read(id: ObjectId, cx: &dyn Context) -> Result<Self, ConvertError> {
        Ok(Self {
            file: cx.file_name(id)?.to_owned(),
            path_id: id.path_id.to_string(),
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub source: Source,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Fields(pub Vec<(String, Field)>);

impl Serialize for Fields {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(name, value)| (name, value)))
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub(super) enum Field {
    Null,
    Bool(bool),
    Int(i64),
    UInt(u64),
    Float(#[serde(serialize_with = "stored_float")] f64),
    String(String),
    Array(Vec<Field>),
    Map(Vec<(Field, Field)>),
    Struct(Fields),
    Ref(Reference),
}

fn stored_float<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    sekai_format::components::Field::Float(*value).serialize(serializer)
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct Reference {
    #[serde(rename = "$ref")]
    target: Target,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
enum Target {
    Node {
        node: String,
        #[serde(rename = "nodeIndex")]
        node_index: usize,
    },
    Component {
        component: usize,
    },
    Object {
        object: usize,
    },
    Unlisted {
        node: String,
        #[serde(rename = "nodeIndex")]
        node_index: usize,
        class: String,
        source: Source,
    },
}

impl Reference {
    pub(super) fn component(component: usize) -> Self {
        Self {
            target: Target::Component { component },
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct ExternalObject {
    pub class: String,
    pub script: String,
    pub source: Source,
    pub name: Option<String>,
    pub fields: Fields,
}

pub(super) struct Graph<'a> {
    cx: &'a dyn Context,
    paths: &'a [String],
    nodes: BTreeMap<ObjectId, usize>,
    pub(super) components: BTreeMap<ObjectId, usize>,
    unlisted: BTreeMap<ObjectId, (usize, &'a Object)>,
    external_ids: BTreeMap<ObjectId, usize>,
    external: Vec<Option<ExternalObject>>,
    unlisted_reported: BTreeSet<ObjectId>,
    pub(super) diagnostics: Vec<Diagnostic>,
}

impl<'a> Graph<'a> {
    pub(super) fn new(
        prefab: &'a Prefab,
        paths: &'a [String],
        chosen: &[(usize, &'a Object)],
        cx: &'a dyn Context,
    ) -> Self {
        let nodes = prefab
            .nodes()
            .iter()
            .enumerate()
            .flat_map(|(n, node)| [(node.object(), n), (node.transform(), n)])
            .collect();
        let unlisted = prefab
            .nodes()
            .iter()
            .enumerate()
            .flat_map(|(n, node)| node.components().iter().map(move |o| (o.id, (n, o))))
            .collect();
        Self {
            cx,
            paths,
            nodes,
            unlisted,
            components: chosen
                .iter()
                .enumerate()
                .map(|(n, (_, o))| (o.id, n))
                .collect(),
            external_ids: BTreeMap::new(),
            external: Vec::new(),
            unlisted_reported: BTreeSet::new(),
            diagnostics: Vec::new(),
        }
    }

    pub(super) fn diagnostic(
        &mut self,
        code: &'static str,
        message: impl Into<String>,
        id: ObjectId,
    ) -> Result<(), ConvertError> {
        self.diagnostics.push(Diagnostic {
            code,
            message: message.into(),
            source: Source::read(id, self.cx)?,
        });
        Ok(())
    }

    /// A listed component's stored fields; renderer geometry lives in the paired model.
    pub(super) fn component_fields(&mut self, object: &Object) -> Result<Fields, ConvertError> {
        let Value::Struct(fields) = &object.fields else {
            return Err(malformed("component fields are not a structure"));
        };
        let renderer = matches!(object.class_id, 23 | 137);
        let fields = fields
            .iter()
            .filter(|(name, _)| {
                !ENGINE_FIELDS.contains(&name.as_str())
                    && !(renderer && matches!(name.as_str(), "m_Mesh" | "m_Materials"))
            })
            .map(|(name, value)| Ok((name.clone(), self.field(object.id, value)?)))
            .collect::<Result<_, ConvertError>>()?;
        Ok(Fields(fields))
    }

    pub(super) fn field(&mut self, from: ObjectId, value: &Value) -> Result<Field, ConvertError> {
        Ok(match value {
            Value::Bool(v) => Field::Bool(*v),
            Value::Int(v) => Field::Int(*v),
            Value::UInt(v) => Field::UInt(*v),
            Value::Float(v) => Field::Float(*v),
            Value::String(v) => Field::String(v.clone()),
            Value::Bytes(_) => {
                return Err(ConvertError::new(
                    "unsupported",
                    "profile field holds bytes or a non-UTF-8 string",
                ));
            }
            Value::Array(values) => Field::Array(
                values
                    .iter()
                    .map(|v| self.field(from, v))
                    .collect::<Result<_, _>>()?,
            ),
            Value::Map(pairs) => Field::Map(
                pairs
                    .iter()
                    .map(|(k, v)| Ok((self.field(from, k)?, self.field(from, v)?)))
                    .collect::<Result<_, ConvertError>>()?,
            ),
            Value::Struct(fields) => Field::Struct(Fields(
                fields
                    .iter()
                    .map(|(n, v)| Ok((n.clone(), self.field(from, v)?)))
                    .collect::<Result<_, ConvertError>>()?,
            )),
            Value::PPtr(pointer) => match self.cx.resolve(from, *pointer)? {
                None => Field::Null,
                Some(target) => Field::Ref(self.reference(target)?),
            },
        })
    }

    fn reference(&mut self, target: ObjectId) -> Result<Reference, ConvertError> {
        if let Some(&component) = self.components.get(&target) {
            return Ok(Reference::component(component));
        }
        if let Some(&node_index) = self.nodes.get(&target) {
            return Ok(Reference {
                target: Target::Node {
                    node: self.paths[node_index].clone(),
                    node_index,
                },
            });
        }
        if let Some(&(node_index, object)) = self.unlisted.get(&target) {
            if self.unlisted_reported.insert(target) {
                self.diagnostic(
                    "unlisted_component_reference",
                    format!(
                        "a field refers to unlisted {} at {}",
                        object.class, self.paths[node_index]
                    ),
                    target,
                )?;
            }
            return Ok(Reference {
                target: Target::Unlisted {
                    node: self.paths[node_index].clone(),
                    node_index,
                    class: object.class.clone(),
                    source: Source::read(target, self.cx)?,
                },
            });
        }
        if let Some(&object) = self.external_ids.get(&target) {
            return Ok(Reference {
                target: Target::Object { object },
            });
        }
        let object = self.cx.object(target)?;
        if object.class_id != 114 || object.script.is_none() {
            return Err(ConvertError::new(
                "unsupported",
                format!(
                    "profile refers outside the prefab to {}, not a ScriptableObject",
                    object.class
                ),
            ));
        }
        if object.fields.get("m_GameObject").is_some()
            && self
                .cx
                .resolve(target, reference(&object.fields, "m_GameObject")?)?
                .is_some()
        {
            return Err(ConvertError::new(
                "unsupported",
                "profile refers to a live component outside the prefab",
            ));
        }
        let index = self.external.len();
        self.external_ids.insert(target, index);
        // Reserve before descending so cycles retain an object reference.
        self.external.push(None);
        let fields = self.component_fields(&object)?;
        let name = object
            .fields
            .get("m_Name")
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| malformed("ScriptableObject m_Name is not a string"))
            })
            .transpose()?;
        self.external[index] = Some(ExternalObject {
            class: object.class,
            script: object.script.expect("script checked"),
            source: Source::read(target, self.cx)?,
            name,
            fields,
        });
        Ok(Reference {
            target: Target::Object { object: index },
        })
    }

    pub(super) fn finish(self) -> (Vec<ExternalObject>, Vec<Diagnostic>) {
        (
            self.external
                .into_iter()
                .map(|o| o.expect("an external object was completed or conversion failed"))
                .collect(),
            self.diagnostics,
        )
    }
}
