# PJSK native profile

[中文](pjsk-profile.zh-CN.md)

`pjsk-profile` is an optional asset form for the native PJSK wardrobe backend. It supplements a `costume-model` asset with source component, renderer, attachment and shader metadata. It has its own Cargo feature and fingerprint; enabling it changes neither `costume-model` version 2 nor the standard GLB and component documents.

## 1. Runtime

PJSK's native GLB/PJSK runtime attaches the original game nodes to body, face and accessory parts, evaluates constraints and spring dynamics, and renders the game's shader families. It needs stored values and references rather than replacements based on node names or guessed material defaults.

Research used the existing `ModelComponentDecoder.cs`, `ResourceSceneDecoder.cs` and `ModelSceneHierarchy.cs` in PJSK only to identify the data the consumer needs. Their GPL implementation is not incorporated into the MIT converter. Unity serialized fields and the exporter's `Prefab`, `ParsedShader` and component document contracts define the new implementation.

The observed source consumers require:

| Source | Reason it is preserved |
|---|---|
| `SpringPanelCollider`: `width`, `height`, `linkedRenderer` | Planar spring collision and renderer-linked enable state |
| `ExtraBone`: `referenceBone`, `rotationOrder`, `coefficient`, `defaultEulerAngles`, `axisX/Y/Z` | Additional bone rotation after constraints |
| `ScaleConstraint`, `LookAtConstraint` | Scale offsets, aim/world-up settings, weighted source transforms |
| `SekaiCharacterHair`: `headTransform`, `offset`; `SekaiCharacterEye` | Hair shadow uniforms and eye renderer identity |
| `CharacterAccessoryTransformController._characterAccessoryTransformData` | The external data used for hair-specific accessory transforms |
| `_faceIdAccessoryTransformDict.m_Keys/m_Values`, with `pos`, `rot`, `scale` in each value | The exact face key and local accessory offset, before assembly |
| `Shader.m_ParsedForm.m_PropInfo.m_Props`: `m_Name`, `m_Type`, `m_DefValue[0..3]`, `m_DefTexture` | Defaults that material saved properties omit |
| `Material.disabledShaderPasses`, valid/invalid keywords and custom render queue | Disabled pass and source variant semantics |
| Renderer enabled state, game object active state and stored renderer fields | Visibility, ordering, bounds, skin and shadow settings |

This form exports metadata; the paired `costume-model` is still responsible for mesh, skins, morph targets, images and GLB validity. A profile alone is not evidence that geometry or a shader family is supported by the native runtime.

## 2. Contents

One UTF-8 JSON member, role `profile`, extension `json`:

| Key | Contents |
|---|---|
| `format`, `version` | `"pjsk-profile"`, integer `1` |
| `source` | `root` object identity, `region: null`, `version: null`, `bundleHashes: []` |
| `model` | `{ "form": "costume-model", "root": <same source identity> }`; resolve the corresponding canonical asset with that root, in the same region/version |
| `character` | `null`; no character identity, height, lighting or closed-eye name table is inferred from the prefab |
| `nodes` | Original prefab nodes, in depth-first order, with `index`, `path`, `name`, `source`, `transformSource`, `parent` index or `null`, `active` and `local` (`position`, quaternion `rotation`, `scale`) |
| `components` | Listed components in node depth-first order and each node's original component order, with `class`, `script`, `node`, `nodeIndex`, `source`, `enabled`, `fields` |
| `objects` | Separately parsed external ScriptableObjects, in first-reference traversal order, with `class`, `script`, `source`, `name` and `fields` |
| `materials` | Unique materials in first renderer/slot occurrence order, with their source identity, name, shader source/name, `colorSpace` (raw stored `m_ColorSpace` or `null`), `defaults`, `savedOverrides`, keywords, `renderQueue`, `disabledShaderPasses` and parsed `passes` |
| `renderers` | Each mesh/skinned renderer: `node`, `nodeIndex`, `component` index, `enabled`, `active`, `layer` (stored `m_Layer` or `null`), `materials` (profile material indices or `null` in stored slot order), `primitiveSlots` (original material slot per emitted GLB primitive, or `null` where no slot is stored), `hair` and `eye` component references or `null` |
| `attachments` | Each accessory controller: `node`, `nodeIndex`, `component` index and `data`, the external object reference or `null` |
| `diagnostics` | `{ "code", "message", "source" }` records for missing context, unlisted component references and components outside the declared support scope |

An object identity is `{ "file": "<serialized file name>", "pathId": "<decimal path ID>" }`. The owning canonical asset document provides bundle names and dependency identities. The converter's `Context` does not expose region, version or bundle digests. The adapter must bind the profile to a verified canonical publication and its input manifest to supply those three values, and to a character profile for character height, lighting and closed-eye names. `source_context_required` and `character_profile_required` diagnostics explicitly report that gap; the raw profile must not be marked as complete support. Source indices internal to an export run are not durable identities and are not written.

Node paths retain the component document convention: root is `""`, and descendants are names below the root joined by `/`. `nodeIndex` distinguishes siblings with equal paths and has the same node order as the GLB. Local transforms and component fields remain in Unity's left-handed, Y-up, metre coordinates; only GLB geometry applies the model file change of basis.

### Components and references

Listed scripts are the spring scripts already in `costume-model`, plus `UTJ.SpringBone`, `UTJ.SpringBonePivot`, `UTJ.SpringPanelCollider`, `ExtraBone`, `SekaiCharacterHair`, `SekaiCharacterEye` and `CharacterAccessoryTransformController`. UTJ scripts match their `ThirdParty.SpringBone/UTJ.*` identity; game `ExtraBone` and accessory controllers match the `Assembly-CSharp` assembly and final class name. `ExtraBone` also matches the exact `Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.ExtraBone` identity; other namespaces in that assembly remain diagnosed. Hair/eye match `Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.*`. The full original script identity is written. Listed native classes are `AimConstraint`, `ParentConstraint`, `PositionConstraint`, `RotationConstraint`, `ScaleConstraint`, `LookAtConstraint`, `MeshRenderer` and `SkinnedMeshRenderer`.

Component fields omit `m_GameObject`, `m_Enabled`, `m_Script`, `m_Name`, since the row already carries these identities. Renderer geometry fields `m_Mesh` and `m_Materials` are omitted from `fields`; the GLB owns the mesh, and `renderers.materials` preserves the original material slots. The form reads `Mesh.m_SubMeshes.indexCount` through the renderer or its MeshFilter to preserve primitive/slot mapping. Empty submeshes create no entry; extra material slots draw the last nonempty submesh only when the last stored submesh is nonempty, as the standard writer does. No mesh buffer is decoded by this form. All remaining renderer fields, including `m_Bones`, `m_RootBone`, blend shape weights, sorting, bounds and shadow settings, remain as stored. No renderer is removed because it is disabled or inactive. `active` is the game object's own stored state; the runtime computes ancestor visibility from `nodes`. Multiple renderers on one game object add `multiple_renderers`, because the paired standard GLB carries only the first renderer of that node. Unknown non-renderer components are diagnosed rather than interpreted as native effects; `Transform`, `RectTransform`, `MeshFilter` and `Animator` are structural components outside the effect list.

References preserve the referred object:

| Target | JSON |
|---|---|
| Null pointer | `null` |
| Game object or its transform in this part | `{ "$ref": { "node": "<original path>", "nodeIndex": <index> } }` |
| Listed component | `{ "$ref": { "component": <index in components> } }` |
| Unlisted component of this prefab | `{ "$ref": { "node": "<path>", "nodeIndex": <index>, "class": "<class>", "source": <identity> } }`, with an `unlisted_component_reference` diagnostic |
| External ScriptableObject | `{ "$ref": { "object": <index in objects> } }` |

External script objects must have no non-null `m_GameObject`; a live component outside this part is not treated as an asset. Their fields, including nested dictionaries and transform data, are parsed separately; arrays, duplicate references and component order are never deduplicated. Recursive ScriptableObject references use the same `objects` indices. Other external reference kinds are an asset error rather than a guessed node or an opaque pointer. Bytes, malformed structures and non-resolving references fail with a named error. Scalar, array, map and structure values use the existing component document encodings, including map pairs and strings for nonfinite numbers; structure fields stay in stored order.

### Materials

`defaults` and `savedOverrides` keep `floats`, `ints`, `colors` and `textures` separate. Shader property types 0/1 are four-component color/vector values, 2/3 are float/range values, 4 is a default texture `{ "name", "dimension" }`, and 5 is an integer. Integer defaults must be finite integral signed 32-bit values; unsupported types are named errors. Each group keeps the first occurrence of a property name, in source order. Defaults are not overwritten by saved properties. Scalar overrides come from `m_SavedProperties.m_Floats/m_Ints/m_Colors`; old materials without `m_Ints` have an empty integer override group.

Saved texture overrides are `{ "source": <texture identity or null>, "colorSpace": <raw m_ColorSpace integer or null>, "scale": [x,y], "offset": [x,y] }` from `m_TexEnvs`, without decoding any image. A referenced texture without `m_ColorSpace` adds a `texture_color_space_missing` diagnostic. The paired GLB gives the decoded image and sampler; the stored ST is still in Unity coordinates. Keywords use stored `m_ValidKeywords` and `m_InvalidKeywords`, or, only when the valid list is absent, split stored `m_ShaderKeywords` on whitespace. An absent disabled pass list is `null`, which means not stored; it is not silently an empty list. A missing shader is an asset error.

`passes` use `ParsedShader::passes_json()`: shader/pass order, names, tags and culling/depth/blend property bindings with their compiled values and declared scalar defaults. The entire `m_State` is also retained as `state`, as a stored-field JSON object, to preserve stencil, alpha-to-mask and other state fields the common parsed shader API does not model. The runtime chooses supported passes and applies disabled pass names; the exporter does not bake a runtime pass schedule or merge property defaults with overrides.

## 3. Sources

Roots are exactly `costume-model` roots: `GameObject`s in the body, face and head-optional prefab container paths of `live_pv/model/character` and `live_pv/model/characterv2`. Components are read by `Prefab::read`; external references are resolved through `Context`, so the evaluator includes their dependencies in the profile fingerprint. No game data tables are read by this form. No behavior is inferred from material names, bone names or costume IDs.

| Condition | Outcome |
|---|---|
| Reference or external object cannot be read | The source object's named error |
| External component rather than ScriptableObject, or unsupported external target | `unsupported` |
| Unsupported shader property type or component bytes | `unsupported` |
| Invalid/missing shader declaration, material data or accessory dictionary | `malformed` |
| Accessory transform dictionary key/value lengths differ | `malformed` |
| Character context, region, version or hashes unavailable | Asset emitted with explicit diagnostics; native full-support validation must refuse until independently supplied |

An accessory controller must store `_characterAccessoryTransformData`. A referenced accessory data object must store `_faceIdAccessoryTransformDict.m_Keys/m_Values`; lengths must match and each key must be a string, each value must hold finite three-component `pos`, `rot` and `scale`. The converter preserves negative scales and Euler rotation values; assembly decides how the original runtime applies them. It does not select one face key during export.

## 4. Container

Compact UTF-8 JSON. Document keys and component/structure fields use the stated/source order; other metadata maps have a deterministic order. No geometry or textures are duplicated. The only emitted member is `profile`. For the same root, the naming rules keep the earlier `costume-model` name and assign the profile the `@pjsk-profile` form suffix; resolve members by asset document role, not by a guessed file path. Cargo feature `pjsk-profile` is independent of `costume`, is excluded from the default preset and included in `full`. A build without it registers absent roots as `not_compiled`, as other optional forms do.

## 5. Correctness

Synthetic multi-node inputs test component selection and order, duplicate collider references, exact node/component references, equal sibling paths, disabled/inactive renderer records, hair/eye links, external ScriptableObject references and cycles, accessory key/value validation, all shader default types, saved override separation, disabled pass names, stored stencil state, empty submeshes and extra material primitive/slot bindings, malformed/unsupported references and byte determinism. Existing costume/model tests guard unchanged standard output and fingerprints. No game assets or decompiled implementation enter the repository.

Real game bundles, independent Unity rendering and physics trajectories remain runtime acceptance work. This form cannot certify PlayerLoop order, shader support, complete provenance, character lighting or geometry compatibility from synthetic metadata tests.

## 6. Version

Asset form version 1; JSON format version 1. New independent fingerprints only; no existing converter, document or encoder version/revision changes. The default preset and all existing successful stored results remain valid.
