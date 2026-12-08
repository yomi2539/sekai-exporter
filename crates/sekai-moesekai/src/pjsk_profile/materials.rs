//! Shader declarations and material overrides, kept separate from one another.

use std::collections::{BTreeMap, BTreeSet};

use sekai_convert::model::ParsedShader;
use sekai_convert::{Context, ConvertError, ObjectId, Value};
use sekai_format::gltf::Named;
use sekai_format::number::Number;
use serde::Serialize;
use serde_json::Value as Json;

use super::fields::{Field, Graph, Source};
use super::read::{
    array, field, integer, malformed, number, optional_integer, pairs, reference, string, strings,
    vector,
};

#[derive(Debug, Serialize)]
pub(super) struct Material {
    source: Source,
    name: String,
    shader: Shader,
    #[serde(rename = "colorSpace")]
    color_space: Option<i64>,
    defaults: Properties<TextureDefault>,
    #[serde(rename = "savedOverrides")]
    saved_overrides: Properties<TextureOverride>,
    keywords: Keywords,
    #[serde(rename = "renderQueue")]
    render_queue: i64,
    #[serde(rename = "disabledShaderPasses")]
    disabled_shader_passes: Option<Vec<String>>,
    passes: Vec<ShaderPass>,
}

#[derive(Debug, Serialize)]
struct Shader {
    source: Source,
    name: String,
}
#[derive(Debug, Serialize)]
struct Keywords {
    valid: Option<Vec<String>>,
    invalid: Option<Vec<String>>,
}
#[derive(Debug, Serialize)]
struct ShaderPass {
    #[serde(flatten)]
    parsed: Json,
    state: Field,
}
#[derive(Debug, Serialize)]
struct Properties<T> {
    floats: Named<Number>,
    ints: Named<i64>,
    colors: Named<[Number; 4]>,
    textures: Named<T>,
}

impl<T> Default for Properties<T> {
    fn default() -> Self {
        Self {
            floats: Named(Vec::new()),
            ints: Named(Vec::new()),
            colors: Named(Vec::new()),
            textures: Named(Vec::new()),
        }
    }
}

#[derive(Debug, Serialize)]
struct TextureDefault {
    name: String,
    dimension: i64,
}
#[derive(Debug, Serialize)]
struct TextureOverride {
    source: Option<Source>,
    #[serde(rename = "colorSpace")]
    color_space: Option<i64>,
    scale: [Number; 2],
    offset: [Number; 2],
}

#[derive(Default)]
pub(super) struct Materials {
    pub(super) rows: Vec<Material>,
    by_object: BTreeMap<ObjectId, usize>,
}

impl Materials {
    pub(super) fn get(
        &mut self,
        id: ObjectId,
        graph: &mut Graph<'_>,
        cx: &dyn Context,
    ) -> Result<usize, ConvertError> {
        if let Some(&index) = self.by_object.get(&id) {
            return Ok(index);
        }
        let object = cx.object(id)?;
        if object.class_id != 21 {
            return Err(malformed("renderer material reference is not a Material"));
        }
        let fields = &object.fields;
        let shader_id = cx
            .resolve(id, reference(fields, "m_Shader")?)?
            .ok_or_else(|| malformed("profile material has no shader"))?;
        let parsed = ParsedShader::read(shader_id, cx)?;
        let shader = cx.object(shader_id)?;
        let form = field(&shader.fields, "m_ParsedForm")?;
        let saved = field(fields, "m_SavedProperties")?;
        let defaults = shader_defaults(form)?;
        let saved_overrides = overrides(id, saved, graph, cx)?;
        let valid = if fields.get("m_ValidKeywords").is_some() {
            Some(strings(fields, "m_ValidKeywords")?)
        } else {
            fields
                .get("m_ShaderKeywords")
                .map(|v| {
                    v.as_str()
                        .map(|s| s.split_whitespace().map(str::to_owned).collect())
                        .ok_or_else(|| malformed("m_ShaderKeywords is not a string"))
                })
                .transpose()?
        };
        if valid.is_none() {
            graph.diagnostic(
                "material_keywords_missing",
                "material stores neither valid keywords nor legacy shader keywords",
                id,
            )?;
        }
        let invalid = fields
            .get("m_InvalidKeywords")
            .map(|_| strings(fields, "m_InvalidKeywords"))
            .transpose()?;
        let disabled_shader_passes = fields
            .get("disabledShaderPasses")
            .map(|_| strings(fields, "disabledShaderPasses"))
            .transpose()?;
        let mut parsed_passes = parsed.passes_json().into_iter();
        let mut passes = Vec::new();
        for sub in array(form, "m_SubShaders")? {
            for pass in array(sub, "m_Passes")? {
                passes.push(ShaderPass {
                    parsed: parsed_passes
                        .next()
                        .expect("ParsedShader preserves every pass"),
                    state: graph.field(shader_id, field(pass, "m_State")?)?,
                });
            }
        }
        let material = Material {
            source: Source::read(id, cx)?,
            name: string(fields, "m_Name")?.to_owned(),
            shader: Shader {
                source: Source::read(shader_id, cx)?,
                name: parsed.name,
            },
            color_space: optional_integer(fields, "m_ColorSpace")?,
            defaults,
            saved_overrides,
            keywords: Keywords { valid, invalid },
            render_queue: integer(fields, "m_CustomRenderQueue")?,
            disabled_shader_passes,
            passes,
        };
        let index = self.rows.len();
        self.rows.push(material);
        self.by_object.insert(id, index);
        Ok(index)
    }
}

fn shader_defaults(form: &Value) -> Result<Properties<TextureDefault>, ConvertError> {
    let mut result = Properties::default();
    let mut seen = BTreeSet::new();
    for property in array(field(form, "m_PropInfo")?, "m_Props")? {
        let name = string(property, "m_Name")?.to_owned();
        if !seen.insert(name.clone()) {
            continue;
        }
        match integer(property, "m_Type")? {
            0 | 1 => result.colors.0.push((
                name,
                vector(
                    property,
                    [
                        "m_DefValue[0]",
                        "m_DefValue[1]",
                        "m_DefValue[2]",
                        "m_DefValue[3]",
                    ],
                )?
                .map(Number),
            )),
            2 | 3 => result
                .floats
                .0
                .push((name, Number(number(property, "m_DefValue[0]")?))),
            4 => {
                let texture = field(property, "m_DefTexture")?;
                result.textures.0.push((
                    name,
                    TextureDefault {
                        name: string(texture, "m_DefaultName")?.to_owned(),
                        dimension: integer(texture, "m_TexDim")?,
                    },
                ));
            }
            5 => {
                let default = field(property, "m_DefValue[0]")?
                    .as_f64()
                    .ok_or_else(|| malformed("shader int default is not numeric"))?;
                if !default.is_finite()
                    || default.fract() != 0.
                    || default < f64::from(i32::MIN)
                    || default > f64::from(i32::MAX)
                {
                    return Err(malformed(format!(
                        "shader integer default of {name} is not an exact signed 32-bit integer"
                    )));
                }
                result.ints.0.push((name, default as i64));
            }
            kind => {
                return Err(ConvertError::new(
                    "unsupported",
                    format!("shader property {name} has unsupported type {kind}"),
                ));
            }
        }
    }
    Ok(result)
}

fn properties<T>(
    holder: &Value,
    key: &str,
    read: impl Fn(&Value) -> Result<T, ConvertError>,
) -> Result<Named<T>, ConvertError> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for (name, value) in pairs(holder, key)? {
        let name = name
            .as_str()
            .ok_or_else(|| malformed(format!("{key} property name is not a string")))?;
        if seen.insert(name) {
            result.push((name.to_owned(), read(value)?));
        }
    }
    Ok(Named(result))
}

fn overrides(
    id: ObjectId,
    saved: &Value,
    graph: &mut Graph<'_>,
    cx: &dyn Context,
) -> Result<Properties<TextureOverride>, ConvertError> {
    let floats = properties(saved, "m_Floats", |v| {
        v.as_f64()
            .map(|v| Number(v as f32))
            .ok_or_else(|| malformed("material float override is not numeric"))
    })?;
    let ints = if saved.get("m_Ints").is_some() {
        properties(saved, "m_Ints", |v| {
            v.as_i64()
                .ok_or_else(|| malformed("material int override is not an integer"))
        })?
    } else {
        Named(Vec::new())
    };
    let colors = properties(saved, "m_Colors", |v| {
        Ok(vector(v, ["r", "g", "b", "a"])?.map(Number))
    })?;
    let mut textures = Vec::new();
    let mut seen = BTreeSet::new();
    for (name, env) in pairs(saved, "m_TexEnvs")? {
        let name = name
            .as_str()
            .ok_or_else(|| malformed("texture property name is not a string"))?;
        if !seen.insert(name) {
            continue;
        }
        let texture = cx.resolve(id, reference(env, "m_Texture")?)?;
        let color_space = texture
            .map(|t| {
                let texture = cx.object(t)?;
                let space = optional_integer(&texture.fields, "m_ColorSpace")?;
                if space.is_none() {
                    graph.diagnostic(
                        "texture_color_space_missing",
                        "texture does not store m_ColorSpace",
                        t,
                    )?;
                }
                Ok::<_, ConvertError>(space)
            })
            .transpose()?
            .flatten();
        textures.push((
            name.to_owned(),
            TextureOverride {
                source: texture.map(|t| Source::read(t, cx)).transpose()?,
                color_space,
                scale: vector(field(env, "m_Scale")?, ["x", "y"])?.map(Number),
                offset: vector(field(env, "m_Offset")?, ["x", "y"])?.map(Number),
            },
        ));
    }
    Ok(Properties {
        floats,
        ints,
        colors,
        textures: Named(textures),
    })
}
