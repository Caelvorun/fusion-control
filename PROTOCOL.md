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

P1 已实现 `status`、`capabilities`、`feature get ID`、`plan ID` 和
`root detect [EVIDENCE...]`。配置类命令可用 `--config-stdin` 输入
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
无标记时全部为 `none`；未知标记报 `unknown_evidence`，重复标记去重。其他命令尚未实现。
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
