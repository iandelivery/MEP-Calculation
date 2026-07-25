# 电气树状界面 API 文档

> 面向前端团队的树状界面数据交互接口规范。仅覆盖树状界面的基础数据交互，
> 不含复杂计算逻辑、数据统计分析、业务规则验证（详见各模块独立文档）。

## 1. 概述

### 1.1 架构

前端通过 Tauri `invoke` 调用后端命令，所有命令定义在
`src-tauri/src/electrical/commands/` 下。命令返回 `Result<T, String>`，
`Err` 携带人类可读的错误消息。

### 1.2 数据模型层级

电气系统是一个 DAG（有向无环图），树状视图将其展开为嵌套树：

```
Transformer (根节点)
└── Panel (内部节点)
    ├── Panel (子配电箱)
    │   └── Fixture (叶节点)
    └── Fixture (叶节点)
```

- **Transformer**：变压器，DAG 根节点，无父节点
- **Panel**：配电箱，内部节点，可挂子 Panel 或 Fixture
- **Fixture**：用电设备，叶节点，只能挂在 Panel 下
- **Circuit**：边，连接 Panel → Panel/Fixture，一条 Circuit 可连多个同类设备

### 1.3 命名约定

- Rust 参数 `snake_case` → Tauri 自动转 `camelCase` 供 JS 使用
- 所有序列化结构体带 `#[serde(rename_all = "camelCase")]`
- `nodeType` 使用内部标签（internal tag）枚举：`"transformer" | "panel" | "fixture"`

### 1.4 权限要求

当前为单机桌面应用，无多用户权限模型。所有命令要求**已打开项目**，
否则返回错误 `"no project open"`。

---

## 2. 错误处理

### 2.1 错误格式

所有命令的 `Err` 为 `String` 类型，直接携带错误消息：

```ts
// invoke 失败时 reject
{ message: "node not found: abc-123" }
```

### 2.2 错误码映射

后端使用 `TreeError` 枚举（`thiserror`），前端可按消息前缀分类处理：

| TreeError 变体 | 消息样例 | 前端建议处理 |
|----------------|---------|-------------|
| `NodeNotFound` | `node not found: {id}` | 刷新树或提示节点已删除 |
| `ParentNotFound` | `parent node not found: {id}` | 刷新树 |
| `TransformerCannotHaveParent` | `transformer cannot have a parent` | 禁止操作，拦截 UI |
| `FixtureParentMustBePanel` | `fixture can only be attached to a panel` | UI 校验父节点类型 |
| `TypeMismatch` | `node type mismatch: expected panel, found fixture` | 刷新节点数据 |
| `CycleDetected` | `cycle detected when moving node {id}` | 阻止移动并提示 |
| `ReorderMismatch` | `reorder list does not match existing children` | 刷新子节点列表 |
| `DagValidation` | `DAG validation failed: {detail}` | 提示并刷新 |
| `RefNotFound` | `reference data not found: {id}` | 刷新引用数据 |
| `SystemDefinedProtected` | `cannot modify system-defined reference data: {id}` | 禁止编辑 |
| `RefInUse` | `cannot delete: reference data is in use by {n} entities` | 提示被引用 |
| `CircuitNotFound` | `circuit not found: {id}` | 刷新回路列表 |
| `SlotAlreadyAssigned` | `slot {i} is already assigned to circuit {cid}` | 提示冲突 |
| `SlotIndexOutOfRange` | `slot index {i} out of range (max {m})` | UI 校验范围 |
| `CannotCloneTransformer` | `cannot clone a transformer (root node)` | 禁止操作 |

通用错误（非 `TreeError`）：
- `"no project open"` — 需先调用 `open_project` / `new_project`
- `"invalid json"` / `"request does not match envelope"` — 仅 CLI 协议

---

## 3. 树状核心 API（CRUD + 层级操作）

### 3.1 `get_tree` — 获取完整树

获取当前项目的完整嵌套树结构，用于初始化树状组件。

**请求**
```ts
invoke('get_tree')
```
无参数。

**响应** `Vec<TreeNode>`
```jsonc
[
  {
    "nodeType": "transformer",
    "id": "t1-uuid",
    "name": "1#变压器",
    "mark": "T1",
    "children": [
      {
        "nodeType": "panel",
        "id": "p1-uuid",
        "name": "总配电柜",
        "mark": "P1",
        "children": [
          {
            "nodeType": "fixture",
            "id": "f1-uuid",
            "name": "空调机组",
            "mark": null,
            "children": []
          }
        ]
      }
    ]
  }
]
```

**说明**
- `mark` 为 `null` 表示无标识（Fixture 通常无 mark）
- `children` 始终为数组，叶节点为 `[]`
- 大型项目建议改用 `get_panel_direct_children` 懒加载

---

### 3.2 `get_node` — 获取节点完整数据

按 ID 获取节点的完整实体数据（含所有业务字段）。

**请求**
```ts
invoke('get_node', { nodeId: "p1-uuid" })
```

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 节点 UUID |

**响应** `NodeData`（带 `nodeType` 内部标签的扁平对象）

Transformer 示例：
```jsonc
{
  "nodeType": "transformer",
  "id": "t1-uuid",
  "name": "1#变压器",
  "mark": "T1",
  "loadCalc": { /* LoadCalculation */ },
  "phaseInfo": { /* PhaseInfo */ },
  "rating": { /* Rating */ }
}
```

Panel 示例：
```jsonc
{
  "nodeType": "panel",
  "id": "p1-uuid",
  "name": "总配电柜",
  "mark": "P1",
  "type": "switchgear",
  "supplyMode": "threePhase",
  "isManualOverride": false,
  "loadCalc": { /* LoadCalculation */ },
  "phaseInfo": { /* PhaseInfo */ },
  "rating": { /* Rating */ },
  "surgeProtector": null,
  "slots": [ /* PanelSlot[] */ ],
  "maxSlotCount": 24,
  "repeatCount": 1
}
```

Fixture 示例：
```jsonc
{
  "nodeType": "fixture",
  "id": "f1-uuid",
  "name": "空调机组",
  "category": "motor",
  "loadClassificationId": "lc-1",
  "loadClassificationIds": ["lc-1"],
  "loadCalc": { /* FixtureLoad */ }
}
```

**错误**
- `"no project open"`
- `"node not found: {nodeId}"`

---

### 3.3 `create_node` — 创建节点

创建新节点。Panel/Fixture 会自动创建连接父节点的 Circuit 边。
返回新节点 UUID。

**请求**
```ts
invoke('create_node', {
  req: {
    nodeType: "panel",
    parentId: "t1-uuid",
    name: "照明配电箱",
    mark: "AL1"
  }
})
```

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `req.nodeType` | `"transformer" \| "panel" \| "fixture"` | 是 | 节点类型 |
| `req.parentId` | `string \| null` | 条件必填 | Transformer 传 `null`；Panel/Fixture 必填父节点 ID |
| `req.name` | `string` | 是 | 节点名称 |
| `req.mark` | `string \| null` | 否 | 标识码 |

**响应** `string`（新节点 UUID）

**规则**
- Transformer：`parentId` 必须为 `null`
- Fixture：`parentId` 必须指向 Panel
- Panel：`parentId` 指向 Transformer 或 Panel

**错误**
- `"transformer cannot have a parent"`
- `"fixture can only be attached to a panel"`
- `"parent node not found: {parentId}"`

---

### 3.4 `update_node` — 更新节点

全字段补丁更新，仅 `Some` 字段被应用，`None` 字段保留原值。

**请求**
```ts
invoke('update_node', {
  nodeId: "p1-uuid",
  patch: {
    nodeType: "panel",
    name: "总配电柜(改)",
    maxSlotCount: 36
  }
})
```

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 目标节点 ID |
| `patch` | `PatchNode` | 是 | 带 `nodeType` 标签的补丁对象 |

**PatchNode 各类型字段**

Transformer：
| 字段 | 类型 | 说明 |
|------|------|------|
| `name` | `string?` | 名称 |
| `mark` | `string?` | 标识 |
| `loadCalc` | `LoadCalculation?` | 负荷计算数据 |
| `phaseInfo` | `PhaseInfo?` | 相位信息 |
| `rating` | `Rating?` | 额定值 |

Panel：
| 字段 | 类型 | 说明 |
|------|------|------|
| `name` | `string?` | 名称 |
| `mark` | `string?` | 标识 |
| `type` | `PanelType?` | 配电箱类型 |
| `supplyMode` | `PanelSupplyMode?` | 供电方式 |
| `isManualOverride` | `boolean?` | 是否手动覆盖计算结果 |
| `loadCalc` | `LoadCalculation?` | 负荷计算 |
| `phaseInfo` | `PhaseInfo?` | 相位 |
| `rating` | `Rating?` | 额定值 |
| `surgeProtector` | `SurgeProtector?` | 浪涌保护器 |
| `slots` | `PanelSlot[]?` | 插槽配置 |
| `maxSlotCount` | `number?` | 最大插槽数 |
| `repeatCount` | `number?` | 重复数量 |

Fixture：
| 字段 | 类型 | 说明 |
|------|------|------|
| `name` | `string?` | 名称 |
| `category` | `FixtureType?` | 设备类型 |
| `loadClassificationId` | `string?` | 负荷分类 ID |
| `loadCalc` | `FixtureLoad?` | 负荷数据 |
| `loadClassificationIds` | `string[]?` | 多分类 ID 列表 |

**响应** `void`

**错误**
- `"node not found: {nodeId}"`
- `"node type mismatch: expected {expected}, found {found}"`

---

### 3.5 `delete_node` — 级联删除节点

删除节点及其所有后代（递归删除子 Panel、Fixture 及关联 Circuit）。

**请求**
```ts
invoke('delete_node', { nodeId: "p1-uuid" })
```

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 目标节点 ID |

**响应** `void`

**说明**
- 删除 Panel 会级联删除其下所有子节点
- 删除 Transformer 会清空整棵子树
- 关联的 Circuit 边一并删除

**错误**
- `"node not found: {nodeId}"`

---

### 3.6 `move_node` — 移动节点

将节点移动到新父节点下（更新 Circuit 边的 `sourcePanelId`）。

**请求**
```ts
invoke('move_node', {
  nodeId: "p1-uuid",
  newParentId: "t2-uuid"
})
```

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 待移动节点 ID |
| `newParentId` | `string` | 是 | 新父节点 ID |

**响应** `void`

**规则**
- Transformer 不可移动（根节点）
- Fixture 的新父节点必须是 Panel
- 检测循环：不能移动到自己的后代下

**错误**
- `"cycle detected when moving node {nodeId}"`
- `"transformer cannot have a parent"`
- `"fixture can only be attached to a panel"`

---

### 3.7 `reorder_children` — 重排子节点

调整某父节点下子节点的显示顺序。

**请求**
```ts
invoke('reorder_children', {
  parentId: "p1-uuid",
  orderedIds: ["f2-uuid", "f1-uuid", "p2-uuid"]
})
```

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `parentId` | `string` | 是 | 父节点 ID |
| `orderedIds` | `string[]` | 是 | 完整子节点 ID 列表（按新顺序） |

**响应** `void`

**规则**
- `orderedIds` 必须包含该父节点的**所有**直接子节点，不多不少
- 顺序决定 `circuits` 数组中的排列

**错误**
- `"reorder list does not match existing children"`

---

## 4. 树状导航 API

### 4.1 `get_node_path` — 获取面包屑路径

返回从根（Transformer）到目标节点的有序路径，用于面包屑导航。

**请求**
```ts
invoke('get_node_path', { nodeId: "f1-uuid" })
```

**响应** `Vec<TreeNode>`（根在前，目标在末尾）
```jsonc
[
  { "nodeType": "transformer", "id": "t1", "name": "1#变压器", "mark": "T1", "children": [] },
  { "nodeType": "panel", "id": "p1", "name": "总配电柜", "mark": "P1", "children": [] },
  { "nodeType": "fixture", "id": "f1", "name": "空调机组", "mark": null, "children": [] }
]
```

**错误**
- `"node not found: {nodeId}"`

---

### 4.2 `search_nodes` — 搜索节点

按名称或标识模糊搜索（不区分大小写），最多返回 100 条。

**请求**
```ts
invoke('search_nodes', { query: "空调" })
```

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `query` | `string` | 是 | 搜索关键词 |

**响应** `Vec<NodeData>`（匹配节点的完整数据）

**说明**
- 匹配 `name` 或 `mark` 字段
- 跨所有节点类型搜索
- 结果上限 100 条，建议前端做关键词长度限制

---

### 4.3 `get_panel_direct_children` — 获取面板直接子节点

懒加载某 Panel 的直接子节点（不递归到子 Panel 内部）。

**请求**
```ts
invoke('get_panel_direct_children', { panelId: "p1-uuid" })
```

**响应** `PanelDirectChildren`
```jsonc
{
  "panels": [ /* Panel[] — 直接子配电箱 */ ],
  "fixtures": [ /* ElectricalFixture[] — 直接挂载设备 */ ]
}
```

**适用场景**
- 大型项目树懒加载
- Panel 详情页子节点列表

**错误**
- `"node not found: {panelId}"`

---

## 5. 项目概览 API

### 5.1 `get_project_summary` — 项目摘要

返回项目级统计摘要，用于状态栏/仪表盘。

**请求**
```ts
invoke('get_project_summary')
```

**响应** `ProjectSummary`
```jsonc
{
  "schemaVersion": "0.1.0",
  "transformerCount": 2,
  "panelCount": 15,
  "fixtureCount": 120,
  "circuitCount": 80,
  "loadClassificationCount": 8,
  "wireTypeCount": 5,
  "conduitTypeCount": 3,
  "cableTrayTypeCount": 2,
  "totalPe": 450.5
}
```

| 字段 | 类型 | 说明 |
|------|------|------|
| `schemaVersion` | `string` | 项目 schema 版本 |
| `transformerCount` | `number` | 变压器数 |
| `panelCount` | `number` | 配电箱数 |
| `fixtureCount` | `number` | 设备数 |
| `circuitCount` | `number` | 回路数 |
| `loadClassificationCount` | `number` | 负荷分类数 |
| `wireTypeCount` | `number` | 导线类型数 |
| `conduitTypeCount` | `number` | 导管类型数 |
| `cableTrayCount` | `number` | 桥架类型数 |
| `totalPe` | `number` | 所有设备功率总和 (kW) |

---

## 6. 数据类型参考

### 6.1 `NodeType`

```ts
type NodeType = "transformer" | "panel" | "fixture"
```

### 6.2 `TreeNode`（轻量树节点）

```ts
interface TreeNode {
  nodeType: NodeType
  id: string
  name: string
  mark: string | null
  children: TreeNode[]
}
```

### 6.3 `NodeData`（完整节点数据）

带 `nodeType` 内部标签的联合类型，字段因类型而异。
详见 [3.2 `get_node`](#32-get_node--获取节点完整数据) 响应示例。

### 6.4 `CreateNodeRequest`

```ts
interface CreateNodeRequest {
  nodeType: NodeType
  parentId: string | null  // null 仅用于 transformer
  name: string
  mark: string | null
}
```

### 6.5 `PatchNode`

带 `nodeType` 内部标签的可选字段联合类型：
```ts
type PatchNode =
  | { nodeType: "transformer"; name?: string; mark?: string; loadCalc?: LoadCalculation; phaseInfo?: PhaseInfo; rating?: Rating }
  | { nodeType: "panel"; name?: string; mark?: string; type?: PanelType; supplyMode?: PanelSupplyMode; isManualOverride?: boolean; loadCalc?: LoadCalculation; phaseInfo?: PhaseInfo; rating?: Rating; surgeProtector?: SurgeProtector; slots?: PanelSlot[]; maxSlotCount?: number; repeatCount?: number }
  | { nodeType: "fixture"; name?: string; category?: FixtureType; loadClassificationId?: string; loadCalc?: FixtureLoad; loadClassificationIds?: string[] }
```

---

## 7. 前端集成示例

### 7.1 初始化树（全量加载）

```ts
import { invoke } from '@tauri-apps/api/core'

const tree = await invoke<TreeNode[]>('get_tree')
// 直接喂给 el-tree / ant-tree / vue-tree 等
```

### 7.2 懒加载子节点

```ts
// 首次只加载根
const roots = await invoke<TreeNode[]>('get_tree')

// 展开节点时加载直接子节点
async function onExpand(panelId: string) {
  const { panels, fixtures } = await invoke<PanelDirectChildren>(
    'get_panel_direct_children',
    { panelId }
  )
  // 合并到树节点 children
}
```

### 7.3 面包屑导航

```ts
const path = await invoke<TreeNode[]>('get_node_path', { nodeId: clickedId })
// path[0] = root, path[last] = current
```

### 7.4 创建子节点

```ts
const newId = await invoke<string>('create_node', {
  req: {
    nodeType: 'fixture',
    parentId: currentPanelId,
    name: '新设备',
    mark: null,
  }
})
// 用 newId 刷新树或局部插入
```

### 7.5 拖拽移动节点

```ts
try {
  await invoke('move_node', {
    nodeId: draggedId,
    newParentId: targetId,
  })
} catch (e) {
  // e.message 可能是 "cycle detected..." 或 "fixture can only be attached to a panel"
  showToast(e.message)
}
```

---

## 8. 兼容性说明

### 8.1 主流树组件数据需求

| 框架/组件 | 数据格式 | 对应 API |
|-----------|---------|---------|
| Element Plus `el-tree` | 嵌套 `children` 数组 | `get_tree` 直接可用 |
| Ant Design `Tree` | 嵌套 `children` 数组 | `get_tree` 直接可用 |
| Vue Tree (`vue3-tree`) | 嵌套 `children` 数组 | `get_tree` 直接可用 |
| 虚拟滚动树 | 扁平 `parentId` 列表 | `get_panel_direct_children` + 自行扁平化 |

`TreeNode` 结构（`id` + `children`）兼容上述所有嵌套型树组件。
字段映射建议：
- `nodeType` → 图标/样式 class
- `mark` → 副标题或 tooltip
- `children` → 子节点数组

### 8.2 字段命名

所有 IPC 字段使用 `camelCase`，与 JS/TS 惯例一致，无需额外转换。

---

## 9. 不在本期范围

以下功能已实现但**不属于树状界面基础数据交互**，详见各自独立文档：

| 功能 | 命令 | 说明 |
|------|------|------|
| 回路编辑 | `get_circuit` / `get_circuits_by_panel` / `update_circuit` | Circuit 实体级操作 |
| 引用数据管理 | `create_ref` / `update_ref` / `delete_ref` / `get_refs_by_type` | 负荷分类/导线类型 CRUD |
| 插槽管理 | `assign_slot` / `unassign_slot` / `get_panel_slot_overview` | Panel 插槽分配 |
| 相序平衡 | `get_phase_balance` | 三相不平衡度计算 |
| 子树克隆 | `clone_subtree` | 深拷贝子树（典型楼层场景） |
| 批量删除 | `batch_delete_nodes` | 批量级联删除 |
| 项目校验 | `validate_project` / `enrich_derived_fields` | DAG 完整性与派生字段 |
| 负荷计算 | `calc_panel` / `calc_load_classification` | 计算引擎 |
| 选型 | `select_rating` / `select_wire_size` | 额定值/导线选型 |
