# PanelSlot

配电箱内一个回路位（slot），对应 Revit 面板中的一个极位。

- index: u32（slot 序号，从 1 开始）
- phase: PhaseAssignment
  - A（A 相 / L1）
  - B（B 相 / L2）
  - C（C 相 / L3）
  - N（零线位，不承载相电流）
  - PE（接地保护位）
- circuit_id: Option<String>（接入的 Circuit ID，None = 空位/备用）
- is_spare: bool（备用位，有断路器但无出线）

## Phase Assignment Rules

三相面板中，slot 按 A-B-C-A-B-C 循环分配相位：

```
index:  1  2  3  4  5  6  7  8  9 ...
phase:  A  B  C  A  B  C  A  B  C ...
```

单相面板所有 slot 均为 A 相（或手动指定）。

## Three-Phase Balancing

从所有已接 Circuit 的负荷按 slot.phase 聚合：

```
load_a = Σ Circuit.apparent_load  WHERE slot.phase = A
load_b = Σ Circuit.apparent_load  WHERE slot.phase = B
load_c = Σ Circuit.apparent_load  WHERE slot.phase = C
max_imbalance = max(load_a, load_b, load_c) - min(load_a, load_b, load_c)
imbalance_ratio = max_imbalance / avg(load_a, load_b, load_c)
```

依据 JGJ 16 §3.1.7，不平衡度不宜超过 15%（三相四线制）。
