# Roadmap

以证据为准；阶段不等于完成时间，不要求全功能一次合并。

| 阶段 | 工作 | 退出条件 |
|---|---|---|
| P0 | 项目文档、固定官方 OKI 基线、现有项目审计 | 需求与来源清单；记录真实设备 KMI；独立基线构建 |
| P1 | Rust 协议类型、Feature Registry、只读 probe、测试 fixtures | schema 与错误状态测试；无 Root 环境可运行只读模拟测试 |
| P2 | Root Adapter、单一启动模块骨架 | 至少一个授权框架只读探测；多框架不存在时安全降级 |
| P3 | Nova 公开扩展逐项对齐 | 公开接口、权限边界、真实运行状态验证；隔离测试能力单独标注 |
| P4 | PatchNest 后端与 catalog | 已有后端适配；目标 ABI；受信模块的安全生命周期；LKM 独立验证 |
| P5 | VM / container / NTSYNC | 完整目标内核配置、KMI 证据；实际 guest/container smoke test |
| P6 | 调度与性能 | HMBIRD/SCX 分别构建；公平回退；原厂功能、功耗、延迟测试 |
| P7 | 内存 | ZRAM 参考组；memcomp/SDDC/ZMS 独立研究；压力、写回及 LMKD 测试 |
| P8 | 网络、存储、功耗 | 逐项编译与运行测试；保留原厂保护 |
| P9 | WebUI、CLI、SDK | 离线 UI、真实 capability 状态、确认及事务、第三方 API 合约 |
| P10 | 发布 | 目标设备真机测试、恢复路径、可复现构建、签名及发布说明 |

P1、P2 的只读用户态开发可以与内核基线并行。禁止以宿主测试代替 Kbuild 或真机测试。KPM 及内核实验后端独立，不阻塞正常控制模块。每阶段以小 PR 和测试报告推进。GitHub Actions 优先；完整内核构建必要时使用 CircleCI。发布之前明确具体许可证。


## Charon 研发规范（2026-12-07 制定，2026-12-31 更新）
以 [CHARON_PLAN.md](CHARON_PLAN.md) 为新增跨工程规划，[COMPATIBILITY.md](COMPATIBILITY.md) 为冲突及证据门禁，[BENCHMARKS.md](BENCHMARKS.md) 为验收；与历史规划冲突时采用更严格的安全/兼容约束。均为规划，真实进度见 STATUS.md；不改变现有 P0–P10 编号或版本。2026-12-31 更新：双线（6.6 稳定线 + 6.18 Charon-Next 线）同步同表管理，阶段表新增当前状态列。

## NPU research track (2026-12-09 scope clarification)
NPU remains an explicit planned workstream for both 6.6 and 6.18, not excluded or frozen, and not a prerequisite for basic daily-use builds. Preserve existing CRE/CHS/CEP/CMR requirements: SM8750 Hexagon/HTP and QNN compatibility, on-demand runtime, model quantization, video interpolation and spatial super-resolution first, then authorized per-game integration, CPU/GPU/NPU frame coordination, DMA-BUF/AHardwareBuffer/fence synchronization, thermal/energy budgeting, fallback and independent benchmarking. Existing ANVIL/GSR/RIFE candidates remain research inputs, not device-validated capabilities. No promise of global frame generation or arbitrary CPU-to-NPU migration. Report implementation, build and device evidence separately; NPU tasks do not block other subsystem work.
