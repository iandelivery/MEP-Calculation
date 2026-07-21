- Simplified SLD preview for a PDB
- Typical floor, repetitive panel
- Conceptual analytical
- Match properties

## Calculation Tables

数据源 ：JSON 文件放在 `src-tauri/data/tables/`

```text
src-tauri/
└── src/
    └── data/
        └── tables/
```

编译嵌入 ：用 `nclude_str!` 零运行时 I/O

Example:

```rust
use std::sync::LazyLock;

// 编译时嵌入，零文件 I/O
static DEMAND_FACTOR_JSON: &str = include_str!("../data/tables/demand-factor.json");
static AMPACITY_JSON: &str = include_str!("../data/tables/ampacity.json");

// 首次访问时解析，之后常驻内存
static DEMAND_FACTOR_TABLE: LazyLock<DemandFactorTable> = LazyLock::new(|| {
    serde_json::from_str(DEMAND_FACTOR_JSON).expect("invalid demand-factor.json")
});

static AMPACITY_TABLE: LazyLock<AmpacityTable> = LazyLock::new(|| {
    serde_json::from_str(AMPACITY_JSON).expect("invalid ampacity.json")
});
```

类型化查询接口 ：强类型 enum 作 key，不暴露字符串

Example:

```rust
impl DemandFactorTable {
    pub fn get_kx(
        &self,
        load_type: SldCircuitType,   // enum: Lighting, Socket, Motor...
        count_range: u32,            // 设备数量区间
    ) -> f64 { ... }
}

impl AmpacityTable {
    pub fn get_ampacity(
        &self,
        wire_material: WireMaterial,     // Copper | Aluminum
        insulation: InsulationType,       // 90°C | 75°C
        cross_section: f64,              // mm²
        installation: InstallationType,  // 敷设方式
    ) -> f64 { ... }
}
```

构建时校验表格完整性，避免运行时才暴露数据错误

Example:

```rust
// build.rs
fn main() {
    let tables = ["demand-factor", "ampacity", "breaker-rating", "conduit-fill"];
    for t in &tables {
        let path = format!("src/data/tables/{t}.json");
        let content = std::fs::read_to_string(&path).unwrap();
        serde_json::from_str::<serde_json::Value>(&content)
            .unwrap_or_else(|e| panic!("Invalid {t}.json: {e}"));
    }
}
```

## Global Calculation Setting

### Three phase power percentage in a load

Reduce neutral when exceed threshold.

### Motor Direct Start Threshold

Below: direct 
Above: delta wye

## Utility Feature

- 按照阈值设置delta wye或者direct start的load classification
- 根据关系表自动设置电路的参数
