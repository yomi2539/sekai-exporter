//! Original material slots of the primitives emitted by the standard GLB writer.

use sekai_convert::model::Node;
use sekai_convert::{Context, ConvertError, Object};

use super::read::{array, field, malformed, reference};

/// `model/file.rs` omits empty submeshes and draws the last submesh again for extra materials.
/// Preserve that relation from headers only; never infer it from material names.
pub(super) fn primitive_slots(
    node: &Node,
    renderer: &Object,
    material_count: usize,
    cx: &dyn Context,
) -> Result<Vec<Option<usize>>, ConvertError> {
    let source = if renderer.class_id == 137 {
        Some(renderer)
    } else {
        node.components()
            .iter()
            .find(|object| object.class_id == 33)
    };
    let Some(source) = source else {
        return Ok(Vec::new());
    };
    let pointer = reference(&source.fields, "m_Mesh")?;
    if cx.engine_object(source.id, pointer)?.is_some() {
        return Ok(Vec::new());
    }
    let Some(mesh) = cx.resolve(source.id, pointer)? else {
        return Ok(Vec::new());
    };
    let mesh = cx.object(mesh)?;
    if mesh.class_id != 43 {
        return Err(malformed("renderer mesh reference is not a Mesh"));
    }
    let nonempty = array(&mesh.fields, "m_SubMeshes")?
        .iter()
        .map(|sub| {
            field(sub, "indexCount")?
                .as_u64()
                .map(|count| count != 0)
                .ok_or_else(|| malformed("submesh indexCount is not an unsigned integer"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut slots = nonempty
        .iter()
        .enumerate()
        .filter(|(_, draw)| **draw)
        .map(|(slot, _)| (slot < material_count).then_some(slot))
        .collect::<Vec<_>>();
    if nonempty.last() == Some(&true) {
        slots.extend((nonempty.len()..material_count).map(Some));
    }
    Ok(slots)
}
