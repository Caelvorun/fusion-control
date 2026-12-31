# Charon — 研发规范（2026-12-07 制定，2026-12-31 更新）
状态：用户确认的研发路线；不是功能实现报告。版本保持 0.1.0-dev。目标 PJZ110 / SM8750 / ARM64 / 4K / ColorOS 17；其他设备仅在证据支持时扩展。

> 2026-12-31 变更摘要：基线改为双线同步现状（6.6 稳定线 + 6.18 Charon-Next 线同表管理，用户 2026-12-31 确认两线同步）；Root 段按五家管理器实际接入状态重写；阶段表新增「当前状态」列；修正过时候选（ReSukiSU 已更名 BakaSU、SukiSU Ultra 已更名 Nova、APatch/FolkPatch 内核上限 6.12 不适用 6.18）；记录上游水位（JlANBA r11 6.18.71、palazik test-102 6.18.70、ACK android17-6.18 官方 GKI 2026-12 分支为 6.18.39）。状态标注区分接入 / 编出 / 实机验；实机验证全部未做，等用户确认 ROM 与回退。原有安全约束与阶段编号不变。

## 双线基线（2026-12-31）
两条线同步推进、同表管理，不互相替代厂商模块：
- **6.6 稳定线**：OnePlusOSS 6.6.118 `e1b346b6b4f4096eb342ae3684838a942fd6f6c4` 固定 OEM 基线，保留一加 13 vendor/firmware 配对；6.6.163+ 仍是前向兼容目标，不是当前基线。
- **6.18 Charon-Next 线**（Caelvorun/charon-kernel-next）：ACK `android17-6.18` 6.18.68。`main@3c34b8e95e` 为干净基线 + AK3 组装线 + bootchain/AVB 门禁 + OTA 审计；`exp/op13-61868-native-susfs@56b25cb0c8` 已编入原生 SUSFS + NOMOUNT + 风驰 HMBird II + memcomp（LZ4 默认），CI 绿、boot 产物已编，**未实机验**。三 pin 冻结：JlANBA `dee6b61e` / SUSFS `ddea280` / tiann KernelSU `861089b`；pin 升级 PR #22 CI 绿、保留未合并。SukiSU Nova built-in + KPM 走独立分支 `exp/op13-61868-sukisu-nova`（PR #23 已合并；与原生 SUSFS 补丁 8 文件冲突，故不混线）。KernelSU-Next kg6 profile 已接入 AK3 组装线（PR #16）。
- **上游水位（2026-12-31 查）**：JlANBA/op13_kernel_6.18 main 已到 r11（6.18.71，`93fc00c6f8`）；palazik/op13_kernel_6.18 main test-102（6.18.70，`8fb2e624ad`，dev `27855602ad`）；ACK 官方 GKI `android17-6.18-2026-12` 分支版本 6.18.39（r6，2026-12-24），与本项目跟随的 `android17-6.18-lts` 点版本口径不同，引用时须分清。6.18.71 上游 test-103 在一加 13 bootloop，本项目 defer，不跟进。

## 架构和范围
6.6 线以 OnePlus OSS/OKI 为基础，目标 6.6.163+ 兼容 LTS；6.18 线以 ACK android17-6.18 为核心、选择性移植特性；不以版本号替代 ABI。保留原厂驱动、热保护、权限、固件、审计与安全恢复。CNA 是工程规范而非驻留组件：原生接口优先，用户态组件留在用户态，按需执行，可回退模块化部署，默认不直接修改 system/vendor。CCG 是全工程兼容性门禁，尚待实现自动检查。所有新增名字为内部工作名称，不是已实现产品。
- CPU：WALT/HMBIRD 原厂基线（风驰 HMBird II 已迁入 6.18 exp，已编未实机验）；SCX（sched_ext 已在 ACK 6.18 源码内，`CONFIG_SCHED_CLASS_EXT`，本项目未启用评估）、SLIM、BORE、EEVDF、EXT_GROUP_SCHED 独立候选；Shadow Tick、CASS、NAP、Cambyses、Reflex、Vorpal 等待公开源码审计。Oryon 拓扑/cache locality、IRQ、Uclamp、DVFS、Power HAL、AutoFDO/ThinLTO；不更名上游。
- 内存：ZRAM/Writeback 参考；ZSWAP 独立；memcomp 已接入 6.18 exp（LZ4 默认，SDDC 生命周期未完，ZMS 研究中）；MGLRU、DAMON、KSM、THP、PSI、LMKD、memcg、LZ4/LZ4KD/LZ4KDS/ZSTD、异步压缩按实测选择。
- 网络/存储：BBRv1/v3、Brutal、CUBIC、FQ/FQ_CODEL/CAKE/PIE/CoDel、HTB/SFQ/TBF/NETEM、IP_SET、IPv6 NAT、WireGuard、TUN/TPROXY；ADIOS/BFQ/Kyber/MQ-Deadline、F2FS 压缩及 GC/统计、NTFS3/ACL、TMPFS ACL/XATTR、UFS PM。移动网络稳定性与能耗同验。
- 虚拟化：先保留 Gunyah，KVM/EL2 条件实验；VirtIO/VHOST/VSOCK、VFIO、MMIO、IRQFD、IOEVENTFD 依赖硬件。Docker/LXC/DroidSpaces：Namespaces、SYSVIPC、POSIX_MQUEUE、Cgroup、Seccomp、OverlayFS、DEVTMPFS、BINFMT_MISC、VETH/Bridge/NAT、checkpoint/restore、可选 thin provisioning。NTSYNC/Futex/FUSE、Wine/Winlator/Box64/FEX 需匹配用户态。
- 低功耗：CPUIdle、Runtime PM、Wakeup Source、Lazy RCU、timer coalescing、workqueue、IRQ、CPU/GPU DVFS、UFS、ZRAM 写回；ReKernel/ReKernelX/SM_IDLE 待审计。禁止关闭原厂温控，事件驱动，单一控制权。
- Root（2026-12-31 接入状态，五家为主）：官方 KernelSU（tiann，latest v3.3.2）已接入 6.18 exp 基线；KernelSU-Next（latest v3.4.2，dev 活跃）kg6 profile 已接入 AK3 组装线；SukiSU Nova（原 Ultra，v3.0.0）built-in + KPM 独立分支已合并，与原生 SUSFS 不混线；FinaSU（LyraVoid/FinaSU，活跃，内置 FolkZygisk）无独立 ksud 资产，未接入；BakaSU（原 ReSukiSU，Baka-SU/BakaSU，活跃）未接入。KowSU Pro、Magisk 保留候选；APatch/FolkPatch 内核支持上限 6.12，不适用 6.18，仅 6.6 线参考。单一授权栈；保留真实权限与审计。SUSFS 仅限正常文件系统兼容、内存/并发、资源消耗与诊断，不提供隐藏注入或绕过第三方检测。
- NyaZygisk（HSSkyBoy/NyaZygisk，2026-12-30 仍有推送）优先作为公开 API 兼容研究候选，固定版本后审计许可、Android 16/17、LSPosed 正常加载、用户态 ART/JNI、授权和安全回退。内核辅助限于合法资源管理/诊断，非隐蔽注入。
- PatchNest：Existing Runtime、Native Built-in、标准 LKM、已有 Image Patched 实例适配；后端互斥，签名/来源/KMI/权限/生命周期验证；不自动加载陌生代码，不绕过硬化。KPM 桥接层已随 Nova 分支编入，产物未做 KP 二进制补丁时安全返回 `-EOPNOTSUPP`。
- CML：NoMount（maxsteeel/nomount，活跃；内核侧 NOMOUNT 已编入 6.18 exp）、NoMount Suite（Bouteillepleine/NoMount-Suite，活跃）、Mountify（上游 fuengfah/mountify 自 2025-02 未更新，活跃度待核）、Hybrid Mount、meta-overlayfs、Magic Mount/Rust 候选；MountSerial 名称/上游待确认。单活动元模块；兼容正常文件部署、ELF/linker、EROFS/F2FS/EXT4、生命周期、事务更新与回退。不将规避检测作为目标。
- CGDM：KGSL/GMU/IOMMU/DMA-BUF/fence/devfreq 优化，Mesa Turnip 可自主构建；Qualcomm 闭源 UMD 仅合法取得二进制适配。上游固定版本、适配、自动编译、ABI/Vulkan/EGL/GLES 验证、候选模块、真机验收、签名发布。原厂默认，应用级测试先行；不修改系统分区，不承诺无重启热切换。
- CRE：NPU 超分/插帧为重点，先视频 ANVIL，空间超分，再经授权游戏适配；GSR 2 GPU 时序超分、QNN/HTP、RIFE 候选。SCX/WALT/HMBIRD 帧感知反馈，CPU/GPU/NPU 分工，Fence/共享缓冲区按实际兼容性使用；保护内容不可越权访问。不可把静态超分或视频插帧当全局游戏能力。
- CHS/CEP/CMR：仅针对支持的异构计算任务进行后端协调、能效预测和模型执行；不自动迁移任意 CPU 代码，不常驻 NPU，不重复建立守护进程。CMR 服务图形需求，通用 AI Agent 非本期核心。
- Fusion Control：Rust CLI/核心、TypeScript/Svelte 候选离线 WebUI、SDK、本地授权接口；真实 capability 状态、只读优先、事务、显式确认、日志与安全回退。原厂接口优先，禁止虚构运行数据。当前实现为 Rust 只读校验骨架（root.detect/profile/grants/modules/extensions/integration/audit/policy，STATUS.md 至 2026-12-21），无运行时探测。

## 工程阶段和退出条件
| 阶段 | 工作 | 退出条件 | 当前状态（2026-12-31） |
|---|---|---|---|
| 0 | OEM 基线、LTS、KMI | pinned OKI 全量构建，目标固件符号证据，独立基线 | 双线基线已固定（6.6.118 / 6.18.68），6.18 boot 产物已编；未实机验，退出条件未达成 |
| 1 | CCG、SUSFS 正常兼容、Root/元模块 | 单后端、授权、文件系统与生命周期回归 | 原生 SUSFS+NOMOUNT 已编入 exp；Root 五家接三家；CCG 仅配置门禁部分；未实机验 |
| 2 | 容器、VM、NTSYNC、KPM | exact ABI、实际容器/guest、受信扩展测试 | KPM 桥接层已随 Nova 分支编入；容器/NTSYNC 未接入 |
| 3 | CPU/内存/网络/存储/待机 | 独立配置、原厂接口、实测能效与延迟 | 风驰 HMBird II、memcomp（LZ4 默认）已编入 exp；SCX 等候选未评估；未实机测 |
| 4 | KGSL、Turnip、CGDM/CML | UMD/KMD/固件一致，应用级运行、回退 | 未接入 |
| 5 | NPU/GPU Render、SCX | 先视频，再空间超分，再游戏；画质/延迟/能耗 | 研究中，未接入 |
| 6 | CHS/CEP/CMR | 单一资源控制权、无空闲额外负载 | 未接入 |
| 7 | WebUI/CLI/SDK、自动更新 | schema、权限、离线、事务及诊断 | Rust CLI 只读校验骨架已实现（host/CI 层）；WebUI 未接入 |
| 8 | 发布 | 目标真机、完整回归、恢复、可复现构建 | 未达成；实机验证等用户确认 ROM 与回退 |

可并行研究和独立构建；Phase 0 是正式源码合入的依赖。不改变当前 Agent 分支、源代码、版本、发布策略。使用独立 PR，公开来源、固定 revision、许可证、回退条件及证据。现有 P0–P10 是历史任务编号，不改已有编号；新阶段是全局依赖视图。

## 仓库职责
Charon：内核源码；charon-kernel-next：6.18 线构建与组装（与 6.6 线同步管理）；OnePlus13-kernel：构建、配置、ABI、CCG 机器约束；Fusion-Control：规范、用户态和管理；PatchNest/KernelPatch-Public：受信扩展。Charon-Graphics 与 NyaZygisk/NoMount 独立 fork 为后续候选，本文不自动创建。上游和专有实现不得混为可重编译源码。

## NPU research track (2026-12-09 scope clarification)
NPU remains an explicit planned workstream for both 6.6 and 6.18, not excluded or frozen, and not a prerequisite for basic daily-use builds. Preserve existing CRE/CHS/CEP/CMR requirements: SM8750 Hexagon/HTP and QNN compatibility, on-demand runtime, model quantization, video interpolation and spatial super-resolution first, then authorized per-game integration, CPU/GPU/NPU frame coordination, DMA-BUF/AHardwareBuffer/fence synchronization, thermal/energy budgeting, fallback and independent benchmarking. Existing ANVIL/GSR/RIFE candidates remain research inputs, not device-validated capabilities. No promise of global frame generation or arbitrary CPU-to-NPU migration. Report implementation, build and device evidence separately; NPU tasks do not block other subsystem work.

## Native 6.18 donor priority (2026-12-09 correction)
OnePlus 16 (PYB110; community stock kernel evidence 6.18.21-android17-5) is the priority native-generation vendor-source research target. OnePlus 15/15T SM8850 uses 6.12 and remains an intermediate API reference only. OnePlus 13 SM8750 remains the hardware/firmware authority. The paginated public OnePlusOSS repository and manifest listings did not expose a verified OnePlus 16 source/manifest at audit time; do not claim that it has been imported. Use ACK android17-6.18 as core, reviewed existing port/forks and pinned OEM 13/15 files until authentic native 6.18 donor sources can be identified. Never replace hardware-specific firmware, device trees, modem or trusted-world interfaces on the basis of kernel generation alone. Previous CNSS2/IPA/VNET candidate retained for independent validation.

## Two maintained kernel lines and memory promotion (2026-12-10 Beijing handoff; sync confirmed 2026-12-31)
- Charon 6.6 stable lane: OnePlusOSS 6.6.118 `e1b346b6b4f4096eb342ae3684838a942fd6f6c4` is the current fixed OEM baseline; 6.6.163+ remains a forward-compatibility target, not the current base. Keep the OnePlus 13 vendor/firmware pairing. Charon-Next is the Android 6.18 LTS line, maintained in sync with the 6.6 line under this plan (user-confirmed 2026-12-31); do not substitute its vendor modules for the 6.6 line. Current 6.18 state is recorded in the 双线基线 section above.
- Memory progression: M04H actual slot ownership, transaction/revalidation and release; M04I complete physical memory accounting; M05 compressed writeback, batching and GC on authorized encrypted storage; M02 bounded asynchronous compression; M06 OEM reclaim compatibility; M07 isolated KUnit and guest verification; M08 default choice only after data integrity, concurrency, recovery, net physical savings and latency/energy evidence. These workstreams may run independently where their prerequisites allow. No trustworthy isolation-domain identity means no cross-application base-page sharing. Normal LZ4 remains the default. An independent LZ4KD+SDDC design is not the same implementation/format as a proprietary LZ4KDS backend.
- Promotion: publish no device candidate solely from configuration or object evidence. Retain source locks, verified guest integrity, exact CRC plus layout and required OEM module checks, device recovery and real 24 h / 72 h / 7 d acceptance before daily-use release. Track the live results in STATUS.md.
