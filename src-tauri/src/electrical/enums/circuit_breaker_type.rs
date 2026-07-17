use serde::{Deserialize, Serialize};

/// 回路开关类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CircuitBreakerType {
    /// 断路器-带隔离
    BreakerWithIsolator,
    /// 断路器-带漏电保护
    BreakerWithLeakageProtection,
    /// 断路器
    Breaker,
    /// 断路器-带漏电保护隔离
    BreakerWithLeakageProtectionAndIsolator,
    /// 负载开关-带隔离
    LoadSwitchWithIsolator,
    /// 负载开关
    LoadSwitch,
    /// 隔离开关
    IsolatorSwitch,
    /// 接触器
    ContactorSwitch,
    /// 熔断式开关
    FuseSwitch,
    /// 无
    None,
}
