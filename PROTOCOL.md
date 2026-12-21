# Fusion Control Protocol — draft v1

P1 原型已覆盖下文注明的三项只读查询；其余仍是草案。本文件定义用户态契约，不固定内核 ioctl 编号，不授权绕过现有 Root 安全模型。

## Capability record

```json
{
  "id": "scheduler.bore",
  "schema_version": 1,
  "provider": "native",
  "supported": null,
  "enabled": null,
  "requires_reboot": false,
  "dependencies": [],
  "conflicts": [],
  "permission": "kernel.tuning",
  "verification": "unknown",
  "last_error": null
}
```

supported/enabled 可为 null（未知）；不允许将未知当成 false 或 true。verification: unknown / config / binary / runtime。state: unsupported / unknown / disabled / active / reboot_required / conflict / failed。provider: existing_api / existing_runtime / programmable / lkm / native。对于互斥的编译特性，不提供假装能实时切换的 API。

## Commands

P1 已实现 `status`、`capabilities`、`feature get ID`、`plan ID`、
`root detect [EVIDENCE...]`、`root profile`、`root grants`、`root modules`、
`root extensions`、`root integration`、`root audit`、`root policy` 和 `kpm backend`。配置类命令可用 `--config-stdin` 输入
调用方提供的纯文本 Kconfig（最多 1 MiB）；缺失或未观察到的值保持未知。
`verification=config` 只表示提供的配置中有明确记录，不代表在当前设备上
启用；此时 `enabled=null`。单次 CLI 调用使用 `request_id=null`。
注册表覆盖 4K、14 项已核对的容器 / VM 构建选项、KVM、六项内存及六项 TCP / 队列和十项 F2FS / TMPFS Kconfig 查询。网络查询不判断 BBR 代际、当前拥塞算法、模块加载或接口所挂队列。存储查询不判断实际挂载、压缩算法或访问权限。
构建配置中有记录仍不代表能启动容器或虚拟机，或与厂商模块兼容。
`dependencies` 列出该选项在注册表内的 Kconfig 依赖（仅目标已注册的边，未注册的
Kconfig 前置条件不建模、不猜测）。当提供的配置启用某选项（`y`/`m`）而其直接或
传递依赖在同一配置中被明确关闭（`n` / `is not set`）时，`state=conflict`；
依赖无记录时保持未知、不报冲突，选项自身关闭时仍为 `unsupported`。
`conflict` 是配置一致性结论，不代表运行时状态，`enabled` 仍为 `null`。
`status` 仅报告 CLI 版本和注册表项数，不读取 stdin，不探测运行状态；
`runtime_probe_performed=false`、`runtime_state=unknown`。
`root detect [EVIDENCE...]` 不接受 stdin/配置（`--config-stdin` 会被拒绝），只对调用方
提供的 `<framework>:<marker>` 不透明标记按固定 allowlist 分类：kernelsu、
kernelsu-next、sukisu-nova、sukisu-ultra、resukisu、bakasu、kowsu-pro、magisk、apatch，
每个框架 2-3 个抽象 marker。marker 是调用方断言，不是探测到的路径、包、进程或设备事实；
输出 `kind=root_detection`、`runtime_probe_performed=false`，每个候选只标为
`asserted` 或 `none`，从不声称 installed/active。多个框架被断言时 `ambiguous=true`；
无标记时全部为 `none`；未知标记报 `unknown_evidence`，重复标记去重。
`root profile [--uid N] [--gid N] [--groups LIST] [--capabilities LIST]
[--selinux-context CTX] [--framework ID]` 同样不接受 stdin/配置（`--config-stdin` 被拒绝），
只对调用方提供的字段做语法与固定 allowlist 校验，不读文件、进程、网络或设备，不应用任何配置：
输出 `kind=root_profile_validation`、`applied=false`、`runtime_probe_performed=false`，
回显排序去重后的 groups/capabilities。uid/gid/group 须为 `0..=4294967295` 十进制数；
groups 最多 64 个唯一值；capabilities 须为内嵌 41 项 Linux `CAP_` 名单中的精确名称；
SELinux context 须匹配 `u:r:<type>:s0[-s15][:c...]` 且不含空白、控制字符或空段；
framework 须为上述九个 ID 之一。无效字段产生字段级 `issues` 且 `valid=false`，
成功信封仍为 `ok=true`；未知参数、缺值、重复参数与 `--config-stdin` 报 `invalid_command`。
校验通过不代表任何设备上存在、授权或激活对应 UID、组、能力、SELinux 类型或框架。
`root grants [--grant SUBJECT:SCOPE:DECISION]...` 同样不接受 stdin/配置（`--config-stdin` 被拒绝），
只对调用方提供的授权列表做纯语法与固定 allowlist 校验，不探测文件、进程、网络或设备，不应用任何授权，
也不声称这些 scope 对应任何真实设备策略：输出 `kind=root_grants_validation`、`applied=false`、
`runtime_probe_performed=false`，回显按 subject 再按 scope 排序、同决策去重后的 grants 以及
`counts`（total/allow/deny，基于归一化回显）。subject 为 1-64 字节 ASCII 标识符，首字符为字母或数字，
其余仅允许 ASCII 字母、数字、`.`、`_`、`-`（禁止空白、控制字符及其他符号）；scope 仅允许
`shell`、`filesystem`、`network`、`package`、`settings`；decision 仅允许 `allow` 或 `deny`；
至少 1 条、最多 128 条输入。相同 `(subject, scope)` 不同 decision 报冲突而不采用 last-wins。
无效字段/条目产生字段级或条目级 `issues`（含 `entry` 索引或 null）且 `valid=false`，
成功信封仍为 `ok=true`；未知参数、缺失 `--grant` 值、`--grant` 后紧跟另一 `--` 开头参数
与 `--config-stdin` 报 `invalid_command`。
`root modules [--module ID:STATE]... [--depends ID:DEP]... [--conflicts ID:OTHER]...`
同样不接受 stdin/配置（`--config-stdin` 被拒绝），只对调用方提供的模块描述做纯语法与
一致性校验，不探测文件、进程、网络或设备，不应用任何模块，也不声称任何模块存在或已加载：
输出 `kind=root_modules_validation`、`applied=false`、`runtime_probe_performed=false`，
回显排序去重后的 modules/dependencies/conflicts（冲突为无序对）、`counts`
（total/enabled/disabled，基于归一化回显）与 `boot_order`（启用模块的确定性拓扑序，
依赖在先、同级按 id；存在依赖环或启用模块依赖禁用模块时为空）。id 为 1-64 字节 ASCII
标识符，首字符为字母或数字，其余仅允许 ASCII 字母、数字、`.`、`_`、`-`；state 仅允许
`enabled` 或 `disabled`；模块 1-128 条，依赖/冲突各至多 512 条。相同 id 不同 state
报冲突而不采用 last-wins；未知/自依赖、启用依赖禁用、依赖环、自冲突与冲突双方均启用
产生字段级或条目级 `issues` 且 `valid=false`，成功信封仍为 `ok=true`；未知参数、缺值、
`--` 开头的值与 `--config-stdin` 报 `invalid_command`。
`root extensions [--extension ID:STATE]... [--capability ID:CAPABILITY]...`
同样不接受 stdin/配置（`--config-stdin` 被拒绝），只对调用方提供的扩展描述与能力声明做纯语法与
一致性校验，不探测文件、进程、网络或设备，不加载或应用任何扩展，也不声称任何扩展、设备或框架
存在、已加载或受支持：输出 `kind=root_extensions_validation`、`applied=false`、
`runtime_probe_performed=false`，回显按 id 排序的 extensions（id+state）与按 id 再按 capability
排序的 capabilities（id+capability），以及基于归一化回显的 `counts`
（extensions/enabled/disabled/unknown/capabilities）。id 为 1-64 字节小写 ASCII 标识符，首字符为
小写字母或数字，其余仅允许小写字母、数字、`_`、`-`；state 仅允许 `enabled`、`disabled` 或
`unknown`；capability 仅允许 `susfs`、`mount-lifecycle`、`blacklist`、`security-log` 四个抽象语法
标记，它们不代表任何设备或框架支持；扩展 1-128 条，能力声明至多 512 条。相同条目去重；相同 id
不同 state 报冲突而不采用 last-wins；能力引用未声明扩展或挂在 disabled 扩展上产生条目级
`issues` 且 `valid=false`，未知 state/capability 与畸形描述同样产生字段级或条目级 `issues`，
成功信封仍为 `ok=true`；未知参数、缺值、`--` 开头的值与 `--config-stdin` 报 `invalid_command`。
`root integration [--integration ID:STATE]... [--requires ID:CAPABILITY]...`
同样不接受 stdin/配置（`--config-stdin` 被拒绝），只对调用方提供的集成描述与能力需求声明做纯语法与
一致性校验，不探测文件、进程、网络或设备，不应用任何集成，不冒充或绕过任何管理器，也不声称任何集成、
设备或框架存在、已连接、已加载或受支持：输出 `kind=root_integration_validation`、`applied=false`、
`runtime_probe_performed=false`，回显按 id 排序的 integrations（id+state）与按 id 再按 capability
排序的 requirements（id+capability），以及基于归一化回显的 `counts`
（integrations/linked/unlinked/unknown/requirements）。id 为 1-64 字节小写 ASCII 标识符，首字符为
小写字母或数字，其余仅允许小写字母、数字、`_`、`-`；state 仅允许 `linked`、`unlinked` 或 `unknown`；
capability 仅允许 `manager-interface`、`zygisk-status`、`lsposed-status` 三个抽象语法标记，它们不代表
任何设备、管理器或框架支持；集成 1-128 条，能力需求声明至多 512 条。相同条目去重；相同 id 不同 state
报冲突而不采用 last-wins；需求引用未声明集成或挂在 unlinked 集成上产生条目级 `issues` 且 `valid=false`，
未知 state/capability 与畸形描述同样产生字段级或条目级 `issues`，成功信封仍为 `ok=true`；未知参数、
缺值、`--` 开头的值与 `--config-stdin` 报 `invalid_command`。
`root audit [--event ID:CATEGORY:OUTCOME]...` 同样不接受 stdin/配置（`--config-stdin` 被拒绝），
只对调用方提供的审计事件语法描述做纯语法与一致性校验，不读取任何审计日志或文件，不探测文件、进程、
网络或设备，不应用任何变更，也不声称任何事件存在或设备状态：输出 `kind=root_audit_validation`、
`applied=false`、`runtime_probe_performed=false`，回显按 id 再按 category 排序的 events
（id+category+outcome）以及基于归一化回显的 `counts`（events/allowed/denied/error/unknown）。
id 为 1-64 字节小写 ASCII 标识符，首字符为小写字母或数字，其余仅允许小写字母、数字、`_`、`-`；
category 仅允许 `authorization`、`configuration`、`module`、`system`；outcome 仅允许 `allowed`、
`denied`、`error`、`unknown`；这些仅为调用方断言的抽象语法标记，不代表真实审计记录或设备状态；
事件 1-256 条。相同条目去重；相同 `(id, category)` 不同 outcome 报冲突而不采用 last-wins，
回显保留首个接受的 outcome；未知 category/outcome、畸形描述与无效 id 产生字段级或条目级 `issues`
且 `valid=false`，成功信封仍为 `ok=true`；未知参数、缺值、`--` 开头的值与 `--config-stdin` 报
`invalid_command`；无事件时返回 `valid=false` 与 `empty_events`。
`root policy [--rule ID:EFFECT:SCOPE]...` 同样不接受 stdin/配置（`--config-stdin` 被拒绝），
只对调用方提供的抽象策略规则语法 token 做纯语法与一致性校验，不读取任何策略文件或日志，不探测文件、进程、
网络或设备，不应用任何变更，也不声称任何设备策略存在或设备状态：输出 `kind=root_policy_validation`、
`applied=false`、`runtime_probe_performed=false`，回显按 id 再按 scope 排序的 rules（id+effect+scope）
以及基于归一化回显的 `counts`（rules/allow/deny/audit）。id 为 1-64 字节小写 ASCII 标识符，首字符为
小写字母或数字，其余仅允许小写字母、数字、`_`、`-`；effect 仅允许 `allow`、`deny`、`audit`；scope 仅允许
`authorization`、`configuration`、`module`、`system`；这些仅为调用方给出的抽象语法标记，不代表真实策略
文件、日志或设备策略；规则 1-256 条。相同条目去重；相同 `(id, scope)` 不同 effect 报冲突而不采用
last-wins，回显保留首个接受的 effect；未知 effect/scope、畸形描述与无效 id 产生字段级或条目级 `issues`
且 `valid=false`，成功信封仍为 `ok=true`；未知参数、缺值、`--` 开头的值与 `--config-stdin` 报
`invalid_command`；无规则时返回 `valid=false` 与 `empty_rules`。
`kpm backend [--backend ID:STATE]...` 同样不接受 stdin/配置（`--config-stdin` 被拒绝），
只对调用方提供的 KPM 后端描述与互斥规则做纯语法与一致性校验，不探测文件、内核、进程、
网络或设备，不加载或切换任何后端，也不声称任何后端在设备上可用或已激活：输出
`kind=kpm_backend_validation`、`applied=false`、`runtime_probe_performed=false`、
`active_backend`（唯一激活后端或 null）、按 id 排序的 `backends`（id+state）以及基于归一化回显的
`counts`（backends/active/available/unavailable/unknown）。id 仅允许 `existing-runtime`、
`native-builtin`、`lkm`、`image-patched`；state 仅允许 `active`、`available`、`unavailable`、
`unknown`；至多接受 16 条输入。相同条目去重；相同 id 不同 state 报冲突而不采用 last-wins，
回显保留首个接受的 state；超过 1 个后端为 `active` 时报 `multiple_active_backends` 且
`active_backend=null`；未知 id/state 与畸形描述产生字段级或条目级 `issues` 且 `valid=false`，
成功信封仍为 `ok=true`；未知参数、缺值、`--` 开头的值与 `--config-stdin` 报 `invalid_command`；
无后端条目时返回 `valid=false` 与 `empty_backends`。
其他命令尚未实现。
可用 [P1 CLI 响应 JSON Schema](schemas/p1-cli-response.schema.json)
校验 P1 离线命令的成功与错误响应。该 Schema 不适用于未来的真机探测响应。

- status, capabilities, feature get ID, diagnostics, runtime status：只读。
- plan PROFILE：生成不可隐式执行的变更计划，列出来源、目标、依赖、冲突、风险和需要重启的项目。
- apply PLAN：重新检查权限、当前状态、计划有效性及并发修改；明确用户确认后执行。
- rollback TRANSACTION：仅回退本次已记录且可安全恢复的项目。

输出 JSON：schema_version、request_id、ok、result/error。错误必须包含 stable code、简明 message 和可恢复性，不暴露凭据或内核地址。只读接口不需要写权限。输入大小有限制，未知字段/操作失败关闭；不接收任意 shell 命令或任意内核内存访问。

## Transport and authorization

CLI 为参考接口；WebUI 使用管理器支持的受限本地桥接或认证的本地 RPC，不默认开放网络监听。Root Adapter 使用真实现有授权。只读与修改分别授权；模块安装、内核扩展加载等敏感操作不能由远程目录自动触发。所有写入形成事务：probe → validate → snapshot → apply → verify → commit/rollback。无法安全回退的操作明确拒绝或标记需重启。

## Versioning and tests

Major 不兼容；minor 仅向后兼容添加。未知能力可忽略，未知写操作必须拒绝。测试覆盖 schema、权限拒绝、冲突、缺失 provider、参数边界、超时、重复操作、状态回读与可逆变更。内核 ABI 单独版本化，用户态不得以 Root 品牌推断支持。
