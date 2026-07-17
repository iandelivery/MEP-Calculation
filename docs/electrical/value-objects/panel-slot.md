# PanelSlot

配电箱内一个回路位（slot）。

- index: u32（slot 序号，从 1 开始）
- is_spare: bool

## Derived (not stored)

- phase ← f(panel.phase_info, index)
  - 三相面板：A-B-C 循环，即 `["A","B","C"][(index - 1) % 3]`
  - 单相面板：全部 A
- circuit_id ← 反查 Circuit where `circuit.start_slot_index <= index <= circuit.end_slot_index`
- is_occupied ← circuit_id.is_some()

## Phase Assignment Table (三相面板)

| index | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|---|---|---|---|
| phase | A | B | C | A | B | C | A | B | C |
| group | ← 1 → |   | ← 2 → |   | ← 3 → |   |

## Three-Phase Load Balance

```
load_a = Σ Circuit.sj  WHERE slot.phase = A AND slot.is_occupied
load_b = Σ Circuit.sj  WHERE slot.phase = B AND slot.is_occupied
load_c = Σ Circuit.sj  WHERE slot.phase = C AND slot.is_occupied
imbalance_ratio = (max - min) / avg
```

依据 JGJ 16 §3.1.7，三相四线制不平衡度不宜超过 15%。
