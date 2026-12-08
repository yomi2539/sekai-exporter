# PJSK 原生 profile

[English](pjsk-profile.md)

`pjsk-profile` 是面向原生 PJSK 衣橱后端的可选资产形式。它为 `costume-model` 补充源组件、renderer、挂点和 shader 元数据，使用独立 Cargo feature 与指纹。启用它不会改变 `costume-model` 版本 2、标准 GLB 或组件文档。

## 1. 运行时

PJSK 原生 GLB/PJSK 运行时把原游戏节点装配为身体、脸与头饰部件，求解约束和弹簧，绘制游戏 shader family。它需要源字段与引用，而不能按节点名称合并或猜测材质默认值。

研究只利用 PJSK 的 `ModelComponentDecoder.cs`、`ResourceSceneDecoder.cs` 和 `ModelSceneHierarchy.cs` 确认消费者所需数据。GPL 实现没有复制到 MIT 转换器中。新实现依据 Unity 序列化字段，以及 exporter 的 `Prefab`、`ParsedShader` 和组件文档契约。

已观察到的消费者需要：

| 来源 | 保留原因 |
|---|---|
| `SpringPanelCollider` 的 `width`、`height`、`linkedRenderer` | 面板碰撞，以及关联 renderer 的启用状态 |
| `ExtraBone` 的 `referenceBone`、`rotationOrder`、`coefficient`、`defaultEulerAngles`、`axisX/Y/Z` | 约束之后的额外骨骼旋转 |
| `ScaleConstraint`、`LookAtConstraint` | 缩放偏移、瞄准/world-up 和加权来源 |
| `SekaiCharacterHair.headTransform/offset`、`SekaiCharacterEye` | 头发阴影 uniform 与眼部 renderer 身份 |
| `CharacterAccessoryTransformController._characterAccessoryTransformData` | 按发型调整头饰的外部数据 |
| `_faceIdAccessoryTransformDict.m_Keys/m_Values`，各值的 `pos`、`rot`、`scale` | 精确的脸 key 和装配前的局部偏移 |
| `Shader.m_ParsedForm.m_PropInfo.m_Props` 中的 `m_Name`、`m_Type`、`m_DefValue[0..3]`、`m_DefTexture` | 材质 saved properties 可能省略的默认值 |
| `Material.disabledShaderPasses`、valid/invalid keywords、custom render queue | 禁用 pass 与源变体语义 |
| renderer enabled、GameObject active 和 renderer 源字段 | 可见性、排序、包围盒、蒙皮和阴影设置 |

此形式仅导出元数据。配套 `costume-model` 仍负责网格、skin、morph、图片与 GLB 正确性。profile 单独存在不意味着原生运行时已支持其几何或 shader family。

## 2. 内容

一个 UTF-8 JSON 成员，角色 `profile`、扩展名 `json`：

| 字段 | 内容 |
|---|---|
| `format`、`version` | `"pjsk-profile"`、整数 `1` |
| `source` | `root` 对象身份、`region: null`、`version: null`、`bundleHashes: []` |
| `model` | `{ "form": "costume-model", "root": <相同源身份> }`；在相同区服/版本按该 root 解析对应 canonical 资产 |
| `character` | `null`；不从预制体推断角色身份、身高、光照或闭眼名称表 |
| `nodes` | 原预制体节点，深度优先顺序；含 `index`、`path`、`name`、`source`、`transformSource`、`parent` 索引或 `null`、`active`、`local`（`position`、四元数 `rotation`、`scale`） |
| `components` | 白名单组件，按节点深度优先和节点原 `m_Component` 顺序；含 `class`、`script`、`node`、`nodeIndex`、`source`、`enabled`、`fields` |
| `objects` | 单独解析的外部 ScriptableObject，按首次引用遍历顺序；含 `class`、`script`、`source`、`name`、`fields` |
| `materials` | 按首次 renderer/slot 出现顺序去重；含来源、名称、shader 来源/名称、`colorSpace`（原始 `m_ColorSpace` 整数或 `null`）、`defaults`、`savedOverrides`、keywords、`renderQueue`、`disabledShaderPasses`、解析的 `passes` |
| `renderers` | 各 mesh/skinned renderer 的 `node`、`nodeIndex`、`component` 索引、`enabled`、`active`、`layer`（源 `m_Layer` 或 `null`）、`materials`（按原 slot 顺序的 profile 材质索引或 `null`）、`primitiveSlots`（各 GLB primitive 对应的原材质 slot，未存 slot 时为 `null`）、`hair`/`eye` 组件引用或 `null` |
| `attachments` | 各头饰 controller 的 `node`、`nodeIndex`、`component` 索引、`data`（外部对象引用或 `null`） |
| `diagnostics` | `{ "code", "message", "source" }`：上下文缺失、未列出组件引用、超出支持范围的组件 |

对象身份为 `{ "file": "<序列化文件名>", "pathId": "<十进制 path ID>" }`。所属 canonical 资产文档提供 bundle 名称与依赖身份。转换器 `Context` 没有区服、版本和 bundle 摘要；资源适配层必须按核实的 canonical publication 与输入 manifest 绑定这些值，并提供含身高、光照和闭眼名称的角色 profile。`source_context_required` 与 `character_profile_required` 诊断显式声明缺口，原始 profile 不能标成完整支持。一次导出内部的对象索引不是持久身份，不写入文件。

节点路径沿用组件文档：root 为 `""`，后代路径是 root 以下名称用 `/` 连接。`nodeIndex` 区分同路径的兄弟节点，与 GLB 的节点顺序一致。局部变换与组件字段保持 Unity 左手、Y 向上、米坐标；只有 GLB 几何应用模型文档的换基。

### 组件与引用

脚本白名单为 `costume-model` 已列出的弹簧脚本，以及 `UTJ.SpringBone`、`UTJ.SpringBonePivot`、`UTJ.SpringPanelCollider`、`ExtraBone`、`SekaiCharacterHair`、`SekaiCharacterEye`、`CharacterAccessoryTransformController`。UTJ 脚本按 `ThirdParty.SpringBone/UTJ.*` 完整身份匹配；游戏 ExtraBone 和 accessory controller 按 `Assembly-CSharp` 与最终类名匹配。`ExtraBone` 还接受精确身份 `Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.ExtraBone`，该程序集中的其他命名空间仍保留诊断。hair/eye 按 `Unity.RenderPipelines.Universal.Runtime/Sekai.Rendering.*` 匹配。文件保留完整源脚本身份。原生类白名单是 `AimConstraint`、`ParentConstraint`、`PositionConstraint`、`RotationConstraint`、`ScaleConstraint`、`LookAtConstraint`、`MeshRenderer`、`SkinnedMeshRenderer`。

组件 `fields` 省略行已表示的 `m_GameObject`、`m_Enabled`、`m_Script`、`m_Name`。renderer 的 `m_Mesh`/`m_Materials` 也省略：GLB 负责网格，`renderers.materials` 保存原材质 slot。形式通过 renderer 或其 MeshFilter 读取 `Mesh.m_SubMeshes.indexCount`，保留 primitive/slot 映射。空 submesh 不创建条目；仅当最后一个源 submesh 非空时，多余材质 slot 才重画该 submesh，与标准写出器一致。此形式不解码网格 buffer。其余 renderer 字段（包括 `m_Bones`、`m_RootBone`、blend shape weights、排序、包围盒与阴影）保持原样。disabled/inactive renderer 不会被删除。`active` 是 GameObject 自身的源状态，运行时通过 `nodes` 计算父节点带来的可见性。一个 GameObject 有多个 renderer 时产生 `multiple_renderers` 诊断，因为配套标准 GLB 仅包含该节点的第一个 renderer。未知效果组件产生诊断；`Transform`、`RectTransform`、`MeshFilter`、`Animator` 是效果列表之外的结构组件。

引用保持目标对象：

| 目标 | JSON |
|---|---|
| 空指针 | `null` |
| 本部件的 GameObject 或 Transform | `{ "$ref": { "node": "<原路径>", "nodeIndex": <索引> } }` |
| 白名单组件 | `{ "$ref": { "component": <components 索引> } }` |
| 本预制体的未列出组件 | `{ "$ref": { "node": "<路径>", "nodeIndex": <索引>, "class": "<类>", "source": <身份> } }`，伴随 `unlisted_component_reference` 诊断 |
| 外部 ScriptableObject | `{ "$ref": { "object": <objects 索引> } }` |

外部脚本对象必须没有非空 `m_GameObject`，部件以外的活动组件不能冒充数据资产。字段（含嵌套字典和变换数据）单独解析。数组、重复引用和组件顺序不去重；循环的 ScriptableObject 引用复用 `objects` 索引。其他外部引用种类报资产错误，不猜节点、不输出无法消费的裸指针。bytes、非法结构和无法解析的引用报具名错误。标量、数组、map、结构沿用组件文档编码，map 写成键值对数组，非有限数写成字符串；结构字段保持存储顺序。

### 材质

`defaults` 与 `savedOverrides` 分开保留 `floats`、`ints`、`colors`、`textures`。shader 属性 type 0/1 是四元颜色/vector，2/3 是 float/range，4 是默认纹理 `{ "name", "dimension" }`，5 是整数。整数默认值必须是有限、完整的有符号 32 位整数；未知 type 报具名错误。每组属性按源顺序保留同名第一次值。saved properties 不覆写 defaults；标量 overrides 来自 `m_SavedProperties.m_Floats/m_Ints/m_Colors`，旧材质没有 `m_Ints` 时该组为空。

纹理 overrides 为 `{ "source": <纹理身份或 null>, "colorSpace": <原始 m_ColorSpace 整数或 null>, "scale": [x,y], "offset": [x,y] }`，取自 `m_TexEnvs`，不解码图片。被引用纹理未存 `m_ColorSpace` 时添加 `texture_color_space_missing` 诊断。配套 GLB 提供解码图片与 sampler，源 ST 仍为 Unity 坐标。keywords 使用存储的 `m_ValidKeywords`/`m_InvalidKeywords`；仅当 valid 列表不存在时，按空白拆分源 `m_ShaderKeywords`。未存 disabled pass 列表写 `null`，不默认为空列表。缺失 shader 报资产错误。

`passes` 使用 `ParsedShader::passes_json()`：shader/pass 顺序、名称、tags、culling/depth/blend 绑定及其编译值与声明的标量默认值。另外把完整 `m_State` 以源字段 JSON 保存为 `state`，保留 common API 尚未建模的 stencil、alpha-to-mask 等状态。运行时选择支持的 pass 并应用禁用名称；exporter 不烘焙 pass 调度，也不合并 defaults 和 overrides。

## 3. 来源

root 与 `costume-model` 相同：`live_pv/model/character`、`live_pv/model/characterv2` 的身体、face、head-optional prefab 路径内的 GameObject。组件由 `Prefab::read` 读取；外部引用经 `Context` 解析，因此 evaluator 把依赖纳入 profile 指纹。此形式不读取主数据表，不按材质名、骨骼名或服装 ID 推断行为。

| 情况 | 结果 |
|---|---|
| 引用或外部对象无法读取 | 源对象的具名错误 |
| 外部组件而非 ScriptableObject，或不支持的外部目标 | `unsupported` |
| 未知 shader property type 或组件 bytes | `unsupported` |
| 非法/缺失 shader 声明、材质或头饰字典 | `malformed` |
| 头饰字典 key/value 长度不同 | `malformed` |
| 缺角色上下文、区服、版本或摘要 | 输出带显式诊断的资产；原生完整支持校验在独立补齐前必须拒绝 |

头饰 controller 必须存储 `_characterAccessoryTransformData`。引用的数据必须有 `_faceIdAccessoryTransformDict.m_Keys/m_Values`，两者长度一致，各 key 是字符串，各 value 有有限三元 `pos`、`rot`、`scale`。保留负 scale 和 Euler rotation 源值，装配层负责恢复原运行时应用方法。导出时不挑选一个 face key。

## 4. 容器

紧凑 UTF-8 JSON。文档 key、组件/结构字段按规定或源顺序，其他元数据 map 顺序确定。不复制几何或纹理。唯一成员为 `profile`。同一个 root 的命名规则保留排在前面的 `costume-model` 原名称，为 profile 添加 `@pjsk-profile` 形式后缀；应按资产文档成员角色解析，不猜文件路径。Cargo feature `pjsk-profile` 独立于 `costume`，不进入 default preset，进入 `full`。没有该 feature 的 build 沿用其他可选形式的 absent root 注册，报告 `not_compiled`。

## 5. 正确性

合成多节点输入验证白名单与顺序、重复 collider 引用、节点/组件引用、同路径兄弟、disabled/inactive renderer、hair/eye 关联、外部 ScriptableObject 与循环、头饰字典校验、全部 shader 默认类型、saved override 分离、disabled pass、源 stencil、空 submesh 与多余材质的 primitive/slot 绑定、非法/不支持引用、输出字节确定性。现有 costume/model 测试保护标准结果和指纹不变。仓库不包含游戏资产或反编译实现。

真实游戏 bundle、独立 Unity 图像与物理轨迹仍属于运行时验收。合成元数据测试不能认证 PlayerLoop 顺序、shader 支持、完整来源、角色光照或几何兼容。

## 6. 版本

资产形式版本 1，JSON 格式版本 1。仅新增独立指纹；不修改现有 converter、文档、encoder 的 version/revision。default preset 与现有成功的缓存结果保持有效。
