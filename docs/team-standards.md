## Git 分支管理

由于本项目采用Mono-repo的desktop app，不涉及联网服务，因此采用轻量级的Trunk-Based Development分支管理。Github项目如果保持private，就无法应用任何ruleset，因此需要手动管理分支。

命名采用kebab-case。

### 分支分类

|**分支名称**|**准入权限**|**描述**|
|---|---|---|
|`main`|**受保护分支**。禁止任何人直接 commit 或 push 。|存放经过严格测试、随时可以打包发布的稳定生产代码 。|
|`feature/*`|开发者自由创建 。|功能开发分支（如 `feature/fe-tree-view`） 。从 `main` 切出，完成后通过 Pull Request (PR) 合并回 `main` 。|
|`fix/*`|开发者自由创建 。|修复开发/测试阶段发现的 Bug 。|
|`doc/*`|开发者自由创建 。|文档分支 。|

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

- [ ] **IPC Command Alignment**: Tauri `invoke` names and argument keys match the Rust commands exactly (Case-sensitive).
- [ ] **Serialization & Macro**: All Rust structs transferred across the bridge are decorated with `#[serde(rename_all = "camelCase")]`.
- [ ] **Backward Compatibility**: Verified that the new code does not break the parsing of older `.json` saved project files.
- [ ] **Lockfile Protection**: Checked `git status` to ensure `package-lock.json` or `Cargo.lock` hasn't been accidentally polluted or altered by AI agents.
- [ ] **Error Handling**: Edge cases (e.g., negative loads, self-intersecting polygons) return graceful `Result::Err` rather than causing a Rust `panic!`.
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

