## Git 分支管理

由于本项目采用Mono-repo的desktop app，不涉及联网服务，因此采用轻量级的Trunk-Based Development分支管理。Github项目如果保持private，就无法应用任何ruleset，因此需要手动管理分支。

命名采用kebab-case。

### 分支分类

|**分支名称**|**准入权限**|**描述**|
|---|---|---|
|`main`|**受保护分支**。禁止任何人直接 commit 或 push 。|存放经过严格测试、随时可以打包发布的稳定生产代码 。|
|`feature/*`|开发者自由创建 。|功能开发分支（如 `feature/fe-tree-view`） 。从 `main` 切出，完成后通过 Pull Request (PR) 合并回 `main`。|
|`fix/*`|开发者自由创建 。|修复开发/测试阶段发现的 Bug。|
|`hotfix/*`|开发者自由创建 。|已发布稳定版本致命缺陷|
|`refactor/*`|开发者自由创建 。|重构、代码清理，无用户可见改动|
|`test/*`|开发者自由创建 。|单元 / E2E 测试、Tauri 测试流水线改造|
|`doc/*`|开发者自由创建 。|文档分支。|

*feature分支:

- 纯前端任务：feature/fe-功能名 或 fix/fe-缺陷名
- 纯 Rust 任务：feature/be-功能名 或 fix/be-缺陷名
- 跨前后端联动任务：feature/功能名（无需前缀）

### Git Commit

已经配置好对应的agent skill。

类型:

- feature: 新功能
- fix: 修复 Bug 
- docs: 文档变更（如修改本规范或架构文档） 
- style: 代码格式调整（不影响业务逻辑的空格、分号等） 
- refactor: 重构（既不是新功能也不是修 Bug 的代码变动） 
- chore: 构建过程或辅助工具的变动（如更新依赖、配置 GitLab CI/CD） 

格式：

`<type>(<scope>): <subject>`

示例:

- feat(backend): implement topological sorting for double supply nodes 
- fix(frontend): resolve shadow node click event read-only status error 
- docs(common): update API definition for save_topology command

### Pull Request (PR)

- **强制 Reviewer**：单人开发完成后，必须指派另一位工程师作为 PR 的 `Reviewer`。

描述模板：

```markdown
## Description

## Type of Change
- [ ] `feat`: A new feature for the application
- [ ] `fix`: A bug fix (UI glitch, calculation error, panic)
- [ ] `refactor`: A code change that neither fixes a bug nor adds a feature
- [ ] `chore`: Updating build tasks, package dependencies, or tool configurations
- [ ] `docs`: Documentation changes only

## Scope of Changes
- **Frontend (`src/`)**: - **Backend (`src-tauri/`)**: - **IPC / Data Bridges**: ---

## Local Testing & Verification Guide
> **Mandatory**: As a standalone desktop app, this PR **MUST** be pulled and tested locally before approval. 

### 1. Verification Steps
1. Run `pnpm install` and launch the app via `pnpm tauri dev`.
2. 
3. 

### 2. Expected Results & Performance Indicators
- **UI Responsiveness**: The frontend UI remains fluid (**60 FPS**, non-blocking) during heavy electrical/geometric computations.
- **Backend Performance**: Rust calculation completes within reasonable execution time (check terminal benchmark logs).
- **Data Persistence**: Saving and loading local project files (`.json`) work perfectly with no data loss.

---

## Self-Review Checklist
*Before requesting a review, please ensure you have checked all the following:*
- [ ] **IPC Command Alignment**: Tauri `invoke` names and argument key names are **strictly identical** (case-sensitive) to the Rust command definitions.
- [ ] **Serialization Naming**: All structs passing through the IPC boundary use `#[serde(rename_all = "camelCase")]`. Unit enums and structured enums select tagging strategies according to the §2 specification.
- [ ] **Type Code Generation**: If any cross-IPC types were modified, `pnpm generate-types` has been run and the generated `.ts` files have been committed.
- [ ] **DAG Integrity**: If topology-related types were modified, they must pass cycle detection after deserialization; DAG serialization complies with the §4 specification.
- [ ] **Backward Compatibility**: New enum variants are appended to the end—do not rename or delete existing variants. Any changes to the persistence file's `schemaVersion` must be accompanied by a migration function.
- [ ] **Lockfile Protection**: Run `git status` to confirm that `package-lock.json` and `Cargo.lock` have not been accidentally modified by the AI agent.
- [ ] **Error Handling**: Boundary cases (such as negative loads, self-intersecting polygons, or cyclic references) must return `Result::Err`. The use of `panic!` is strictly prohibited.
- [ ] **Standards Citation**: Any newly added or modified calculation formulas and coefficient tables must cite the corresponding national standard (GB) clauses in the code comments.
```

## Project Structure

```text
tauri-vue-app/
├── src/                    # Vue frontend source code
│   ├── components/         # Reusable Vue components
│   │   └── TitleBar.vue   # Custom title bar component
│   ├── layouts/           # Layout components
│   │   └── MainLayout.vue # Main application layout
│   ├── views/             # Page components
│   │   ├── HomeView.vue   # Home page
│   │   └── SettingsView.vue # Settings page
│   ├── utils/             # Utility functions
│   │   ├── i18n.ts        # Internationalization setup
│   │   ├── settings.ts    # Settings management
│   │   └── theme.ts       # Theme switching utilities
│   ├── locales/           # Translation files
│   │   ├── en-US.ts       # English translations
│   │   └── zh-CN.ts       # Chinese translations
│   ├── router/            # Vue Router configuration
│   │   └── index.ts       # Router setup
│   ├── assets/            # Static assets
│   │   └── main.css       # Global styles
│   ├── App.vue            # Root component
│   └── main.ts            # Vue app entry point
├── src-tauri/             # Rust backend source code
│   ├── src/
│   │   ├── main.rs        # Tauri app entry point
│   │   └── lib.rs         # Main Rust library
│   ├── icons/             # App icons
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
├── public/                # Public assets
├── package.json           # Node.js dependencies
├── vite.config.ts         # Vite configuration
├── tailwind.config.ts     # Tailwind CSS configuration
├── tsconfig.json          # TypeScript configuration
└── README.md              # This file
```

## Frontend (Vue3)

- Pinia
- Tailwind CSS v4
- DaisyUI
- Heroicons
- i18n: Chinese (zh-CN) by default, auto translated English (en-US)
- Theme switching

### Style Guide

https://vuejs.org/style-guide/

## 复杂数据类型的契约映射规范

定义 Rust 后端、TypeScript 前端、Tauri IPC 桥接层之间的契约约束。

### 1. 命名规范三端对齐

| 层级 | 命名风格 | 示例 | 备注 |
|---|---|---|---|
| Rust struct / enum 名 | PascalCase | `ExampleStruct` | Rust 惯例 |
| Rust 字段名 | snake_case | `rated_power` | Rust 惯例 |
| serde 序列化字段 | camelCase | `ratedPower` | 由 `rename_all` 保证 |
| TypeScript 类型名 | PascalCase | `ExampleStruct` | 与 Rust 同名 |
| TypeScript 字段名 | camelCase | `ratedPower` | 与 serde 对齐 |
| 持久化 `.json` 文件 | camelCase | `ratedPower` | 与 IPC 一致 |

所有跨 IPC 的 Rust struct/enum **必须**标注 `#[serde(rename_all = "camelCase")]`。

### 2. Enum Tagging 策略

serde 的默认 externally-tagged 表示对 TypeScript 判别联合不友好，必须按变体是否携带数据采用两种策略：

**(a) Unit Enum（无负载数据）**——序列化为纯字符串：

```rust
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExampleUnitEnum {
    VariantA,
    VariantB,
    VariantC,
}
```

序列化为 `"variantA"`，TS 侧为联合字符串字面量：

```typescript
export type ExampleUnitEnum = "variantA" | "variantB" | "variantC";
```

**(b) Structured Enum（带负载数据）**——使用内部 tag，序列化为 `{ type, ... }` 平铺对象：

```rust
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ExampleStructuredEnum {
    VariantA { field_one: f64, field_two: String },
    VariantB { field_three: bool },
}
```

序列化为 `{ "type": "variantA", "fieldOne": 1.0, "fieldTwo": "x" }`，TS 侧判别联合天然对齐：

```typescript
export type ExampleStructuredEnum =
  | { type: "variantA"; fieldOne: number; fieldTwo: string }
  | { type: "variantB"; fieldThree: boolean };
```

> **规则**：当变体需要附带数据时，禁止使用外部 tag（`{"variantA": {...}}`），禁止使用 `content` 包装（`{"type": "variantA", "data": {...}}`），统一使用内部 tag 平铺。

### 3. 零手工对齐：TypeScript 类型代码生成

手写 `#[serde(rename_all = "camelCase")]` 加上同步手写 TS 类型在十几个枚举规模下已经不可持续。**强制**采用代码生成：

- **推荐方案**：`tauri-specta` —— 直接从 `#[tauri::command]` 注解生成完整 TS SDK，同时覆盖 command 函数签名与参数/返回值类型，**真正做到 IPC 零手工对齐**。
- **备选方案**：`ts-rs` —— 在 struct/enum 上加 `#[derive(TS)]` 生成 `.ts` 文件，更轻量但不覆盖 IPC command。

要求：

- 所有跨 IPC 的 struct / enum / command 必须在 `pnpm generate-types`（或同等脚本）下重新生成 `.ts` 文件并随 PR 一并提交。
- 禁止 PR 中出现"Rust 字段已修改但 `.ts` 未更新"的情况。
- 生成的 `.ts` 文件放在 `src/types/bindings/` 下，不允许手编辑。

### 4. DAG 拓扑序列化规范

本项目通过有向无环图（DAG）建模双电源切换配电箱等网状供电逻辑，序列化必须规范化：

- **节点**：扁平数组，每节点 `id: string`（UUID v4）+ 业务字段。
- **边**：独立数组 `{ from: string, to: string, ... }`，与节点解耦。
- **禁止嵌套**：不用 parent-child 树形结构表达节点关系（DAG 一个节点可有多个上游，树形无法表达）。
- **反序列化校验**：加载 `.json` 时**必须**做环检测（拓扑排序），发现 cycle 返回 `Result::Err`，禁止 `panic!`。
- **幂等性**：相同拓扑多次保存生成的 `.json` 在语义上等价（节点/边顺序允许差异，但 `id` 集合必须稳定）。

### 5. 持久化文件版本控制

`.json` 项目文件必须包含 `"schemaVersion": "<semver>"` 字段，例如：

```json
{ "schemaVersion": "0.1.0", "nodes": [...], "edges": [...] }
```

- 旧版本解析失败时返回明确的迁移错误，提示用户备份。
- 重大字段变更必须通过版本号 + 迁移函数实现，禁止"静默兼容"。
