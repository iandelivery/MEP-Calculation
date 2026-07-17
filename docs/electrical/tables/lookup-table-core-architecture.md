# Lookup Tables — Code Architecture

标准查表数据的后端架构设计。这些数据来自国标，编译嵌入二进制，用户不可见不可编辑。

## 目录结构

```
src-tauri/
├── src/
│   ├── lib.rs
│   ├── tables/                        ← 查表模块
│   │   ├── mod.rs                     ←   公共接口 + LazyLock 初始化
│   │   ├── wire_size.rs               ←   导线截面选型表
│   │   ├── ampacity.rs               ←   载流量表 (future)
│   │   ├── demand_factor.rs          ←   需要系数表 (future)
│   │   └── breaker_rating.rs         ←   断路器额定序列 (future)
│   ├── calc/                          ← 计算引擎 (future)
│   │   ├── mod.rs
│   │   ├── load_calc.rs
│   │   └── wire_selection.rs
│   └── commands/                      ← Tauri commands (future)
│       ├── mod.rs
│       └── calc_commands.rs
├── data/
│   └── tables/                        ← JSON 数据源 (编译时嵌入)
│       ├── wire-size-calculation.json
│       ├── ampacity.json
│       └── demand-factor.json
└── build.rs                           ← 构建时校验 JSON 完整性
```

## 核心类型定义

### 1. Enum: WireSizeCalcMode

```rust
// src-tauri/src/tables/wire_size.rs

use serde::{Deserialize, Serialize};

/// 导线截面选型计算模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WireSizeCalcMode {
    /// 电机直接启动
    MotorDirect,
    /// 电机星三角启动
    MotorWyeDelta,
    /// 三相回路
    ThreePhase,
    /// 三相零线折减
    ThreePhaseNeutralReduced,
    /// 单相回路
    SinglePhase,
}
```

### 2. Row: WireSizeEntry

```rust
/// 导线截面选型表中的一行
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct WireSizeEntry {
    /// 微型断路器额定电流 (A)
    pub mcb_rating: u32,

    /// 导体截面 (mm²)
    pub conductor_cross_section: f64,

    /// 电缆根数
    pub cable_count: u32,

    /// 电缆规格描述 (如 "4x2.5")
    pub cable_spec: String,
}
```

### 3. Table: WireSizeCalcTable

```rust
use std::collections::HashMap;

/// 导线截面选型表，按 WireSizeCalcMode 分组
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct WireSizeCalcTable(HashMap<WireSizeCalcMode, Vec<WireSizeEntry>>);

impl WireSizeCalcTable {
    /// 根据 MCB 额定电流查选型结果
    /// 返回 mcb_rating >= 给定值 的第一行（向上取整选型）
    pub fn find_by_mcb_rating(
        &self,
        mode: WireSizeCalcMode,
        mcb_rating: u32,
    ) -> Option<&WireSizeEntry> {
        self.0.get(&mode)?
            .iter()
            .find(|entry| entry.mcb_rating >= mcb_rating)
    }

    /// 获取某模式下所有可选的 MCB 额定电流序列
    pub fn available_mcb_ratings(&self, mode: WireSizeCalcMode) -> Vec<u32> {
        self.0.get(&mode)
            .map(|entries| entries.iter().map(|e| e.mcb_rating).collect())
            .unwrap_or_default()
    }
}
```

### 4. Global Access: mod.rs

```rust
// src-tauri/src/tables/mod.rs

use std::sync::LazyLock;

pub mod wire_size;

use wire_size::WireSizeCalcTable;

// 编译时嵌入 JSON，零运行时 I/O
const WIRE_SIZE_CALC_JSON: &str =
    include_str!("../../data/tables/wire-size-calculation.json");

// 首次访问时解析，之后常驻内存
static WIRE_SIZE_CALC_TABLE: LazyLock<WireSizeCalcTable> = LazyLock::new(|| {
    serde_json::from_str(WIRE_SIZE_CALC_JSON)
        .expect("Failed to parse wire-size-calculation.json")
});

/// 导线截面选型表（全局只读访问）
pub fn wire_size_calc() -> &'static WireSizeCalcTable {
    &WIRE_SIZE_CALC_TABLE
}
```

## Tauri Command

前端不直接查表，通过 Command 获取计算/选型结果：

```rust
// src-tauri/src/commands/calc_commands.rs

use crate::tables::{wire_size::WireSizeCalcMode, wire_size_calc};

#[tauri::command]
pub fn select_wire_size(
    mode: WireSizeCalcMode,
    mcb_rating: u32,
) -> Option<WireSizeResult> {
    wire_size_calc()
        .find_by_mcb_rating(mode, mcb_rating)
        .map(|entry| WireSizeResult {
            conductor_cross_section: entry.conductor_cross_section,
            cable_count: entry.cable_count,
            cable_spec: entry.cable_spec.clone(),
        })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WireSizeResult {
    pub conductor_cross_section: f64,
    pub cable_count: u32,
    pub cable_spec: String,
}
```

## build.rs: 构建时校验

```rust
// src-tauri/build.rs

fn main() {
    validate_table::<serde_json::Value>(
        "wire-size-calculation",
        "src/data/tables/wire-size-calculation.json",
    );
    // 未来新增表格在此追加
}

fn validate_table<T: serde::de::DeserializeOwned>(name: &str, path: &str) {
    let content = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read {path}: {e}"));
    serde_json::from_str::<T>(&content)
        .unwrap_or_else(|e| panic!("Invalid {name} JSON: {e}"));
}
```

## JSON 数据源规范

当前 `wire-size-calculation.json` 使用 `PascalCase` key（`McbRating`），需与 Rust struct 的 `#[serde(rename_all = "PascalCase")]` 对齐。

未来新增表格的 JSON key 一律使用 **camelCase**，Rust struct 使用 `#[serde(rename_all = "camelCase")]`，与 team-standards.md 的契约映射规范一致。现有 `wire-size-calculation.json` 待迁移。

## 扩展模式：新增一张表

新增一张表只需 4 步：

1. 在 `data/tables/` 新增 JSON 文件
2. 在 `src/tables/` 新增 Rust 模块（enum + entry struct + table struct + impl）
3. 在 `tables/mod.rs` 添加 `include_str!` + `LazyLock`
4. 在 `build.rs` 添加校验

无需改前端代码，除非需要暴露新的 Tauri command。
