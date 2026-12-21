use serde::Serialize;

pub const MAX_CONFIG_BYTES: usize = 1024 * 1024;
pub const SCHEMA_VERSION: u8 = 1;

#[derive(Clone, Copy)]
struct Feature {
    id: &'static str,
    symbol: &'static str,
    /// Registered capability IDs this option's Kconfig entry depends on.
    /// Only edges whose target is itself registered are listed; unregistered
    /// Kconfig prerequisites stay unmodelled rather than guessed.
    dependencies: &'static [&'static str],
}

const FEATURES: [Feature; 38] = [
    Feature {
        id: "container.pid_namespace",
        symbol: "CONFIG_PID_NS",
        dependencies: &[],
    },
    Feature {
        id: "container.user_namespace",
        symbol: "CONFIG_USER_NS",
        dependencies: &[],
    },
    Feature {
        id: "vm.kvm",
        symbol: "CONFIG_KVM",
        dependencies: &[],
    },
    Feature {
        id: "vm.virtio_net",
        symbol: "CONFIG_VIRTIO_NET",
        dependencies: &[],
    },
    Feature {
        id: "kernel.page_4k",
        symbol: "CONFIG_ARM64_4K_PAGES",
        dependencies: &[],
    },
    Feature {
        id: "container.sysv_ipc",
        symbol: "CONFIG_SYSVIPC",
        dependencies: &[],
    },
    Feature {
        id: "container.posix_mqueue",
        symbol: "CONFIG_POSIX_MQUEUE",
        dependencies: &[],
    },
    Feature {
        id: "container.ipc_namespace",
        symbol: "CONFIG_IPC_NS",
        dependencies: &[],
    },
    Feature {
        id: "container.cgroup_pids",
        symbol: "CONFIG_CGROUP_PIDS",
        dependencies: &[],
    },
    Feature {
        id: "container.cgroup_device",
        symbol: "CONFIG_CGROUP_DEVICE",
        dependencies: &[],
    },
    Feature {
        id: "container.checkpoint_restore",
        symbol: "CONFIG_CHECKPOINT_RESTORE",
        dependencies: &[],
    },
    Feature {
        id: "container.bridge_netfilter",
        symbol: "CONFIG_BRIDGE_NETFILTER",
        dependencies: &[],
    },
    Feature {
        id: "container.netfilter_addrtype",
        symbol: "CONFIG_NETFILTER_XT_MATCH_ADDRTYPE",
        dependencies: &[],
    },
    Feature {
        id: "container.devtmpfs",
        symbol: "CONFIG_DEVTMPFS",
        dependencies: &[],
    },
    Feature {
        id: "vm.virtio_mmio",
        symbol: "CONFIG_VIRTIO_MMIO",
        dependencies: &[],
    },
    Feature {
        id: "vm.vhost_net",
        symbol: "CONFIG_VHOST_NET",
        dependencies: &[],
    },
    Feature {
        id: "memory.swap",
        symbol: "CONFIG_SWAP",
        dependencies: &[],
    },
    Feature {
        id: "memory.zram",
        symbol: "CONFIG_ZRAM",
        dependencies: &[],
    },
    Feature {
        id: "memory.zram_writeback",
        symbol: "CONFIG_ZRAM_WRITEBACK",
        dependencies: &["memory.zram"],
    },
    Feature {
        id: "memory.zram_multi_comp",
        symbol: "CONFIG_ZRAM_MULTI_COMP",
        dependencies: &["memory.zram"],
    },
    Feature {
        id: "memory.zram_lz4_default",
        symbol: "CONFIG_ZRAM_DEF_COMP_LZ4",
        dependencies: &["memory.zram"],
    },
    Feature {
        id: "memory.zswap",
        symbol: "CONFIG_ZSWAP",
        dependencies: &[],
    },
    Feature {
        id: "network.tcp_cubic",
        symbol: "CONFIG_TCP_CONG_CUBIC",
        dependencies: &[],
    },
    Feature {
        id: "network.tcp_bbr",
        symbol: "CONFIG_TCP_CONG_BBR",
        dependencies: &[],
    },
    Feature {
        id: "network.qdisc_cake",
        symbol: "CONFIG_NET_SCH_CAKE",
        dependencies: &[],
    },
    Feature {
        id: "network.qdisc_fq",
        symbol: "CONFIG_NET_SCH_FQ",
        dependencies: &[],
    },
    Feature {
        id: "network.qdisc_fq_codel",
        symbol: "CONFIG_NET_SCH_FQ_CODEL",
        dependencies: &[],
    },
    Feature {
        id: "network.qdisc_pie",
        symbol: "CONFIG_NET_SCH_PIE",
        dependencies: &[],
    },
    Feature {
        id: "storage.f2fs",
        symbol: "CONFIG_F2FS_FS",
        dependencies: &[],
    },
    Feature {
        id: "storage.f2fs_compression",
        symbol: "CONFIG_F2FS_FS_COMPRESSION",
        dependencies: &["storage.f2fs"],
    },
    Feature {
        id: "storage.f2fs_lzo",
        symbol: "CONFIG_F2FS_FS_LZO",
        dependencies: &["storage.f2fs_compression"],
    },
    Feature {
        id: "storage.f2fs_lzo_rle",
        symbol: "CONFIG_F2FS_FS_LZORLE",
        dependencies: &["storage.f2fs_compression"],
    },
    Feature {
        id: "storage.f2fs_lz4",
        symbol: "CONFIG_F2FS_FS_LZ4",
        dependencies: &["storage.f2fs_compression"],
    },
    Feature {
        id: "storage.f2fs_lz4hc",
        symbol: "CONFIG_F2FS_FS_LZ4HC",
        dependencies: &["storage.f2fs_compression"],
    },
    Feature {
        id: "storage.f2fs_zstd",
        symbol: "CONFIG_F2FS_FS_ZSTD",
        dependencies: &["storage.f2fs_compression"],
    },
    Feature {
        id: "storage.tmpfs",
        symbol: "CONFIG_TMPFS",
        dependencies: &[],
    },
    Feature {
        id: "storage.tmpfs_posix_acl",
        symbol: "CONFIG_TMPFS_POSIX_ACL",
        dependencies: &["storage.tmpfs"],
    },
    Feature {
        id: "storage.tmpfs_xattr",
        symbol: "CONFIG_TMPFS_XATTR",
        dependencies: &["storage.tmpfs"],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verification {
    Unknown,
    Config,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Unsupported,
    Unknown,
    /// The supplied config enables this option while a registered
    /// dependency is explicitly off in the same config. This is a
    /// config-consistency finding, not a runtime claim.
    Conflict,
}

#[derive(Debug, Serialize)]
pub struct Capability {
    pub id: &'static str,
    pub schema_version: u8,
    pub provider: &'static str,
    pub supported: Option<bool>,
    pub enabled: Option<bool>,
    pub requires_reboot: bool,
    pub dependencies: &'static [&'static str],
    pub conflicts: [&'static str; 0],
    pub permission: &'static str,
    pub verification: Verification,
    pub state: State,
    pub last_error: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeError {
    TooLarge,
    InvalidEncoding,
    ReadFailed,
    InvalidConfig,
    ConflictingConfig,
    UnknownFeature,
    UnknownEvidence,
    InvalidCommand,
}

impl ProbeError {
    pub fn code(self) -> &'static str {
        match self {
            Self::TooLarge => "input_too_large",
            Self::InvalidEncoding => "invalid_encoding",
            Self::ReadFailed => "input_read_failed",
            Self::InvalidConfig => "invalid_config",
            Self::ConflictingConfig => "conflicting_config",
            Self::UnknownFeature => "unknown_feature",
            Self::UnknownEvidence => "unknown_evidence",
            Self::InvalidCommand => "invalid_command",
        }
    }
    pub fn message(self) -> &'static str {
        match self {
            Self::TooLarge => "Config input exceeds 1 MiB.",
            Self::InvalidEncoding => "Config input must be UTF-8.",
            Self::ReadFailed => "Could not read config input.",
            Self::InvalidConfig => "A tracked option has an invalid value.",
            Self::ConflictingConfig => "A tracked option has conflicting values.",
            Self::UnknownFeature => "The feature ID is not in this registry.",
            Self::UnknownEvidence => "An evidence token is not in the root detection allowlist.",
            Self::InvalidCommand => {
                "Use status, capabilities, feature get ID, plan ID, root detect [EVIDENCE...], root profile [--uid N] [--gid N] [--groups LIST] [--capabilities LIST] [--selinux-context CTX] [--framework ID] or root grants [--grant SUBJECT:SCOPE:DECISION]... . Config queries accept --config-stdin."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConfigValue {
    BuiltIn,
    Module,
    Off,
}

fn parse_config(input: &[u8]) -> Result<[Option<ConfigValue>; FEATURES.len()], ProbeError> {
    if input.len() > MAX_CONFIG_BYTES {
        return Err(ProbeError::TooLarge);
    }
    let config = std::str::from_utf8(input).map_err(|_| ProbeError::InvalidEncoding)?;
    let mut values = [None; FEATURES.len()];
    for line in config.lines() {
        let (symbol, value) = if let Some(setting) = line.strip_prefix("# ") {
            let Some(symbol) = setting.strip_suffix(" is not set") else {
                continue;
            };
            (symbol, "n")
        } else {
            let Some(pair) = line.split_once('=') else {
                continue;
            };
            pair
        };
        let Some(index) = FEATURES.iter().position(|f| f.symbol == symbol) else {
            continue;
        };
        let value = match value {
            "y" => ConfigValue::BuiltIn,
            "m" => ConfigValue::Module,
            "n" => ConfigValue::Off,
            _ => return Err(ProbeError::InvalidConfig),
        };
        if values[index].is_some_and(|previous| previous != value) {
            return Err(ProbeError::ConflictingConfig);
        }
        values[index] = Some(value);
    }
    Ok(values)
}

pub fn registered_capabilities() -> usize {
    FEATURES.len()
}

/// True when `feature` is enabled in the parsed config but a direct or
/// transitive registered dependency is explicitly off in the same config.
/// A dependency with no record is unknown, never a conflict.
fn has_disabled_dependency(
    feature: &Feature,
    values: &[Option<ConfigValue>; FEATURES.len()],
) -> bool {
    let mut stack: Vec<&str> = feature.dependencies.to_vec();
    let mut visited: Vec<&str> = Vec::new();
    while let Some(id) = stack.pop() {
        if visited.contains(&id) {
            continue;
        }
        visited.push(id);
        let Some(index) = FEATURES.iter().position(|f| f.id == id) else {
            continue;
        };
        if values[index] == Some(ConfigValue::Off) {
            return true;
        }
        stack.extend_from_slice(FEATURES[index].dependencies);
    }
    false
}

pub fn capabilities(config: Option<&[u8]>) -> Result<Vec<Capability>, ProbeError> {
    let values = match config {
        Some(input) => parse_config(input)?,
        None => [None; FEATURES.len()],
    };
    Ok(FEATURES
        .iter()
        .zip(values)
        .map(|(feature, value)| {
            let supported = value.map(|status| status != ConfigValue::Off);
            let conflict = matches!(value, Some(ConfigValue::BuiltIn | ConfigValue::Module))
                && has_disabled_dependency(feature, &values);
            Capability {
                id: feature.id,
                schema_version: SCHEMA_VERSION,
                provider: "native",
                supported,
                // Neither built-in nor modular Kconfig proves a usable device interface.
                enabled: None,
                requires_reboot: false,
                dependencies: feature.dependencies,
                conflicts: [],
                permission: "kernel.read",
                verification: if value.is_some() {
                    Verification::Config
                } else {
                    Verification::Unknown
                },
                state: if supported == Some(false) {
                    State::Unsupported
                } else if conflict {
                    State::Conflict
                } else {
                    State::Unknown
                },
                last_error: None,
            }
        })
        .collect())
}

pub fn feature(id: &str, config: Option<&[u8]>) -> Result<Capability, ProbeError> {
    if !FEATURES.iter().any(|feature| feature.id == id) {
        return Err(ProbeError::UnknownFeature);
    }
    capabilities(config)?
        .into_iter()
        .find(|feature| feature.id == id)
        .ok_or(ProbeError::UnknownFeature)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CurrentState {
    BuiltIn,
    Module,
    Off,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanAction {
    AlreadyConfigured,
    EnableInConfig,
    UnknownCurrentState,
}

#[derive(Debug, Serialize)]
pub struct PlanStep {
    pub id: &'static str,
    pub symbol: &'static str,
    pub requested: bool,
    pub current: CurrentState,
    pub action: PlanAction,
    pub requires_reboot: bool,
}

#[derive(Debug, Serialize)]
pub struct PlanBlocker {
    pub id: &'static str,
    pub reason: &'static str,
    pub dependency: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Plan {
    pub kind: &'static str,
    pub applied: bool,
    pub runtime_probe_performed: bool,
    pub requested: Vec<&'static str>,
    pub steps: Vec<PlanStep>,
    pub requires_reboot: bool,
    pub blockers: Vec<PlanBlocker>,
}

fn current_state(value: Option<ConfigValue>) -> CurrentState {
    match value {
        Some(ConfigValue::BuiltIn) => CurrentState::BuiltIn,
        Some(ConfigValue::Module) => CurrentState::Module,
        Some(ConfigValue::Off) => CurrentState::Off,
        None => CurrentState::Unknown,
    }
}

fn plan_action(current: CurrentState) -> PlanAction {
    match current {
        CurrentState::BuiltIn | CurrentState::Module => PlanAction::AlreadyConfigured,
        CurrentState::Off => PlanAction::EnableInConfig,
        CurrentState::Unknown => PlanAction::UnknownCurrentState,
    }
}

fn push_plan_step(
    feature: &Feature,
    requested: bool,
    values: &[Option<ConfigValue>; FEATURES.len()],
    steps: &mut Vec<PlanStep>,
) {
    let current = current_state(
        FEATURES
            .iter()
            .position(|candidate| candidate.id == feature.id)
            .and_then(|index| values[index]),
    );
    let action = plan_action(current);
    steps.push(PlanStep {
        id: feature.id,
        symbol: feature.symbol,
        requested,
        current,
        action,
        // Only an actual kernel-config change implies a rebuild/reboot need.
        requires_reboot: action == PlanAction::EnableInConfig,
    });
}

fn visit_plan_feature(
    feature: &Feature,
    requested: &[&'static str],
    values: &[Option<ConfigValue>; FEATURES.len()],
    emitted: &mut Vec<&'static str>,
    steps: &mut Vec<PlanStep>,
) {
    if emitted.contains(&feature.id) {
        return;
    }
    for dependency in feature.dependencies {
        let Some(dep_feature) = FEATURES
            .iter()
            .find(|candidate| candidate.id == *dependency)
        else {
            continue;
        };
        visit_plan_feature(dep_feature, requested, values, emitted, steps);
    }
    emitted.push(feature.id);
    push_plan_step(feature, requested.contains(&feature.id), values, steps);
}

pub fn plan(ids: &[&str], config: Option<&[u8]>) -> Result<Plan, ProbeError> {
    if ids.is_empty() {
        return Err(ProbeError::InvalidCommand);
    }
    let mut requested: Vec<&'static str> = Vec::new();
    for id in ids {
        let Some(feature) = FEATURES.iter().find(|feature| feature.id == *id) else {
            return Err(ProbeError::UnknownFeature);
        };
        if !requested.contains(&feature.id) {
            requested.push(feature.id);
        }
    }
    let values = match config {
        Some(input) => parse_config(input)?,
        None => [None; FEATURES.len()],
    };
    let mut emitted = Vec::new();
    let mut steps = Vec::new();
    for id in &requested {
        let feature = FEATURES
            .iter()
            .find(|candidate| candidate.id == *id)
            .ok_or(ProbeError::UnknownFeature)?;
        visit_plan_feature(feature, &requested, &values, &mut emitted, &mut steps);
    }
    // A blocker is recorded only for a direct registered dependency that is
    // explicitly off in the supplied config, and only when this step would
    // otherwise be already configured or enabled in config. Unknown steps are
    // excluded, and no config means every state is unknown, so blockers stay
    // empty. This is a config-consistency finding, not a runtime claim.
    let mut blockers = Vec::new();
    if config.is_some() {
        for step in &steps {
            if !matches!(
                step.action,
                PlanAction::AlreadyConfigured | PlanAction::EnableInConfig
            ) {
                continue;
            }
            let Some(feature) = FEATURES.iter().find(|candidate| candidate.id == step.id) else {
                continue;
            };
            for dependency in feature.dependencies {
                let Some(dep_feature) = FEATURES
                    .iter()
                    .find(|candidate| candidate.id == *dependency)
                else {
                    continue;
                };
                let Some(dep_index) = FEATURES
                    .iter()
                    .position(|candidate| candidate.id == dep_feature.id)
                else {
                    continue;
                };
                if current_state(values[dep_index]) == CurrentState::Off {
                    blockers.push(PlanBlocker {
                        id: step.id,
                        reason: "dependency_explicitly_off",
                        dependency: dep_feature.id,
                    });
                }
            }
        }
    }
    let requires_reboot = steps.iter().any(|step| step.requires_reboot);
    Ok(Plan {
        kind: "plan",
        applied: false,
        runtime_probe_performed: false,
        requested,
        steps,
        requires_reboot,
        blockers,
    })
}

const ROOT_FRAMEWORK_COUNT: usize = 9;

struct RootFramework {
    id: &'static str,
    /// Caller-supplied opaque evidence tokens for this framework. These are
    /// allowlisted labels, not probed paths, packages, processes or devices.
    evidence: &'static [&'static str],
}

const ROOT_FRAMEWORKS: [RootFramework; ROOT_FRAMEWORK_COUNT] = [
    RootFramework {
        id: "kernelsu",
        evidence: &[
            "kernelsu:manager",
            "kernelsu:authorization",
            "kernelsu:modules",
        ],
    },
    RootFramework {
        id: "kernelsu-next",
        evidence: &[
            "kernelsu-next:manager",
            "kernelsu-next:authorization",
            "kernelsu-next:modules",
        ],
    },
    RootFramework {
        id: "sukisu-nova",
        evidence: &[
            "sukisu-nova:manager",
            "sukisu-nova:authorization",
            "sukisu-nova:modules",
        ],
    },
    RootFramework {
        id: "sukisu-ultra",
        evidence: &[
            "sukisu-ultra:manager",
            "sukisu-ultra:authorization",
            "sukisu-ultra:modules",
        ],
    },
    RootFramework {
        id: "resukisu",
        evidence: &[
            "resukisu:manager",
            "resukisu:authorization",
            "resukisu:modules",
        ],
    },
    RootFramework {
        id: "bakasu",
        evidence: &["bakasu:manager", "bakasu:authorization", "bakasu:modules"],
    },
    RootFramework {
        id: "kowsu-pro",
        evidence: &[
            "kowsu-pro:manager",
            "kowsu-pro:authorization",
            "kowsu-pro:modules",
        ],
    },
    RootFramework {
        id: "magisk",
        evidence: &["magisk:manager", "magisk:authorization", "magisk:modules"],
    },
    RootFramework {
        id: "apatch",
        evidence: &["apatch:manager", "apatch:authorization", "apatch:modules"],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RootEvidenceState {
    Asserted,
    None,
}

#[derive(Debug, Serialize)]
pub struct RootCandidate {
    pub id: &'static str,
    pub matched_evidence: Vec<&'static str>,
    pub state: RootEvidenceState,
}

#[derive(Debug, Serialize)]
pub struct RootDetection {
    pub kind: &'static str,
    pub ambiguous: bool,
    pub runtime_probe_performed: bool,
    pub candidates: Vec<RootCandidate>,
}

/// Classifies caller-supplied, opaque root evidence markers against a fixed
/// allowlist. Markers are assertions from the caller, not probed filesystem,
/// package, process or runtime facts. A candidate is only `asserted` or
/// `none`; this function never claims a framework is installed or active.
pub fn classify_root_evidence(evidence: &[&str]) -> Result<RootDetection, ProbeError> {
    let mut matched: [Vec<&'static str>; ROOT_FRAMEWORK_COUNT] =
        std::array::from_fn(|_| Vec::new());
    for token in evidence.iter().copied() {
        let mut found = None;
        for (index, framework) in ROOT_FRAMEWORKS.iter().enumerate() {
            if let Some(canonical) = framework
                .evidence
                .iter()
                .copied()
                .find(|allowed| *allowed == token)
            {
                found = Some((index, canonical));
                break;
            }
        }
        let Some((index, canonical)) = found else {
            return Err(ProbeError::UnknownEvidence);
        };
        if !matched[index].contains(&canonical) {
            matched[index].push(canonical);
        }
    }
    let mut asserted = 0usize;
    let candidates: Vec<RootCandidate> = ROOT_FRAMEWORKS
        .iter()
        .zip(matched)
        .map(|(framework, tokens)| {
            let state = if tokens.is_empty() {
                RootEvidenceState::None
            } else {
                asserted += 1;
                RootEvidenceState::Asserted
            };
            RootCandidate {
                id: framework.id,
                matched_evidence: tokens,
                state,
            }
        })
        .collect();
    Ok(RootDetection {
        kind: "root_detection",
        ambiguous: asserted > 1,
        runtime_probe_performed: false,
        candidates,
    })
}

/// Maximum number of unique supplementary groups accepted in one profile.
pub const MAX_ROOT_PROFILE_GROUPS: usize = 64;

/// Fixed Linux capability allowlist. Entries are exact names with the
/// canonical `CAP_` prefix; this is a syntax allowlist, not a claim that a
/// device kernel grants any of them.
const ROOT_PROFILE_CAPABILITIES: [&str; 41] = [
    "CAP_CHOWN",
    "CAP_DAC_OVERRIDE",
    "CAP_DAC_READ_SEARCH",
    "CAP_FOWNER",
    "CAP_FSETID",
    "CAP_KILL",
    "CAP_SETGID",
    "CAP_SETUID",
    "CAP_SETPCAP",
    "CAP_LINUX_IMMUTABLE",
    "CAP_NET_BIND_SERVICE",
    "CAP_NET_BROADCAST",
    "CAP_NET_ADMIN",
    "CAP_NET_RAW",
    "CAP_IPC_LOCK",
    "CAP_IPC_OWNER",
    "CAP_SYS_MODULE",
    "CAP_SYS_RAWIO",
    "CAP_SYS_CHROOT",
    "CAP_SYS_PTRACE",
    "CAP_SYS_PACCT",
    "CAP_SYS_ADMIN",
    "CAP_SYS_BOOT",
    "CAP_SYS_NICE",
    "CAP_SYS_RESOURCE",
    "CAP_SYS_TIME",
    "CAP_SYS_TTY_CONFIG",
    "CAP_MKNOD",
    "CAP_LEASE",
    "CAP_AUDIT_WRITE",
    "CAP_AUDIT_CONTROL",
    "CAP_SETFCAP",
    "CAP_MAC_OVERRIDE",
    "CAP_MAC_ADMIN",
    "CAP_SYSLOG",
    "CAP_WAKE_ALARM",
    "CAP_BLOCK_SUSPEND",
    "CAP_AUDIT_READ",
    "CAP_PERFMON",
    "CAP_BPF",
    "CAP_CHECKPOINT_RESTORE",
];

#[derive(Clone, Copy, Debug, Default)]
pub struct RootProfileInput<'a> {
    pub uid: Option<&'a str>,
    pub gid: Option<&'a str>,
    /// Comma-separated supplementary groups. Empty or absent means none.
    pub groups: Option<&'a str>,
    /// Comma-separated capability names with the `CAP_` prefix.
    pub capabilities: Option<&'a str>,
    pub selinux_context: Option<&'a str>,
    pub framework: Option<&'a str>,
}

#[derive(Debug, Serialize)]
pub struct RootProfileIssue {
    pub field: &'static str,
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootProfileEcho {
    pub uid: Option<u32>,
    pub gid: Option<u32>,
    pub groups: Vec<u32>,
    pub capabilities: Vec<&'static str>,
    pub selinux_context: Option<String>,
    pub framework: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct RootProfileValidation {
    pub kind: &'static str,
    pub applied: bool,
    pub runtime_probe_performed: bool,
    pub valid: bool,
    pub profile: RootProfileEcho,
    pub issues: Vec<RootProfileIssue>,
}

fn push_profile_issue(
    issues: &mut Vec<RootProfileIssue>,
    field: &'static str,
    code: &'static str,
    message: &'static str,
) {
    issues.push(RootProfileIssue {
        field,
        code,
        message,
    });
}

fn parse_profile_id(value: &str) -> Result<u32, &'static str> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("invalid_number");
    }
    let mut parsed: u64 = 0;
    for digit in value.bytes() {
        parsed = parsed
            .checked_mul(10)
            .and_then(|current| current.checked_add(u64::from(digit - b'0')))
            .ok_or("out_of_range")?;
    }
    u32::try_from(parsed).map_err(|_| "out_of_range")
}

fn profile_id_message(code: &'static str) -> &'static str {
    match code {
        "out_of_range" => "Numeric ID must be within 0..=4294967295.",
        _ => "Numeric ID must be a non-negative decimal integer.",
    }
}

fn parse_profile_id_field(
    field: &'static str,
    raw: Option<&str>,
    issues: &mut Vec<RootProfileIssue>,
) -> Option<u32> {
    let raw = raw?;
    match parse_profile_id(raw) {
        Ok(value) => Some(value),
        Err(code) => {
            push_profile_issue(issues, field, code, profile_id_message(code));
            None
        }
    }
}

fn parse_profile_groups(raw: Option<&str>, issues: &mut Vec<RootProfileIssue>) -> Vec<u32> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    let mut groups = Vec::new();
    for token in raw.split(',') {
        match parse_profile_id(token) {
            Ok(value) => groups.push(value),
            Err(code) => {
                push_profile_issue(issues, "groups", code, profile_id_message(code));
            }
        }
    }
    groups.sort_unstable();
    groups.dedup();
    if groups.len() > MAX_ROOT_PROFILE_GROUPS {
        push_profile_issue(
            issues,
            "groups",
            "too_many_groups",
            "At most 64 unique supplementary groups are accepted.",
        );
    }
    groups
}

fn parse_profile_capabilities(
    raw: Option<&str>,
    issues: &mut Vec<RootProfileIssue>,
) -> Vec<&'static str> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    let mut capabilities = Vec::new();
    for token in raw.split(',') {
        let canonical = ROOT_PROFILE_CAPABILITIES
            .iter()
            .copied()
            .find(|candidate| *candidate == token);
        match canonical {
            Some(capability) => {
                if !capabilities.contains(&capability) {
                    capabilities.push(capability);
                }
            }
            None => {
                push_profile_issue(
                    issues,
                    "capabilities",
                    "unknown_capability",
                    "Capability must be an exact Linux name with the CAP_ prefix.",
                );
            }
        }
    }
    capabilities.sort_unstable();
    capabilities
}

fn valid_selinux_sensitivity(value: &str) -> bool {
    let Some(number) = value.strip_prefix('s') else {
        return false;
    };
    if number.is_empty()
        || (number.starts_with('0') && number.len() > 1)
        || !number.bytes().all(|byte| byte.is_ascii_digit())
    {
        return false;
    }
    matches!(number.parse::<u8>(), Ok(level) if level <= 15)
}

fn valid_selinux_level(value: &str) -> bool {
    let Some((low, high)) = value.split_once('-') else {
        return valid_selinux_sensitivity(value);
    };
    if high.contains('-') {
        return false;
    }
    valid_selinux_sensitivity(low) && valid_selinux_sensitivity(high)
}

fn valid_selinux_type(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn valid_selinux_categories(value: &str) -> bool {
    !value.is_empty()
        && value.split(',').all(|category| {
            let Some(number) = category.strip_prefix('c') else {
                return false;
            };
            !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
        })
}

/// Strict syntax check for `u:r:<type>:s0[-s15][:c...]`. This never looks up
/// or claims that the SELinux user, role, type, level or categories exist on
/// any device.
fn valid_selinux_context(value: &str) -> bool {
    if value.is_empty()
        || value
            .chars()
            .any(|character| character.is_control() || character.is_whitespace())
    {
        return false;
    }
    let segments: Vec<&str> = value.split(':').collect();
    if segments.len() < 4 {
        return false;
    }
    if segments[0] != "u" || segments[1] != "r" {
        return false;
    }
    if !valid_selinux_type(segments[2]) || !valid_selinux_level(segments[3]) {
        return false;
    }
    segments[4..]
        .iter()
        .all(|segment| valid_selinux_categories(segment))
}

fn canonical_root_framework(value: &str) -> Option<&'static str> {
    ROOT_FRAMEWORKS
        .iter()
        .find(|framework| framework.id == value)
        .map(|framework| framework.id)
}

/// Validates a caller-supplied root profile description. This is a pure syntax
/// and allowlist check: it does not read files, inspect processes, query the
/// network, apply anything or claim any value is valid on a device.
pub fn validate_root_profile(input: &RootProfileInput<'_>) -> RootProfileValidation {
    let mut issues = Vec::new();
    let uid = parse_profile_id_field("uid", input.uid, &mut issues);
    let gid = parse_profile_id_field("gid", input.gid, &mut issues);
    let groups = parse_profile_groups(input.groups, &mut issues);
    let capabilities = parse_profile_capabilities(input.capabilities, &mut issues);
    let selinux_context = match input.selinux_context {
        Some(raw) if valid_selinux_context(raw) => Some(raw.to_owned()),
        Some(_) => {
            push_profile_issue(
                &mut issues,
                "selinux_context",
                "invalid_selinux_context",
                "SELinux context must match u:r:<type>:s0[-s15][:c...].",
            );
            None
        }
        None => None,
    };
    let framework = match input.framework {
        Some(raw) => match canonical_root_framework(raw) {
            Some(id) => Some(id),
            None => {
                push_profile_issue(
                    &mut issues,
                    "framework",
                    "unknown_framework",
                    "Framework must be one of the nine root.detect framework IDs.",
                );
                None
            }
        },
        None => None,
    };
    let valid = issues.is_empty();
    RootProfileValidation {
        kind: "root_profile_validation",
        applied: false,
        runtime_probe_performed: false,
        valid,
        profile: RootProfileEcho {
            uid,
            gid,
            groups,
            capabilities,
            selinux_context,
            framework,
        },
        issues,
    }
}

/// Maximum number of caller-supplied grant entries accepted in one request.
pub const MAX_ROOT_GRANTS: usize = 128;

/// Maximum length in bytes of a normalized grant subject identifier.
pub const MAX_ROOT_GRANT_SUBJECT_LEN: usize = 64;

/// Fixed syntax allowlist for grant scopes. These labels are validation tokens
/// only and do not claim any mapping to a real device or root policy.
const ROOT_GRANT_SCOPES: [&str; 5] = ["shell", "filesystem", "network", "package", "settings"];

/// Fixed decision allowlist for grant entries.
const ROOT_GRANT_DECISIONS: [&str; 2] = ["allow", "deny"];

#[derive(Debug, Serialize)]
pub struct RootGrantIssue {
    pub field: &'static str,
    /// Index of the offending grant entry, or `None` for list-level issues.
    pub entry: Option<usize>,
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootGrantEcho {
    pub subject: String,
    pub scope: &'static str,
    pub decision: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootGrantCounts {
    pub total: usize,
    pub allow: usize,
    pub deny: usize,
}

#[derive(Debug, Serialize)]
pub struct RootGrantsValidation {
    pub kind: &'static str,
    pub applied: bool,
    pub runtime_probe_performed: bool,
    pub valid: bool,
    pub grants: Vec<RootGrantEcho>,
    pub counts: RootGrantCounts,
    pub issues: Vec<RootGrantIssue>,
}

fn push_grant_issue(
    issues: &mut Vec<RootGrantIssue>,
    field: &'static str,
    entry: Option<usize>,
    code: &'static str,
    message: &'static str,
) {
    issues.push(RootGrantIssue {
        field,
        entry,
        code,
        message,
    });
}

/// A subject is a bounded ASCII identifier. It is syntax only and is never
/// interpreted as a package name, user name, path or device object.
fn valid_root_grant_subject(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ROOT_GRANT_SUBJECT_LEN
        && value
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_alphanumeric())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn canonical_root_grant_scope(value: &str) -> Option<&'static str> {
    ROOT_GRANT_SCOPES
        .iter()
        .copied()
        .find(|scope| *scope == value)
}

fn canonical_root_grant_decision(value: &str) -> Option<&'static str> {
    ROOT_GRANT_DECISIONS
        .iter()
        .copied()
        .find(|decision| *decision == value)
}

/// Validates a caller-supplied list of `subject:scope:decision` grant specs.
/// This is pure syntax and allowlist validation: it performs no filesystem,
/// process, network or device probing, applies nothing, and does not claim
/// that any scope maps to real device policy. Output is sorted by subject then
/// scope, and identical `(subject, scope, decision)` entries are deduplicated.
pub fn validate_root_grants(grants: &[&str]) -> RootGrantsValidation {
    let mut issues = Vec::new();
    if grants.is_empty() {
        push_grant_issue(
            &mut issues,
            "grants",
            None,
            "empty_grants",
            "At least one grant is required.",
        );
    }
    if grants.len() > MAX_ROOT_GRANTS {
        push_grant_issue(
            &mut issues,
            "grants",
            None,
            "too_many_grants",
            "At most 128 grants are accepted.",
        );
    }
    let mut normalized: Vec<RootGrantEcho> = Vec::new();
    for (index, raw) in grants.iter().enumerate() {
        let mut segments = raw.split(':');
        let (Some(subject), Some(scope_raw), Some(decision_raw), None) = (
            segments.next(),
            segments.next(),
            segments.next(),
            segments.next(),
        ) else {
            push_grant_issue(
                &mut issues,
                "grant",
                Some(index),
                "malformed_grant",
                "Grant must be subject:scope:decision.",
            );
            continue;
        };
        let subject_ok = valid_root_grant_subject(subject);
        if !subject_ok {
            push_grant_issue(
                &mut issues,
                "subject",
                Some(index),
                "invalid_subject",
                "Subject must be 1-64 ASCII letters, digits, '.', '_' or '-', starting with a letter or digit.",
            );
        }
        let scope = canonical_root_grant_scope(scope_raw);
        if scope.is_none() {
            push_grant_issue(
                &mut issues,
                "scope",
                Some(index),
                "unknown_scope",
                "Scope must be shell, filesystem, network, package or settings.",
            );
        }
        let decision = canonical_root_grant_decision(decision_raw);
        if decision.is_none() {
            push_grant_issue(
                &mut issues,
                "decision",
                Some(index),
                "invalid_decision",
                "Decision must be allow or deny.",
            );
        }
        let (Some(scope), Some(decision)) = (scope, decision) else {
            continue;
        };
        if !subject_ok {
            continue;
        }
        if let Some(existing) = normalized
            .iter()
            .find(|grant| grant.subject.as_str() == subject && grant.scope == scope)
        {
            if existing.decision != decision {
                push_grant_issue(
                    &mut issues,
                    "decision",
                    Some(index),
                    "conflicting_decision",
                    "Conflicting decisions for the same subject and scope.",
                );
            }
        } else {
            normalized.push(RootGrantEcho {
                subject: subject.to_owned(),
                scope,
                decision,
            });
        }
    }
    normalized.sort_by(|left, right| {
        left.subject
            .cmp(&right.subject)
            .then_with(|| left.scope.cmp(right.scope))
    });
    let allow = normalized
        .iter()
        .filter(|grant| grant.decision == "allow")
        .count();
    let deny = normalized
        .iter()
        .filter(|grant| grant.decision == "deny")
        .count();
    let valid = issues.is_empty();
    RootGrantsValidation {
        kind: "root_grants_validation",
        applied: false,
        runtime_probe_performed: false,
        valid,
        counts: RootGrantCounts {
            total: normalized.len(),
            allow,
            deny,
        },
        grants: normalized,
        issues,
    }
}

pub const MAX_ROOT_MODULES: usize = 128;
pub const MAX_ROOT_MODULE_ID_LEN: usize = 64;
pub const MAX_ROOT_MODULE_EDGES: usize = 512;

const ROOT_MODULE_STATES: [&str; 2] = ["enabled", "disabled"];

#[derive(Debug, Serialize)]
pub struct RootModuleIssue {
    pub field: &'static str,
    /// Index of the offending entry within its own spec list, or `None`
    /// for list-level issues.
    pub entry: Option<usize>,
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootModuleEcho {
    pub id: String,
    pub state: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootModuleDependencyEcho {
    pub module: String,
    pub depends_on: String,
}

#[derive(Debug, Serialize)]
pub struct RootModuleConflictEcho {
    pub first: String,
    pub second: String,
}

#[derive(Debug, Serialize)]
pub struct RootModuleCounts {
    pub total: usize,
    pub enabled: usize,
    pub disabled: usize,
}

#[derive(Debug, Serialize)]
pub struct RootModulesValidation {
    pub kind: &'static str,
    pub applied: bool,
    pub runtime_probe_performed: bool,
    pub valid: bool,
    pub modules: Vec<RootModuleEcho>,
    pub dependencies: Vec<RootModuleDependencyEcho>,
    pub conflicts: Vec<RootModuleConflictEcho>,
    pub boot_order: Vec<String>,
    pub counts: RootModuleCounts,
    pub issues: Vec<RootModuleIssue>,
}

fn push_module_issue(
    issues: &mut Vec<RootModuleIssue>,
    field: &'static str,
    entry: Option<usize>,
    code: &'static str,
    message: &'static str,
) {
    issues.push(RootModuleIssue {
        field,
        entry,
        code,
        message,
    });
}

/// A module id is a bounded ASCII identifier. It is syntax only and is
/// never interpreted as a path, package name or device object.
fn valid_root_module_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ROOT_MODULE_ID_LEN
        && value
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_alphanumeric())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn canonical_root_module_state(value: &str) -> Option<&'static str> {
    ROOT_MODULE_STATES
        .iter()
        .copied()
        .find(|state| *state == value)
}

fn split_module_pair(raw: &str) -> Option<(&str, &str)> {
    let mut segments = raw.split(':');
    match (segments.next(), segments.next(), segments.next()) {
        (Some(first), Some(second), None) => Some((first, second)),
        _ => None,
    }
}

/// Validates caller-supplied module descriptors: `id:enabled|disabled`
/// module specs, `id:depends_on_id` dependency specs and `id:other_id`
/// conflict specs. This is pure syntax and consistency validation: it
/// performs no filesystem, process, network or device probing, applies
/// nothing, and does not claim any module exists or is loaded anywhere.
/// Identical entries deduplicate; conflicting states for one id are
/// reported rather than last-wins. `boot_order` is a deterministic
/// topological order (dependencies first, ties by id) of the enabled
/// modules, and is empty when a dependency cycle or an
/// enabled-depends-on-disabled issue exists.
pub fn validate_root_modules(
    modules: &[&str],
    dependencies: &[&str],
    conflicts: &[&str],
) -> RootModulesValidation {
    let mut issues = Vec::new();
    if modules.is_empty() {
        push_module_issue(
            &mut issues,
            "modules",
            None,
            "empty_modules",
            "At least one module is required.",
        );
    }
    if modules.len() > MAX_ROOT_MODULES {
        push_module_issue(
            &mut issues,
            "modules",
            None,
            "too_many_modules",
            "At most 128 modules are accepted.",
        );
    }
    if dependencies.len() > MAX_ROOT_MODULE_EDGES {
        push_module_issue(
            &mut issues,
            "dependencies",
            None,
            "too_many_dependencies",
            "At most 512 dependencies are accepted.",
        );
    }
    if conflicts.len() > MAX_ROOT_MODULE_EDGES {
        push_module_issue(
            &mut issues,
            "conflicts",
            None,
            "too_many_conflicts",
            "At most 512 conflicts are accepted.",
        );
    }

    let mut normalized: Vec<RootModuleEcho> = Vec::new();
    for (index, raw) in modules.iter().enumerate() {
        let Some((id, state_raw)) = split_module_pair(raw) else {
            push_module_issue(
                &mut issues,
                "module",
                Some(index),
                "malformed_module",
                "Module must be id:enabled or id:disabled.",
            );
            continue;
        };
        let id_ok = valid_root_module_id(id);
        if !id_ok {
            push_module_issue(
                &mut issues,
                "id",
                Some(index),
                "invalid_id",
                "Module id must be 1-64 ASCII letters, digits, '.', '_' or '-', starting with a letter or digit.",
            );
        }
        let state = canonical_root_module_state(state_raw);
        if state.is_none() {
            push_module_issue(
                &mut issues,
                "state",
                Some(index),
                "invalid_state",
                "Module state must be enabled or disabled.",
            );
        }
        let (true, Some(state)) = (id_ok, state) else {
            continue;
        };
        if let Some(existing) = normalized.iter().find(|module| module.id == id) {
            if existing.state != state {
                push_module_issue(
                    &mut issues,
                    "state",
                    Some(index),
                    "conflicting_state",
                    "Conflicting states for the same module id.",
                );
            }
        } else {
            normalized.push(RootModuleEcho {
                id: id.to_owned(),
                state,
            });
        }
    }
    normalized.sort_by(|left, right| left.id.cmp(&right.id));
    let state_of = |id: &str| {
        normalized
            .iter()
            .find(|module| module.id == id)
            .map(|module| module.state)
    };

    let mut normalized_dependencies: Vec<RootModuleDependencyEcho> = Vec::new();
    let mut has_disabled_dependency = false;
    for (index, raw) in dependencies.iter().enumerate() {
        let Some((module, depends_on)) = split_module_pair(raw) else {
            push_module_issue(
                &mut issues,
                "dependency",
                Some(index),
                "malformed_dependency",
                "Dependency must be id:depends_on_id.",
            );
            continue;
        };
        let (Some(module_state), Some(depends_on_state)) = (state_of(module), state_of(depends_on))
        else {
            push_module_issue(
                &mut issues,
                "dependency",
                Some(index),
                "unknown_module",
                "Dependency references an undeclared module id.",
            );
            continue;
        };
        if module == depends_on {
            push_module_issue(
                &mut issues,
                "dependency",
                Some(index),
                "self_dependency",
                "A module must not depend on itself.",
            );
            continue;
        }
        if normalized_dependencies
            .iter()
            .any(|dep| dep.module == module && dep.depends_on == depends_on)
        {
            continue;
        }
        if module_state == "enabled" && depends_on_state == "disabled" {
            has_disabled_dependency = true;
            push_module_issue(
                &mut issues,
                "dependency",
                Some(index),
                "disabled_dependency",
                "An enabled module depends on a disabled module.",
            );
        }
        normalized_dependencies.push(RootModuleDependencyEcho {
            module: module.to_owned(),
            depends_on: depends_on.to_owned(),
        });
    }
    normalized_dependencies.sort_by(|left, right| {
        left.module
            .cmp(&right.module)
            .then_with(|| left.depends_on.cmp(&right.depends_on))
    });

    // Cycle check over declared modules (Kahn): nodes that never reach
    // indegree zero participate in or hang below a dependency cycle.
    let mut indegree: Vec<(&str, usize)> = normalized
        .iter()
        .map(|module| {
            (
                module.id.as_str(),
                normalized_dependencies
                    .iter()
                    .filter(|dep| dep.module == module.id)
                    .count(),
            )
        })
        .collect();
    let mut queue: Vec<&str> = indegree
        .iter()
        .filter(|(_, degree)| *degree == 0)
        .map(|(id, _)| *id)
        .collect();
    let mut visited = 0usize;
    while let Some(id) = queue.pop() {
        visited += 1;
        for dep in normalized_dependencies
            .iter()
            .filter(|dep| dep.depends_on == id)
        {
            if let Some((_, degree)) = indegree
                .iter_mut()
                .find(|(node, _)| *node == dep.module.as_str())
            {
                *degree -= 1;
                if *degree == 0 {
                    queue.push(dep.module.as_str());
                }
            }
        }
    }
    let has_cycle = visited < normalized.len();
    if has_cycle {
        push_module_issue(
            &mut issues,
            "dependencies",
            None,
            "dependency_cycle",
            "Module dependencies contain a cycle.",
        );
    }

    let mut normalized_conflicts: Vec<RootModuleConflictEcho> = Vec::new();
    for (index, raw) in conflicts.iter().enumerate() {
        let Some((first, second)) = split_module_pair(raw) else {
            push_module_issue(
                &mut issues,
                "conflict",
                Some(index),
                "malformed_conflict",
                "Conflict must be id:other_id.",
            );
            continue;
        };
        let (Some(first_state), Some(second_state)) = (state_of(first), state_of(second)) else {
            push_module_issue(
                &mut issues,
                "conflict",
                Some(index),
                "unknown_module",
                "Conflict references an undeclared module id.",
            );
            continue;
        };
        if first == second {
            push_module_issue(
                &mut issues,
                "conflict",
                Some(index),
                "self_conflict",
                "A module must not conflict with itself.",
            );
            continue;
        }
        let (first, second) = if first < second {
            (first, second)
        } else {
            (second, first)
        };
        if normalized_conflicts
            .iter()
            .any(|conflict| conflict.first == first && conflict.second == second)
        {
            continue;
        }
        if first_state == "enabled" && second_state == "enabled" {
            push_module_issue(
                &mut issues,
                "conflict",
                Some(index),
                "conflicting_modules",
                "Conflicting modules are both enabled.",
            );
        }
        normalized_conflicts.push(RootModuleConflictEcho {
            first: first.to_owned(),
            second: second.to_owned(),
        });
    }
    normalized_conflicts.sort_by(|left, right| {
        left.first
            .cmp(&right.first)
            .then_with(|| left.second.cmp(&right.second))
    });

    // Deterministic boot order of enabled modules: repeatedly take the
    // lexicographically smallest enabled module whose enabled
    // dependencies are already placed.
    let mut boot_order: Vec<String> = Vec::new();
    if !has_cycle && !has_disabled_dependency {
        let enabled: Vec<&str> = normalized
            .iter()
            .filter(|module| module.state == "enabled")
            .map(|module| module.id.as_str())
            .collect();
        while boot_order.len() < enabled.len() {
            let next = enabled
                .iter()
                .copied()
                .filter(|id| !boot_order.iter().any(|placed| placed == id))
                .filter(|id| {
                    normalized_dependencies
                        .iter()
                        .filter(|dep| dep.module == *id)
                        .all(|dep| {
                            state_of(&dep.depends_on) != Some("enabled")
                                || boot_order.iter().any(|placed| placed == &dep.depends_on)
                        })
                })
                .min();
            let Some(next) = next else {
                // Unreachable without a cycle; fail closed with no order.
                boot_order.clear();
                break;
            };
            boot_order.push(next.to_owned());
        }
    }

    let enabled = normalized
        .iter()
        .filter(|module| module.state == "enabled")
        .count();
    let valid = issues.is_empty();
    RootModulesValidation {
        kind: "root_modules_validation",
        applied: false,
        runtime_probe_performed: false,
        valid,
        counts: RootModuleCounts {
            total: normalized.len(),
            enabled,
            disabled: normalized.len() - enabled,
        },
        modules: normalized,
        dependencies: normalized_dependencies,
        conflicts: normalized_conflicts,
        boot_order,
        issues,
    }
}

pub const MAX_ROOT_EXTENSIONS: usize = 128;
pub const MAX_ROOT_EXTENSION_ID_LEN: usize = 64;
pub const MAX_ROOT_EXTENSION_CAPABILITIES: usize = 512;

const ROOT_EXTENSION_STATES: [&str; 3] = ["enabled", "disabled", "unknown"];
const ROOT_EXTENSION_CAPABILITIES: [&str; 4] =
    ["susfs", "mount-lifecycle", "blacklist", "security-log"];

#[derive(Debug, Serialize)]
pub struct RootExtensionIssue {
    pub field: &'static str,
    /// Index of the offending entry within its own spec list, or `None`
    /// for list-level issues.
    pub entry: Option<usize>,
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootExtensionEcho {
    pub id: String,
    pub state: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootExtensionCapabilityEcho {
    pub id: String,
    pub capability: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootExtensionCounts {
    pub extensions: usize,
    pub enabled: usize,
    pub disabled: usize,
    pub unknown: usize,
    pub capabilities: usize,
}

#[derive(Debug, Serialize)]
pub struct RootExtensionsValidation {
    pub kind: &'static str,
    pub applied: bool,
    pub runtime_probe_performed: bool,
    pub valid: bool,
    pub extensions: Vec<RootExtensionEcho>,
    pub capabilities: Vec<RootExtensionCapabilityEcho>,
    pub counts: RootExtensionCounts,
    pub issues: Vec<RootExtensionIssue>,
}

fn push_extension_issue(
    issues: &mut Vec<RootExtensionIssue>,
    field: &'static str,
    entry: Option<usize>,
    code: &'static str,
    message: &'static str,
) {
    issues.push(RootExtensionIssue {
        field,
        entry,
        code,
        message,
    });
}

/// An extension id is a bounded lowercase ASCII identifier. It is syntax
/// only and is never interpreted as a path, package name or device object.
fn valid_root_extension_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ROOT_EXTENSION_ID_LEN
        && value
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
        })
}

fn canonical_root_extension_state(value: &str) -> Option<&'static str> {
    ROOT_EXTENSION_STATES
        .iter()
        .copied()
        .find(|state| *state == value)
}

fn canonical_root_extension_capability(value: &str) -> Option<&'static str> {
    ROOT_EXTENSION_CAPABILITIES
        .iter()
        .copied()
        .find(|capability| *capability == value)
}

fn split_extension_pair(raw: &str) -> Option<(&str, &str)> {
    let mut segments = raw.split(':');
    match (segments.next(), segments.next(), segments.next()) {
        (Some(first), Some(second), None) => Some((first, second)),
        _ => None,
    }
}

/// Validates caller-supplied extension descriptors: `id:enabled|disabled|unknown`
/// extension specs and `id:capability` capability specs. This is pure syntax
/// and consistency validation: it performs no filesystem, process, network or
/// device probing, applies nothing, and claims no extension existence, loaded
/// state or device/framework support. Capability tokens are abstract syntax
/// labels from a fixed allowlist. Identical entries deduplicate; conflicting
/// states for one id are reported rather than last-wins. A capability
/// referencing an undeclared extension or attached to a disabled extension is
/// an issue.
pub fn validate_root_extensions(
    extensions: &[&str],
    capabilities: &[&str],
) -> RootExtensionsValidation {
    let mut issues = Vec::new();
    if extensions.is_empty() {
        push_extension_issue(
            &mut issues,
            "extensions",
            None,
            "empty_extensions",
            "At least one extension is required.",
        );
    }
    if extensions.len() > MAX_ROOT_EXTENSIONS {
        push_extension_issue(
            &mut issues,
            "extensions",
            None,
            "too_many_extensions",
            "At most 128 extensions are accepted.",
        );
    }
    if capabilities.len() > MAX_ROOT_EXTENSION_CAPABILITIES {
        push_extension_issue(
            &mut issues,
            "capabilities",
            None,
            "too_many_capabilities",
            "At most 512 capabilities are accepted.",
        );
    }

    let mut normalized: Vec<RootExtensionEcho> = Vec::new();
    for (index, raw) in extensions.iter().enumerate() {
        let Some((id, state_raw)) = split_extension_pair(raw) else {
            push_extension_issue(
                &mut issues,
                "extension",
                Some(index),
                "malformed_extension",
                "Extension must be id:enabled, id:disabled or id:unknown.",
            );
            continue;
        };
        let id_ok = valid_root_extension_id(id);
        if !id_ok {
            push_extension_issue(
                &mut issues,
                "id",
                Some(index),
                "invalid_id",
                "Extension id must be 1-64 lowercase ASCII letters, digits, '_' or '-', starting with a letter or digit.",
            );
        }
        let state = canonical_root_extension_state(state_raw);
        if state.is_none() {
            push_extension_issue(
                &mut issues,
                "state",
                Some(index),
                "invalid_state",
                "Extension state must be enabled, disabled or unknown.",
            );
        }
        let (true, Some(state)) = (id_ok, state) else {
            continue;
        };
        if let Some(existing) = normalized.iter().find(|extension| extension.id == id) {
            if existing.state != state {
                push_extension_issue(
                    &mut issues,
                    "state",
                    Some(index),
                    "conflicting_state",
                    "Conflicting states for the same extension id.",
                );
            }
        } else {
            normalized.push(RootExtensionEcho {
                id: id.to_owned(),
                state,
            });
        }
    }
    normalized.sort_by(|left, right| left.id.cmp(&right.id));
    let state_of = |id: &str| {
        normalized
            .iter()
            .find(|extension| extension.id == id)
            .map(|extension| extension.state)
    };

    let mut normalized_capabilities: Vec<RootExtensionCapabilityEcho> = Vec::new();
    for (index, raw) in capabilities.iter().enumerate() {
        let Some((id, capability_raw)) = split_extension_pair(raw) else {
            push_extension_issue(
                &mut issues,
                "capability",
                Some(index),
                "malformed_capability",
                "Capability must be id:capability.",
            );
            continue;
        };
        let Some(state) = state_of(id) else {
            push_extension_issue(
                &mut issues,
                "capability",
                Some(index),
                "unknown_extension",
                "Capability references an undeclared extension id.",
            );
            continue;
        };
        let capability = canonical_root_extension_capability(capability_raw);
        if capability.is_none() {
            push_extension_issue(
                &mut issues,
                "capability",
                Some(index),
                "invalid_capability",
                "Capability must be susfs, mount-lifecycle, blacklist or security-log.",
            );
        }
        let Some(capability) = capability else {
            continue;
        };
        if normalized_capabilities
            .iter()
            .any(|entry| entry.id == id && entry.capability == capability)
        {
            continue;
        }
        if state == "disabled" {
            push_extension_issue(
                &mut issues,
                "capability",
                Some(index),
                "disabled_extension",
                "Capability is attached to a disabled extension.",
            );
        }
        normalized_capabilities.push(RootExtensionCapabilityEcho {
            id: id.to_owned(),
            capability,
        });
    }
    normalized_capabilities.sort_by(|left, right| {
        left.id
            .cmp(&right.id)
            .then_with(|| left.capability.cmp(right.capability))
    });

    let enabled = normalized
        .iter()
        .filter(|extension| extension.state == "enabled")
        .count();
    let disabled = normalized
        .iter()
        .filter(|extension| extension.state == "disabled")
        .count();
    let unknown = normalized
        .iter()
        .filter(|extension| extension.state == "unknown")
        .count();
    let extension_count = normalized.len();
    let capability_count = normalized_capabilities.len();
    let valid = issues.is_empty();
    RootExtensionsValidation {
        kind: "root_extensions_validation",
        applied: false,
        runtime_probe_performed: false,
        valid,
        counts: RootExtensionCounts {
            extensions: extension_count,
            enabled,
            disabled,
            unknown,
            capabilities: capability_count,
        },
        extensions: normalized,
        capabilities: normalized_capabilities,
        issues,
    }
}

pub const MAX_ROOT_INTEGRATIONS: usize = 128;
pub const MAX_ROOT_INTEGRATION_ID_LEN: usize = 64;
pub const MAX_ROOT_INTEGRATION_REQUIREMENTS: usize = 512;

const ROOT_INTEGRATION_STATES: [&str; 3] = ["linked", "unlinked", "unknown"];
const ROOT_INTEGRATION_CAPABILITIES: [&str; 3] =
    ["manager-interface", "zygisk-status", "lsposed-status"];

#[derive(Debug, Serialize)]
pub struct RootIntegrationIssue {
    pub field: &'static str,
    /// Index of the offending entry within its own spec list, or `None`
    /// for list-level issues.
    pub entry: Option<usize>,
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootIntegrationEcho {
    pub id: String,
    pub state: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootIntegrationRequirementEcho {
    pub id: String,
    pub capability: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootIntegrationCounts {
    pub integrations: usize,
    pub linked: usize,
    pub unlinked: usize,
    pub unknown: usize,
    pub requirements: usize,
}

#[derive(Debug, Serialize)]
pub struct RootIntegrationValidation {
    pub kind: &'static str,
    pub applied: bool,
    pub runtime_probe_performed: bool,
    pub valid: bool,
    pub integrations: Vec<RootIntegrationEcho>,
    pub requirements: Vec<RootIntegrationRequirementEcho>,
    pub counts: RootIntegrationCounts,
    pub issues: Vec<RootIntegrationIssue>,
}

fn push_integration_issue(
    issues: &mut Vec<RootIntegrationIssue>,
    field: &'static str,
    entry: Option<usize>,
    code: &'static str,
    message: &'static str,
) {
    issues.push(RootIntegrationIssue {
        field,
        entry,
        code,
        message,
    });
}

/// An integration id is a bounded lowercase ASCII identifier. It is syntax
/// only and is never interpreted as a package name, path or device object.
fn valid_root_integration_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ROOT_INTEGRATION_ID_LEN
        && value
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
        })
}

fn canonical_root_integration_state(value: &str) -> Option<&'static str> {
    ROOT_INTEGRATION_STATES
        .iter()
        .copied()
        .find(|state| *state == value)
}

fn canonical_root_integration_capability(value: &str) -> Option<&'static str> {
    ROOT_INTEGRATION_CAPABILITIES
        .iter()
        .copied()
        .find(|capability| *capability == value)
}

fn split_integration_pair(raw: &str) -> Option<(&str, &str)> {
    let mut segments = raw.split(':');
    match (segments.next(), segments.next(), segments.next()) {
        (Some(first), Some(second), None) => Some((first, second)),
        _ => None,
    }
}

/// Validates caller-supplied integration descriptors: `id:linked|unlinked|unknown`
/// integration specs and `id:capability` requirement specs. This is pure syntax
/// and consistency validation: it performs no filesystem, process, network or
/// device probing, applies nothing, does not impersonate or bypass any manager,
/// and claims no integration existence, attachment, loaded state or
/// device/framework support. Capability tokens are abstract syntax labels from
/// a fixed allowlist. Identical entries deduplicate; conflicting states for one
/// id are reported rather than last-wins. A requirement referencing an
/// undeclared integration or attached to an unlinked integration is an issue.
pub fn validate_root_integration(
    integrations: &[&str],
    requirements: &[&str],
) -> RootIntegrationValidation {
    let mut issues = Vec::new();
    if integrations.is_empty() {
        push_integration_issue(
            &mut issues,
            "integrations",
            None,
            "empty_integrations",
            "At least one integration is required.",
        );
    }
    if integrations.len() > MAX_ROOT_INTEGRATIONS {
        push_integration_issue(
            &mut issues,
            "integrations",
            None,
            "too_many_integrations",
            "At most 128 integrations are accepted.",
        );
    }
    if requirements.len() > MAX_ROOT_INTEGRATION_REQUIREMENTS {
        push_integration_issue(
            &mut issues,
            "requirements",
            None,
            "too_many_requirements",
            "At most 512 requirements are accepted.",
        );
    }

    let mut normalized: Vec<RootIntegrationEcho> = Vec::new();
    for (index, raw) in integrations.iter().enumerate() {
        let Some((id, state_raw)) = split_integration_pair(raw) else {
            push_integration_issue(
                &mut issues,
                "integration",
                Some(index),
                "malformed_integration",
                "Integration must be id:linked, id:unlinked or id:unknown.",
            );
            continue;
        };
        let id_ok = valid_root_integration_id(id);
        if !id_ok {
            push_integration_issue(
                &mut issues,
                "id",
                Some(index),
                "invalid_id",
                "Integration id must be 1-64 lowercase ASCII letters, digits, '_' or '-', starting with a letter or digit.",
            );
        }
        let state = canonical_root_integration_state(state_raw);
        if state.is_none() {
            push_integration_issue(
                &mut issues,
                "state",
                Some(index),
                "invalid_state",
                "Integration state must be linked, unlinked or unknown.",
            );
        }
        let (true, Some(state)) = (id_ok, state) else {
            continue;
        };
        if let Some(existing) = normalized.iter().find(|integration| integration.id == id) {
            if existing.state != state {
                push_integration_issue(
                    &mut issues,
                    "state",
                    Some(index),
                    "conflicting_state",
                    "Conflicting states for the same integration id.",
                );
            }
        } else {
            normalized.push(RootIntegrationEcho {
                id: id.to_owned(),
                state,
            });
        }
    }
    normalized.sort_by(|left, right| left.id.cmp(&right.id));
    let state_of = |id: &str| {
        normalized
            .iter()
            .find(|integration| integration.id == id)
            .map(|integration| integration.state)
    };

    let mut normalized_requirements: Vec<RootIntegrationRequirementEcho> = Vec::new();
    for (index, raw) in requirements.iter().enumerate() {
        let Some((id, capability_raw)) = split_integration_pair(raw) else {
            push_integration_issue(
                &mut issues,
                "requirement",
                Some(index),
                "malformed_requirement",
                "Requirement must be id:capability.",
            );
            continue;
        };
        let Some(state) = state_of(id) else {
            push_integration_issue(
                &mut issues,
                "requirement",
                Some(index),
                "unknown_integration",
                "Requirement references an undeclared integration id.",
            );
            continue;
        };
        let capability = canonical_root_integration_capability(capability_raw);
        if capability.is_none() {
            push_integration_issue(
                &mut issues,
                "requirement",
                Some(index),
                "invalid_capability",
                "Capability must be manager-interface, zygisk-status or lsposed-status.",
            );
        }
        let Some(capability) = capability else {
            continue;
        };
        if normalized_requirements
            .iter()
            .any(|entry| entry.id == id && entry.capability == capability)
        {
            continue;
        }
        if state == "unlinked" {
            push_integration_issue(
                &mut issues,
                "requirement",
                Some(index),
                "unlinked_integration",
                "Requirement is attached to an unlinked integration.",
            );
        }
        normalized_requirements.push(RootIntegrationRequirementEcho {
            id: id.to_owned(),
            capability,
        });
    }
    normalized_requirements.sort_by(|left, right| {
        left.id
            .cmp(&right.id)
            .then_with(|| left.capability.cmp(right.capability))
    });

    let linked = normalized
        .iter()
        .filter(|integration| integration.state == "linked")
        .count();
    let unlinked = normalized
        .iter()
        .filter(|integration| integration.state == "unlinked")
        .count();
    let unknown = normalized
        .iter()
        .filter(|integration| integration.state == "unknown")
        .count();
    let integration_count = normalized.len();
    let requirement_count = normalized_requirements.len();
    let valid = issues.is_empty();
    RootIntegrationValidation {
        kind: "root_integration_validation",
        applied: false,
        runtime_probe_performed: false,
        valid,
        counts: RootIntegrationCounts {
            integrations: integration_count,
            linked,
            unlinked,
            unknown,
            requirements: requirement_count,
        },
        integrations: normalized,
        requirements: normalized_requirements,
        issues,
    }
}

pub const MAX_ROOT_AUDIT_EVENTS: usize = 256;
pub const MAX_ROOT_AUDIT_ID_LEN: usize = 64;

const ROOT_AUDIT_CATEGORIES: [&str; 4] = ["authorization", "configuration", "module", "system"];
const ROOT_AUDIT_OUTCOMES: [&str; 4] = ["allowed", "denied", "error", "unknown"];

#[derive(Debug, Serialize)]
pub struct RootAuditIssue {
    pub field: &'static str,
    /// Index of the offending entry within the events list, or `None`
    /// for list-level issues.
    pub entry: Option<usize>,
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootAuditEventEcho {
    pub id: String,
    pub category: &'static str,
    pub outcome: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootAuditCounts {
    pub events: usize,
    pub allowed: usize,
    pub denied: usize,
    pub error: usize,
    pub unknown: usize,
}

#[derive(Debug, Serialize)]
pub struct RootAuditValidation {
    pub kind: &'static str,
    pub applied: bool,
    pub runtime_probe_performed: bool,
    pub valid: bool,
    pub events: Vec<RootAuditEventEcho>,
    pub counts: RootAuditCounts,
    pub issues: Vec<RootAuditIssue>,
}

fn push_audit_issue(
    issues: &mut Vec<RootAuditIssue>,
    field: &'static str,
    entry: Option<usize>,
    code: &'static str,
    message: &'static str,
) {
    issues.push(RootAuditIssue {
        field,
        entry,
        code,
        message,
    });
}

/// An audit event id is a bounded lowercase ASCII identifier. It is syntax
/// only and is never interpreted as a log record, path, package or device
/// object.
fn valid_root_audit_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ROOT_AUDIT_ID_LEN
        && value
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
        })
}

fn canonical_root_audit_category(value: &str) -> Option<&'static str> {
    ROOT_AUDIT_CATEGORIES
        .iter()
        .copied()
        .find(|category| *category == value)
}

fn canonical_root_audit_outcome(value: &str) -> Option<&'static str> {
    ROOT_AUDIT_OUTCOMES
        .iter()
        .copied()
        .find(|outcome| *outcome == value)
}

/// Validates caller-supplied audit event descriptors: `id:category:outcome`
/// abstract syntax tokens. This is pure syntax and consistency validation: it
/// reads no audit log, performs no filesystem, process, network or device
/// probing, applies nothing, and claims no event existence or device state.
/// Categories and outcomes are fixed allowlists; identical entries
/// deduplicate and conflicting outcomes for one id and category are reported
/// rather than last-wins, while the echo retains the first accepted outcome.
pub fn validate_root_audit(events: &[&str]) -> RootAuditValidation {
    let mut issues = Vec::new();
    if events.is_empty() {
        push_audit_issue(
            &mut issues,
            "events",
            None,
            "empty_events",
            "At least one audit event is required.",
        );
    }
    if events.len() > MAX_ROOT_AUDIT_EVENTS {
        push_audit_issue(
            &mut issues,
            "events",
            None,
            "too_many_events",
            "At most 256 audit events are accepted.",
        );
    }
    let mut normalized: Vec<RootAuditEventEcho> = Vec::new();
    for (index, raw) in events.iter().enumerate() {
        let mut segments = raw.split(':');
        let (Some(id), Some(category_raw), Some(outcome_raw), None) = (
            segments.next(),
            segments.next(),
            segments.next(),
            segments.next(),
        ) else {
            push_audit_issue(
                &mut issues,
                "event",
                Some(index),
                "malformed_event",
                "Audit event must be id:category:outcome.",
            );
            continue;
        };
        let id_ok = valid_root_audit_id(id);
        if !id_ok {
            push_audit_issue(
                &mut issues,
                "id",
                Some(index),
                "invalid_id",
                "Audit event id must be 1-64 lowercase ASCII letters, digits, '_' or '-', starting with a letter or digit.",
            );
        }
        let category = canonical_root_audit_category(category_raw);
        if category.is_none() {
            push_audit_issue(
                &mut issues,
                "category",
                Some(index),
                "unknown_category",
                "Audit category must be authorization, configuration, module or system.",
            );
        }
        let outcome = canonical_root_audit_outcome(outcome_raw);
        if outcome.is_none() {
            push_audit_issue(
                &mut issues,
                "outcome",
                Some(index),
                "unknown_outcome",
                "Audit outcome must be allowed, denied, error or unknown.",
            );
        }
        let (Some(category), Some(outcome)) = (category, outcome) else {
            continue;
        };
        if !id_ok {
            continue;
        }
        if let Some(existing) = normalized
            .iter()
            .find(|event| event.id == id && event.category == category)
        {
            if existing.outcome != outcome {
                push_audit_issue(
                    &mut issues,
                    "outcome",
                    Some(index),
                    "conflicting_outcome",
                    "Conflicting outcomes for the same audit event id and category.",
                );
            }
        } else {
            normalized.push(RootAuditEventEcho {
                id: id.to_owned(),
                category,
                outcome,
            });
        }
    }
    normalized.sort_by(|left, right| {
        left.id
            .cmp(&right.id)
            .then_with(|| left.category.cmp(right.category))
    });
    let allowed = normalized
        .iter()
        .filter(|event| event.outcome == "allowed")
        .count();
    let denied = normalized
        .iter()
        .filter(|event| event.outcome == "denied")
        .count();
    let error = normalized
        .iter()
        .filter(|event| event.outcome == "error")
        .count();
    let unknown = normalized
        .iter()
        .filter(|event| event.outcome == "unknown")
        .count();
    let event_count = normalized.len();
    let valid = issues.is_empty();
    RootAuditValidation {
        kind: "root_audit_validation",
        applied: false,
        runtime_probe_performed: false,
        valid,
        counts: RootAuditCounts {
            events: event_count,
            allowed,
            denied,
            error,
            unknown,
        },
        events: normalized,
        issues,
    }
}

pub const MAX_ROOT_POLICY_RULES: usize = 256;
pub const MAX_ROOT_POLICY_ID_LEN: usize = 64;

const ROOT_POLICY_EFFECTS: [&str; 3] = ["allow", "deny", "audit"];
const ROOT_POLICY_SCOPES: [&str; 4] = ["authorization", "configuration", "module", "system"];

#[derive(Debug, Serialize)]
pub struct RootPolicyIssue {
    pub field: &'static str,
    /// Index of the offending entry within the rules list, or `None`
    /// for list-level issues.
    pub entry: Option<usize>,
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootPolicyRuleEcho {
    pub id: String,
    pub effect: &'static str,
    pub scope: &'static str,
}

#[derive(Debug, Serialize)]
pub struct RootPolicyCounts {
    pub rules: usize,
    pub allow: usize,
    pub deny: usize,
    pub audit: usize,
}

#[derive(Debug, Serialize)]
pub struct RootPolicyValidation {
    pub kind: &'static str,
    pub applied: bool,
    pub runtime_probe_performed: bool,
    pub valid: bool,
    pub rules: Vec<RootPolicyRuleEcho>,
    pub counts: RootPolicyCounts,
    pub issues: Vec<RootPolicyIssue>,
}

fn push_policy_issue(
    issues: &mut Vec<RootPolicyIssue>,
    field: &'static str,
    entry: Option<usize>,
    code: &'static str,
    message: &'static str,
) {
    issues.push(RootPolicyIssue {
        field,
        entry,
        code,
        message,
    });
}

/// A policy rule id is a bounded lowercase ASCII identifier. It is syntax only
/// and is never interpreted as a policy file entry, path, package or device
/// object.
fn valid_root_policy_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ROOT_POLICY_ID_LEN
        && value
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
        })
}

fn canonical_root_policy_effect(value: &str) -> Option<&'static str> {
    ROOT_POLICY_EFFECTS
        .iter()
        .copied()
        .find(|effect| *effect == value)
}

fn canonical_root_policy_scope(value: &str) -> Option<&'static str> {
    ROOT_POLICY_SCOPES
        .iter()
        .copied()
        .find(|scope| *scope == value)
}

/// Validates caller-supplied abstract policy rules: `id:effect:scope` syntax
/// tokens. This is pure syntax and consistency validation: it reads no policy
/// file or log, performs no filesystem, process, network or device probing,
/// applies nothing, and claims no device policy exists. Effects and scopes are
/// fixed allowlists; identical entries deduplicate and conflicting effects for
/// one id and scope are reported rather than last-wins, while the echo retains
/// the first accepted effect.
pub fn validate_root_policy(rules: &[&str]) -> RootPolicyValidation {
    let mut issues = Vec::new();
    if rules.is_empty() {
        push_policy_issue(
            &mut issues,
            "rules",
            None,
            "empty_rules",
            "At least one policy rule is required.",
        );
    }
    if rules.len() > MAX_ROOT_POLICY_RULES {
        push_policy_issue(
            &mut issues,
            "rules",
            None,
            "too_many_rules",
            "At most 256 policy rules are accepted.",
        );
    }
    let mut normalized: Vec<RootPolicyRuleEcho> = Vec::new();
    for (index, raw) in rules.iter().enumerate() {
        let mut segments = raw.split(':');
        let (Some(id), Some(effect_raw), Some(scope_raw), None) = (
            segments.next(),
            segments.next(),
            segments.next(),
            segments.next(),
        ) else {
            push_policy_issue(
                &mut issues,
                "rule",
                Some(index),
                "malformed_rule",
                "Policy rule must be id:effect:scope.",
            );
            continue;
        };
        let id_ok = valid_root_policy_id(id);
        if !id_ok {
            push_policy_issue(
                &mut issues,
                "id",
                Some(index),
                "invalid_id",
                "Policy rule id must be 1-64 lowercase ASCII letters, digits, '_' or '-', starting with a letter or digit.",
            );
        }
        let effect = canonical_root_policy_effect(effect_raw);
        if effect.is_none() {
            push_policy_issue(
                &mut issues,
                "effect",
                Some(index),
                "unknown_effect",
                "Policy effect must be allow, deny or audit.",
            );
        }
        let scope = canonical_root_policy_scope(scope_raw);
        if scope.is_none() {
            push_policy_issue(
                &mut issues,
                "scope",
                Some(index),
                "unknown_scope",
                "Policy scope must be authorization, configuration, module or system.",
            );
        }
        let (Some(effect), Some(scope)) = (effect, scope) else {
            continue;
        };
        if !id_ok {
            continue;
        }
        if let Some(existing) = normalized
            .iter()
            .find(|rule| rule.id == id && rule.scope == scope)
        {
            if existing.effect != effect {
                push_policy_issue(
                    &mut issues,
                    "effect",
                    Some(index),
                    "conflicting_effect",
                    "Conflicting effects for the same policy rule id and scope.",
                );
            }
        } else {
            normalized.push(RootPolicyRuleEcho {
                id: id.to_owned(),
                effect,
                scope,
            });
        }
    }
    normalized.sort_by(|left, right| {
        left.id
            .cmp(&right.id)
            .then_with(|| left.scope.cmp(right.scope))
    });
    let allow = normalized
        .iter()
        .filter(|rule| rule.effect == "allow")
        .count();
    let deny = normalized
        .iter()
        .filter(|rule| rule.effect == "deny")
        .count();
    let audit = normalized
        .iter()
        .filter(|rule| rule.effect == "audit")
        .count();
    let rule_count = normalized.len();
    let valid = issues.is_empty();
    RootPolicyValidation {
        kind: "root_policy_validation",
        applied: false,
        runtime_probe_performed: false,
        valid,
        counts: RootPolicyCounts {
            rules: rule_count,
            allow,
            deny,
            audit,
        },
        rules: normalized,
        issues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_input_is_unknown() {
        assert!(capabilities(None)
            .unwrap()
            .iter()
            .all(|c| c.supported.is_none()
                && c.enabled.is_none()
                && c.verification == Verification::Unknown));
    }

    #[test]
    fn fixture_preserves_config_vs_runtime_and_missing_vs_disabled() {
        let input = include_bytes!("../../tests/fixtures/kernel.config");
        for (id, expected, verification, state) in [
            (
                "container.pid_namespace",
                Some(false),
                Verification::Config,
                State::Unsupported,
            ),
            (
                "container.user_namespace",
                Some(true),
                Verification::Config,
                State::Unknown,
            ),
            ("vm.kvm", None, Verification::Unknown, State::Unknown),
            (
                "vm.virtio_net",
                Some(true),
                Verification::Config,
                State::Unknown,
            ),
        ] {
            let result = feature(id, Some(input)).unwrap();
            assert_eq!(
                (
                    result.supported,
                    result.enabled,
                    result.verification,
                    result.state
                ),
                (expected, None, verification, state)
            );
        }
    }

    #[test]
    fn conflicts_and_invalid_values_fail_closed() {
        assert_eq!(
            capabilities(Some(b"CONFIG_KVM=y\nCONFIG_KVM=m")).unwrap_err(),
            ProbeError::ConflictingConfig
        );
        assert_eq!(
            capabilities(Some(b"CONFIG_KVM=yes")).unwrap_err(),
            ProbeError::InvalidConfig
        );
        assert!(capabilities(Some(b"CONFIG_KVM=n\n# CONFIG_KVM is not set\n")).is_ok());
    }

    #[test]
    fn size_encoding_and_unknown_ids_are_checked() {
        assert_eq!(
            capabilities(Some(&vec![b' '; MAX_CONFIG_BYTES + 1])).unwrap_err(),
            ProbeError::TooLarge
        );
        assert_eq!(
            capabilities(Some(&[0xff])).unwrap_err(),
            ProbeError::InvalidEncoding
        );
        assert_eq!(
            feature("vm.missing", None).unwrap_err(),
            ProbeError::UnknownFeature
        );
    }

    #[test]
    fn dependencies_are_registered_and_consistent() {
        for feature in &FEATURES {
            for dependency in feature.dependencies {
                assert!(
                    FEATURES.iter().any(|f| f.id == *dependency),
                    "{} depends on unregistered {dependency}",
                    feature.id
                );
                assert_ne!(feature.id, *dependency);
            }
        }
        let row = feature("storage.f2fs_lz4", None).unwrap();
        assert_eq!(row.dependencies, &["storage.f2fs_compression"][..]);
        assert_eq!(row.state, State::Unknown);
    }

    #[test]
    fn enabled_feature_with_disabled_dependency_is_conflict() {
        // Direct dependency explicitly off.
        let row = feature(
            "memory.zram_writeback",
            Some(b"CONFIG_ZRAM_WRITEBACK=y\n# CONFIG_ZRAM is not set\n"),
        )
        .unwrap();
        assert_eq!(row.supported, Some(true));
        assert_eq!(row.enabled, None);
        assert_eq!(row.verification, Verification::Config);
        assert_eq!(row.state, State::Conflict);

        // Transitive: compression unrecorded (unknown), f2fs itself off.
        let row = feature(
            "storage.f2fs_lz4",
            Some(b"CONFIG_F2FS_FS_LZ4=y\n# CONFIG_F2FS_FS is not set\n"),
        )
        .unwrap();
        assert_eq!(row.state, State::Conflict);
    }

    #[test]
    fn missing_or_enabled_dependency_is_not_conflict() {
        for input in [
            &b"CONFIG_ZRAM_WRITEBACK=y\n"[..],
            &b"CONFIG_ZRAM_WRITEBACK=y\nCONFIG_ZRAM=m\n"[..],
            // Feature itself off stays unsupported, never conflict.
            &b"# CONFIG_ZRAM_WRITEBACK is not set\n# CONFIG_ZRAM is not set\n"[..],
        ] {
            let row = feature("memory.zram_writeback", Some(input)).unwrap();
            assert_ne!(row.state, State::Conflict, "{input:?}");
        }
        let row = feature(
            "memory.zram_writeback",
            Some(b"# CONFIG_ZRAM_WRITEBACK is not set\n# CONFIG_ZRAM is not set\n"),
        )
        .unwrap();
        assert_eq!(row.state, State::Unsupported);
    }

    #[test]
    fn plan_closure_orders_dependencies_before_dependents() {
        let result = plan(&["storage.f2fs_lz4"], None).unwrap();
        let ids: Vec<_> = result.steps.iter().map(|step| step.id).collect();
        assert_eq!(
            ids,
            [
                "storage.f2fs",
                "storage.f2fs_compression",
                "storage.f2fs_lz4"
            ]
        );
        assert_eq!(result.kind, "plan");
        assert!(!result.applied);
        assert!(!result.runtime_probe_performed);
        assert_eq!(result.requested, vec!["storage.f2fs_lz4"]);
        assert_eq!(
            result
                .steps
                .iter()
                .filter(|step| step.requested)
                .map(|step| step.id)
                .collect::<Vec<_>>(),
            vec!["storage.f2fs_lz4"]
        );
        assert!(!result.requires_reboot);
        assert!(result.blockers.is_empty());
    }

    #[test]
    fn plan_deduplicates_requested_ids_preserving_first_order() {
        let result = plan(
            &[
                "storage.f2fs_lz4",
                "storage.f2fs_lz4",
                "memory.zram",
                "storage.f2fs",
            ],
            None,
        )
        .unwrap();
        assert_eq!(
            result.requested,
            vec!["storage.f2fs_lz4", "memory.zram", "storage.f2fs"]
        );
        let ids: Vec<_> = result.steps.iter().map(|step| step.id).collect();
        assert_eq!(
            ids,
            [
                "storage.f2fs",
                "storage.f2fs_compression",
                "storage.f2fs_lz4",
                "memory.zram"
            ]
        );
        let f2fs = result
            .steps
            .iter()
            .find(|step| step.id == "storage.f2fs")
            .unwrap();
        assert!(f2fs.requested);
    }

    #[test]
    fn plan_rejects_unknown_and_empty_requests() {
        assert_eq!(
            plan(&["vm.missing"], None).unwrap_err(),
            ProbeError::UnknownFeature
        );
        assert_eq!(plan(&[], None).unwrap_err(), ProbeError::InvalidCommand);
    }

    #[test]
    fn plan_reports_off_dependency_blocker_enable_action_and_reboot() {
        let result = plan(
            &["memory.zram_writeback"],
            Some(b"CONFIG_ZRAM_WRITEBACK=y\n# CONFIG_ZRAM is not set\n"),
        )
        .unwrap();
        assert_eq!(result.steps.len(), 2);
        let zram = &result.steps[0];
        assert_eq!(zram.id, "memory.zram");
        assert!(!zram.requested);
        assert_eq!(zram.current, CurrentState::Off);
        assert_eq!(zram.action, PlanAction::EnableInConfig);
        assert!(zram.requires_reboot);
        let writeback = &result.steps[1];
        assert_eq!(writeback.id, "memory.zram_writeback");
        assert!(writeback.requested);
        assert_eq!(writeback.current, CurrentState::BuiltIn);
        assert_eq!(writeback.action, PlanAction::AlreadyConfigured);
        assert!(!writeback.requires_reboot);
        assert!(result.requires_reboot);
        assert_eq!(result.blockers.len(), 1);
        let blocker = &result.blockers[0];
        assert_eq!(blocker.id, "memory.zram_writeback");
        assert_eq!(blocker.reason, "dependency_explicitly_off");
        assert_eq!(blocker.dependency, "memory.zram");

        let enabled = plan(&["memory.zram"], Some(b"# CONFIG_ZRAM is not set\n")).unwrap();
        assert_eq!(enabled.steps[0].action, PlanAction::EnableInConfig);
        assert!(enabled.steps[0].requires_reboot);
        assert!(enabled.requires_reboot);
        assert!(enabled.blockers.is_empty());
    }

    #[test]
    fn plan_without_config_keeps_unknown_states() {
        let result = plan(&["memory.zram_writeback"], None).unwrap();
        assert!(result.steps.iter().all(|step| {
            step.current == CurrentState::Unknown
                && step.action == PlanAction::UnknownCurrentState
                && !step.requires_reboot
        }));
        assert!(!result.requires_reboot);
        assert!(result.blockers.is_empty());
    }

    #[test]
    fn plan_reports_already_configured_built_in_and_module_options() {
        let built_in = plan(&["memory.zram"], Some(b"CONFIG_ZRAM=y\n")).unwrap();
        assert_eq!(built_in.steps[0].current, CurrentState::BuiltIn);
        assert_eq!(built_in.steps[0].action, PlanAction::AlreadyConfigured);
        assert!(!built_in.steps[0].requires_reboot);
        let module = plan(&["memory.zram"], Some(b"CONFIG_ZRAM=m\n")).unwrap();
        assert_eq!(module.steps[0].current, CurrentState::Module);
        assert_eq!(module.steps[0].action, PlanAction::AlreadyConfigured);
        assert!(!module.steps[0].requires_reboot);
        assert!(!module.requires_reboot);
        assert!(module.blockers.is_empty());
    }

    #[test]
    fn root_detection_without_evidence_lists_every_framework_as_none() {
        let result = classify_root_evidence(&[]).unwrap();
        assert_eq!(result.kind, "root_detection");
        assert!(!result.runtime_probe_performed);
        assert!(!result.ambiguous);
        assert_eq!(result.candidates.len(), 9);
        assert!(result.candidates.iter().all(|candidate| {
            candidate.state == RootEvidenceState::None && candidate.matched_evidence.is_empty()
        }));
        let ids: Vec<_> = result
            .candidates
            .iter()
            .map(|candidate| candidate.id)
            .collect();
        assert_eq!(
            ids,
            [
                "kernelsu",
                "kernelsu-next",
                "sukisu-nova",
                "sukisu-ultra",
                "resukisu",
                "bakasu",
                "kowsu-pro",
                "magisk",
                "apatch"
            ]
        );
    }

    #[test]
    fn root_detection_asserts_a_single_framework_without_ambiguity() {
        let result = classify_root_evidence(&["kernelsu:manager"]).unwrap();
        assert!(!result.ambiguous);
        let asserted: Vec<_> = result
            .candidates
            .iter()
            .filter(|candidate| candidate.state == RootEvidenceState::Asserted)
            .map(|candidate| (candidate.id, candidate.matched_evidence.clone()))
            .collect();
        assert_eq!(asserted, vec![("kernelsu", vec!["kernelsu:manager"])]);
    }

    #[test]
    fn root_detection_combines_markers_for_one_framework_preserving_order() {
        let result =
            classify_root_evidence(&["sukisu-nova:modules", "sukisu-nova:manager"]).unwrap();
        assert!(!result.ambiguous);
        let candidate = result
            .candidates
            .iter()
            .find(|candidate| candidate.id == "sukisu-nova")
            .unwrap();
        assert_eq!(candidate.state, RootEvidenceState::Asserted);
        assert_eq!(
            candidate.matched_evidence,
            vec!["sukisu-nova:modules", "sukisu-nova:manager"]
        );
    }

    #[test]
    fn root_detection_marks_multiple_asserted_frameworks_ambiguous() {
        let result = classify_root_evidence(&["magisk:manager", "apatch:authorization"]).unwrap();
        assert!(result.ambiguous);
        for (id, token) in [
            ("magisk", "magisk:manager"),
            ("apatch", "apatch:authorization"),
        ] {
            let candidate = result
                .candidates
                .iter()
                .find(|candidate| candidate.id == id)
                .unwrap();
            assert_eq!(candidate.state, RootEvidenceState::Asserted);
            assert_eq!(candidate.matched_evidence, vec![token]);
        }
        assert_eq!(
            result
                .candidates
                .iter()
                .filter(|candidate| candidate.state == RootEvidenceState::Asserted)
                .count(),
            2
        );
    }

    #[test]
    fn root_detection_deduplicates_repeated_evidence_tokens() {
        let result = classify_root_evidence(&[
            "resukisu:modules",
            "resukisu:modules",
            "resukisu:manager",
            "resukisu:manager",
        ])
        .unwrap();
        assert!(!result.ambiguous);
        let asserted: Vec<_> = result
            .candidates
            .iter()
            .filter(|candidate| candidate.state == RootEvidenceState::Asserted)
            .collect();
        assert_eq!(asserted.len(), 1);
        assert_eq!(asserted[0].id, "resukisu");
        assert_eq!(
            asserted[0].matched_evidence,
            vec!["resukisu:modules", "resukisu:manager"]
        );
    }

    #[test]
    fn root_detection_rejects_unknown_or_malformed_evidence_tokens() {
        for token in [
            "",
            "magisk",
            "unknown:manager",
            "magisk:unknown",
            "magisk:manager:extra",
            "Magisk:manager",
            "/data/adb/magisk",
        ] {
            assert_eq!(
                classify_root_evidence(&[token]).unwrap_err(),
                ProbeError::UnknownEvidence,
                "{token:?}"
            );
        }
        assert_eq!(ProbeError::UnknownEvidence.code(), "unknown_evidence");
    }

    #[test]
    fn root_detection_allowlist_has_2_to_3_unique_abstract_markers_per_framework() {
        let mut all_tokens = Vec::new();
        for framework in &ROOT_FRAMEWORKS {
            assert!(
                (2..=3).contains(&framework.evidence.len()),
                "{} has {} markers",
                framework.id,
                framework.evidence.len()
            );
            for token in framework.evidence {
                assert!(token.starts_with(framework.id));
                assert!(token.contains(':'));
                assert!(!all_tokens.contains(token), "duplicate token {token}");
                all_tokens.push(*token);
            }
        }
    }

    #[test]
    fn root_profile_full_valid_profile_is_normalized_without_applying() {
        let input = RootProfileInput {
            uid: Some("1000"),
            gid: Some("1000"),
            groups: Some("2000,1000,1000"),
            capabilities: Some("CAP_NET_RAW,CAP_NET_ADMIN,CAP_NET_RAW"),
            selinux_context: Some("u:r:su:s0-s15:c0,c1"),
            framework: Some("magisk"),
        };
        let result = validate_root_profile(&input);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.kind, "root_profile_validation");
        assert!(!result.applied);
        assert!(!result.runtime_probe_performed);
        assert_eq!(result.profile.uid, Some(1000));
        assert_eq!(result.profile.gid, Some(1000));
        assert_eq!(result.profile.groups, vec![1000, 2000]);
        assert_eq!(
            result.profile.capabilities,
            vec!["CAP_NET_ADMIN", "CAP_NET_RAW"]
        );
        assert_eq!(
            result.profile.selinux_context.as_deref(),
            Some("u:r:su:s0-s15:c0,c1")
        );
        assert_eq!(result.profile.framework, Some("magisk"));
    }

    #[test]
    fn root_profile_rejects_uid_overflow_negative_and_non_numeric() {
        for (raw, code) in [
            ("4294967296", "out_of_range"),
            ("999999999999999999999999999999999999999", "out_of_range"),
            ("-1", "invalid_number"),
            ("1_000", "invalid_number"),
            ("", "invalid_number"),
        ] {
            let input = RootProfileInput {
                uid: Some(raw),
                ..RootProfileInput::default()
            };
            let result = validate_root_profile(&input);
            assert!(!result.valid, "{raw:?}");
            assert_eq!(result.profile.uid, None, "{raw:?}");
            assert_eq!(result.issues.len(), 1, "{raw:?}");
            assert_eq!(result.issues[0].field, "uid", "{raw:?}");
            assert_eq!(result.issues[0].code, code, "{raw:?}");
        }
        let maximum = validate_root_profile(&RootProfileInput {
            uid: Some("4294967295"),
            ..RootProfileInput::default()
        });
        assert!(maximum.valid);
        assert_eq!(maximum.profile.uid, Some(u32::MAX));
    }

    #[test]
    fn root_profile_deduplicates_and_sorts_groups() {
        let result = validate_root_profile(&RootProfileInput {
            groups: Some("30,10,20,10,30,20"),
            ..RootProfileInput::default()
        });
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.profile.groups, vec![10, 20, 30]);
    }

    #[test]
    fn root_profile_reports_unknown_capabilities_and_keeps_known_ones() {
        let result = validate_root_profile(&RootProfileInput {
            capabilities: Some("CAP_NET_RAW,CAP_NOT_REAL,CAP_NET_RAW"),
            ..RootProfileInput::default()
        });
        assert!(!result.valid);
        assert_eq!(result.profile.capabilities, vec!["CAP_NET_RAW"]);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "capabilities");
        assert_eq!(result.issues[0].code, "unknown_capability");
    }

    #[test]
    fn root_profile_requires_the_cap_prefix() {
        let result = validate_root_profile(&RootProfileInput {
            capabilities: Some("NET_ADMIN"),
            ..RootProfileInput::default()
        });
        assert!(!result.valid);
        assert!(result.profile.capabilities.is_empty());
        assert_eq!(result.issues[0].code, "unknown_capability");
    }

    #[test]
    fn root_profile_rejects_selinux_context_with_missing_segments() {
        for context in ["", "u:r:su", "u:r::s0", "u:r:su:", ":r:su:s0"] {
            let result = validate_root_profile(&RootProfileInput {
                selinux_context: Some(context),
                ..RootProfileInput::default()
            });
            assert!(!result.valid, "{context:?}");
            assert_eq!(result.profile.selinux_context, None, "{context:?}");
            assert_eq!(
                result.issues[0].code, "invalid_selinux_context",
                "{context:?}"
            );
        }
    }

    #[test]
    fn root_profile_rejects_selinux_context_with_bad_level_or_whitespace() {
        for context in [
            "u:r:su:s16",
            "u:r:su:s0-s16",
            "u:r:su:s0:s1",
            "u:r:su:s0 ",
            "u:r:su\ts0",
            "system_u:r:su:s0",
            "u:object_r:su:s0",
        ] {
            let result = validate_root_profile(&RootProfileInput {
                selinux_context: Some(context),
                ..RootProfileInput::default()
            });
            assert!(!result.valid, "{context:?}");
            assert_eq!(
                result.issues[0].code, "invalid_selinux_context",
                "{context:?}"
            );
        }
    }

    #[test]
    fn root_profile_rejects_unknown_frameworks_and_accepts_the_nine_ids() {
        let unknown = validate_root_profile(&RootProfileInput {
            framework: Some("superuser"),
            ..RootProfileInput::default()
        });
        assert!(!unknown.valid);
        assert_eq!(unknown.profile.framework, None);
        assert_eq!(unknown.issues[0].field, "framework");
        assert_eq!(unknown.issues[0].code, "unknown_framework");

        for framework in ROOT_FRAMEWORKS {
            let result = validate_root_profile(&RootProfileInput {
                framework: Some(framework.id),
                ..RootProfileInput::default()
            });
            assert!(result.valid, "{}", framework.id);
            assert_eq!(result.profile.framework, Some(framework.id));
        }
    }

    #[test]
    fn root_profile_rejects_more_than_64_unique_groups() {
        let groups: Vec<String> = (0..=MAX_ROOT_PROFILE_GROUPS as u32)
            .map(|value| value.to_string())
            .collect();
        let raw = groups.join(",");
        let result = validate_root_profile(&RootProfileInput {
            groups: Some(raw.as_str()),
            ..RootProfileInput::default()
        });
        assert!(!result.valid);
        assert_eq!(result.profile.groups.len(), MAX_ROOT_PROFILE_GROUPS + 1);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "groups");
        assert_eq!(result.issues[0].code, "too_many_groups");
    }

    #[test]
    fn root_grants_valid_list_is_sorted_and_counted_without_applying() {
        let result = validate_root_grants(&[
            "zeta:shell:allow",
            "alpha:network:deny",
            "alpha:filesystem:allow",
        ]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.kind, "root_grants_validation");
        assert!(!result.applied);
        assert!(!result.runtime_probe_performed);
        let echo: Vec<_> = result
            .grants
            .iter()
            .map(|grant| (grant.subject.as_str(), grant.scope, grant.decision))
            .collect();
        assert_eq!(
            echo,
            [
                ("alpha", "filesystem", "allow"),
                ("alpha", "network", "deny"),
                ("zeta", "shell", "allow"),
            ]
        );
        assert_eq!(result.counts.total, 3);
        assert_eq!(result.counts.allow, 2);
        assert_eq!(result.counts.deny, 1);
    }

    #[test]
    fn root_grants_deduplicates_same_decision() {
        let result = validate_root_grants(&[
            "app:shell:allow",
            "app:shell:allow",
            "app:network:deny",
            "app:network:deny",
        ]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.grants.len(), 2);
        assert_eq!(result.counts.total, 2);
        assert_eq!(result.counts.allow, 1);
        assert_eq!(result.counts.deny, 1);
    }

    #[test]
    fn root_grants_reports_conflicting_duplicate_without_last_wins() {
        let result =
            validate_root_grants(&["app:shell:allow", "app:shell:deny", "app:network:deny"]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "decision");
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "conflicting_decision");
        let shell = result
            .grants
            .iter()
            .find(|grant| grant.subject == "app" && grant.scope == "shell")
            .unwrap();
        assert_eq!(shell.decision, "allow");
        assert_eq!(result.grants.len(), 2);
        assert_eq!(result.counts.allow, 1);
        assert_eq!(result.counts.deny, 1);
    }

    #[test]
    fn root_grants_rejects_unknown_scope() {
        let result = validate_root_grants(&["app:kernel:allow"]);
        assert!(!result.valid);
        assert!(result.grants.is_empty());
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "scope");
        assert_eq!(result.issues[0].entry, Some(0));
        assert_eq!(result.issues[0].code, "unknown_scope");
    }

    #[test]
    fn root_grants_rejects_invalid_decision() {
        let result = validate_root_grants(&["app:shell:grant"]);
        assert!(!result.valid);
        assert!(result.grants.is_empty());
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "decision");
        assert_eq!(result.issues[0].code, "invalid_decision");
    }

    #[test]
    fn root_grants_rejects_malformed_subject() {
        for subject in [
            "",
            "-leading",
            "has space",
            "tab\tname",
            "slash/name",
            "unicod\u{e9}",
        ] {
            let raw = format!("{subject}:shell:allow");
            let result = validate_root_grants(&[raw.as_str()]);
            assert!(!result.valid, "{subject:?}");
            assert!(result.grants.is_empty(), "{subject:?}");
            assert_eq!(result.issues.len(), 1, "{subject:?}");
            assert_eq!(result.issues[0].field, "subject", "{subject:?}");
            assert_eq!(result.issues[0].code, "invalid_subject", "{subject:?}");
        }
        let too_long = "a".repeat(MAX_ROOT_GRANT_SUBJECT_LEN + 1);
        let raw = format!("{too_long}:shell:allow");
        let result = validate_root_grants(&[raw.as_str()]);
        assert!(!result.valid);
        assert_eq!(result.issues[0].code, "invalid_subject");
    }

    #[test]
    fn root_grants_rejects_malformed_entry_shape() {
        for raw in ["", "app", "app:shell", "app:shell:allow:extra"] {
            let result = validate_root_grants(&[raw]);
            assert!(!result.valid, "{raw:?}");
            assert_eq!(result.issues[0].field, "grant", "{raw:?}");
            assert_eq!(result.issues[0].entry, Some(0), "{raw:?}");
            assert_eq!(result.issues[0].code, "malformed_grant", "{raw:?}");
        }
    }

    #[test]
    fn root_grants_rejects_empty_list() {
        let result = validate_root_grants(&[]);
        assert!(!result.valid);
        assert!(result.grants.is_empty());
        assert_eq!(result.counts.total, 0);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "grants");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "empty_grants");
    }

    #[test]
    fn root_grants_accepts_cap_and_rejects_over_cap() {
        let owned: Vec<String> = (0..MAX_ROOT_GRANTS)
            .map(|index| format!("subject{index}:shell:allow"))
            .collect();
        let specs: Vec<&str> = owned.iter().map(String::as_str).collect();
        let result = validate_root_grants(&specs);
        assert!(result.valid);
        assert_eq!(result.counts.total, MAX_ROOT_GRANTS);

        let extra = format!("subject{MAX_ROOT_GRANTS}:shell:allow");
        let mut over = specs;
        over.push(extra.as_str());
        let result = validate_root_grants(&over);
        assert!(!result.valid);
        assert_eq!(result.counts.total, MAX_ROOT_GRANTS + 1);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "grants");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "too_many_grants");
    }

    #[test]
    fn root_modules_valid_set_boot_order_and_counts() {
        let result = validate_root_modules(
            &[
                "zeta:enabled",
                "alpha:enabled",
                "mid:enabled",
                "off:disabled",
            ],
            &["zeta:alpha", "mid:alpha", "zeta:mid"],
            &["off:alpha"],
        );
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.kind, "root_modules_validation");
        assert!(!result.applied);
        assert!(!result.runtime_probe_performed);
        assert_eq!(result.counts.total, 4);
        assert_eq!(result.counts.enabled, 3);
        assert_eq!(result.counts.disabled, 1);
        assert_eq!(result.boot_order, ["alpha", "mid", "zeta"]);
        assert_eq!(result.modules[0].id, "alpha");
        assert_eq!(result.dependencies.len(), 3);
        assert_eq!(result.conflicts.len(), 1);
        assert_eq!(result.conflicts[0].first, "alpha");
        assert_eq!(result.conflicts[0].second, "off");
    }

    #[test]
    fn root_modules_deduplicates_entries_and_unordered_conflicts() {
        let result = validate_root_modules(
            &["a:enabled", "a:enabled", "b:disabled"],
            &["a:b", "a:b"],
            &["b:a", "a:b"],
        );
        // a is enabled but depends on disabled b: exactly one issue even
        // though the dependency was declared twice.
        assert!(!result.valid);
        assert_eq!(result.modules.len(), 2);
        assert_eq!(result.dependencies.len(), 1);
        assert_eq!(result.conflicts.len(), 1);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].code, "disabled_dependency");
        assert!(result.boot_order.is_empty());
    }

    #[test]
    fn root_modules_conflicting_state_without_last_wins() {
        let result = validate_root_modules(&["a:enabled", "a:disabled"], &[], &[]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "state");
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "conflicting_state");
        assert_eq!(result.modules.len(), 1);
        assert_eq!(result.modules[0].state, "enabled");
    }

    #[test]
    fn root_modules_rejects_malformed_id_and_state() {
        for (raw, field, code) in [
            ("a", "module", "malformed_module"),
            ("a:enabled:extra", "module", "malformed_module"),
            ("bad id:enabled", "id", "invalid_id"),
            ("-lead:enabled", "id", "invalid_id"),
            ("a:on", "state", "invalid_state"),
        ] {
            let result = validate_root_modules(&[raw], &[], &[]);
            assert!(!result.valid, "{raw:?}");
            assert!(result.modules.is_empty(), "{raw:?}");
            assert_eq!(result.issues.len(), 1, "{raw:?}");
            assert_eq!(result.issues[0].field, field, "{raw:?}");
            assert_eq!(result.issues[0].code, code, "{raw:?}");
        }
        let too_long = "a".repeat(MAX_ROOT_MODULE_ID_LEN + 1);
        let raw = format!("{too_long}:enabled");
        let result = validate_root_modules(&[raw.as_str()], &[], &[]);
        assert_eq!(result.issues[0].code, "invalid_id");
    }

    #[test]
    fn root_modules_rejects_empty_and_over_cap() {
        let result = validate_root_modules(&[], &[], &[]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "modules");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "empty_modules");

        let owned: Vec<String> = (0..=MAX_ROOT_MODULES)
            .map(|index| format!("mod{index}:enabled"))
            .collect();
        let specs: Vec<&str> = owned.iter().map(String::as_str).collect();
        let result = validate_root_modules(&specs, &[], &[]);
        assert!(!result.valid);
        assert_eq!(result.counts.total, MAX_ROOT_MODULES + 1);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].code, "too_many_modules");
    }

    #[test]
    fn root_modules_dependency_unknown_self_and_malformed() {
        let result = validate_root_modules(
            &["a:enabled"],
            &["a:ghost", "ghost:a", "a:a", "a", "a:b:c"],
            &[],
        );
        assert!(!result.valid);
        assert!(result.dependencies.is_empty());
        let codes: Vec<&str> = result.issues.iter().map(|issue| issue.code).collect();
        assert_eq!(
            codes,
            [
                "unknown_module",
                "unknown_module",
                "self_dependency",
                "malformed_dependency",
                "malformed_dependency"
            ]
        );
        assert!(result
            .issues
            .iter()
            .all(|issue| issue.field == "dependency"));
    }

    #[test]
    fn root_modules_dependency_cycle_empties_boot_order() {
        let result = validate_root_modules(
            &["a:enabled", "b:enabled", "c:enabled"],
            &["a:b", "b:c", "c:a"],
            &[],
        );
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "dependencies");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "dependency_cycle");
        assert!(result.boot_order.is_empty());
    }

    #[test]
    fn root_modules_conflict_both_enabled_vs_one_disabled() {
        let result = validate_root_modules(
            &["a:enabled", "b:enabled", "c:disabled"],
            &[],
            &["a:b", "a:c", "a:a", "a:ghost", "a"],
        );
        assert!(!result.valid);
        assert_eq!(result.conflicts.len(), 2);
        let codes: Vec<&str> = result.issues.iter().map(|issue| issue.code).collect();
        assert_eq!(
            codes,
            [
                "conflicting_modules",
                "self_conflict",
                "unknown_module",
                "malformed_conflict"
            ]
        );
        // A conflict issue alone does not suppress the boot order.
        assert_eq!(result.boot_order, ["a", "b"]);
    }

    #[test]
    fn root_modules_disabled_dependent_is_fine() {
        let result = validate_root_modules(
            &["a:disabled", "b:disabled", "c:enabled"],
            &["a:b", "c:b"],
            &[],
        );
        // c enabled -> b disabled is the only issue; a disabled -> b
        // disabled is consistent.
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "disabled_dependency");
    }

    #[test]
    fn root_modules_boot_order_ties_break_by_id() {
        let result = validate_root_modules(
            &["delta:enabled", "bravo:enabled", "alpha:enabled"],
            &["delta:bravo"],
            &[],
        );
        assert!(result.valid);
        assert_eq!(result.boot_order, ["alpha", "bravo", "delta"]);
    }

    #[test]
    fn root_extensions_valid_set_sorted_and_counts() {
        let result = validate_root_extensions(
            &[
                "zeta:enabled",
                "alpha:enabled",
                "off:disabled",
                "mystery:unknown",
            ],
            &[
                "zeta:susfs",
                "zeta:blacklist",
                "alpha:mount-lifecycle",
                "mystery:security-log",
            ],
        );
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.kind, "root_extensions_validation");
        assert!(!result.applied);
        assert!(!result.runtime_probe_performed);
        assert_eq!(result.counts.extensions, 4);
        assert_eq!(result.counts.enabled, 2);
        assert_eq!(result.counts.disabled, 1);
        assert_eq!(result.counts.unknown, 1);
        assert_eq!(result.counts.capabilities, 4);
        assert_eq!(result.extensions[0].id, "alpha");
        assert_eq!(result.extensions[0].state, "enabled");
        assert_eq!(result.extensions[3].id, "zeta");
        assert_eq!(result.capabilities[0].id, "alpha");
        assert_eq!(result.capabilities[0].capability, "mount-lifecycle");
        assert_eq!(result.capabilities[1].id, "mystery");
        assert_eq!(result.capabilities[1].capability, "security-log");
        assert_eq!(result.capabilities[2].id, "zeta");
        assert_eq!(result.capabilities[2].capability, "blacklist");
        assert_eq!(result.capabilities[3].id, "zeta");
        assert_eq!(result.capabilities[3].capability, "susfs");
    }

    #[test]
    fn root_extensions_deduplicates_exact_entries() {
        let result = validate_root_extensions(
            &["a:enabled", "a:enabled", "b:disabled"],
            &["a:susfs", "a:susfs", "a:blacklist"],
        );
        assert!(result.valid);
        assert_eq!(result.extensions.len(), 2);
        assert_eq!(result.capabilities.len(), 2);
        assert_eq!(result.counts.extensions, 2);
        assert_eq!(result.counts.capabilities, 2);
    }

    #[test]
    fn root_extensions_conflicting_state_without_last_wins() {
        let result = validate_root_extensions(&["a:enabled", "a:disabled"], &[]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "state");
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "conflicting_state");
        assert_eq!(result.extensions.len(), 1);
        assert_eq!(result.extensions[0].state, "enabled");
    }

    #[test]
    fn root_extensions_capability_on_disabled_extension_is_an_issue() {
        let result = validate_root_extensions(&["a:disabled"], &["a:susfs"]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "capability");
        assert_eq!(result.issues[0].entry, Some(0));
        assert_eq!(result.issues[0].code, "disabled_extension");
        assert_eq!(result.capabilities.len(), 1);
        assert_eq!(result.capabilities[0].capability, "susfs");
    }

    #[test]
    fn root_extensions_capability_for_undeclared_extension_is_an_issue() {
        let result = validate_root_extensions(&["a:enabled"], &["a:susfs", "ghost:susfs"]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "capability");
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "unknown_extension");
        assert_eq!(result.capabilities.len(), 1);
    }

    #[test]
    fn root_extensions_rejects_unknown_and_malformed_capability() {
        for (raw, code) in [
            ("a:teleport", "invalid_capability"),
            ("a", "malformed_capability"),
            ("a:susfs:extra", "malformed_capability"),
        ] {
            let result = validate_root_extensions(&["a:enabled"], &[raw]);
            assert!(!result.valid, "{raw:?}");
            assert!(result.capabilities.is_empty(), "{raw:?}");
            assert_eq!(result.issues.len(), 1, "{raw:?}");
            assert_eq!(result.issues[0].field, "capability", "{raw:?}");
            assert_eq!(result.issues[0].entry, Some(0), "{raw:?}");
            assert_eq!(result.issues[0].code, code, "{raw:?}");
        }
    }

    #[test]
    fn root_extensions_rejects_malformed_id_spec_and_state() {
        for (raw, field, code) in [
            ("a", "extension", "malformed_extension"),
            ("a:enabled:extra", "extension", "malformed_extension"),
            ("Bad:enabled", "id", "invalid_id"),
            ("-lead:enabled", "id", "invalid_id"),
            ("a.b:enabled", "id", "invalid_id"),
            ("a:on", "state", "invalid_state"),
        ] {
            let result = validate_root_extensions(&[raw], &[]);
            assert!(!result.valid, "{raw:?}");
            assert!(result.extensions.is_empty(), "{raw:?}");
            assert_eq!(result.issues.len(), 1, "{raw:?}");
            assert_eq!(result.issues[0].field, field, "{raw:?}");
            assert_eq!(result.issues[0].code, code, "{raw:?}");
        }
        let too_long = "a".repeat(MAX_ROOT_EXTENSION_ID_LEN + 1);
        let raw = format!("{too_long}:enabled");
        let result = validate_root_extensions(&[raw.as_str()], &[]);
        assert_eq!(result.issues[0].code, "invalid_id");
    }

    #[test]
    fn root_extensions_rejects_empty_list() {
        let result = validate_root_extensions(&[], &[]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "extensions");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "empty_extensions");
        assert_eq!(result.counts.extensions, 0);
        assert_eq!(result.counts.capabilities, 0);
    }

    #[test]
    fn root_extensions_accepts_caps_and_rejects_over_cap() {
        let extensions: Vec<String> = (0..MAX_ROOT_EXTENSIONS)
            .map(|index| format!("ext{index}:enabled"))
            .collect();
        let extension_specs: Vec<&str> = extensions.iter().map(String::as_str).collect();
        let mut capabilities: Vec<String> = Vec::new();
        for index in 0..MAX_ROOT_EXTENSIONS {
            for capability in ROOT_EXTENSION_CAPABILITIES {
                capabilities.push(format!("ext{index}:{capability}"));
            }
        }
        let capability_specs: Vec<&str> = capabilities.iter().map(String::as_str).collect();
        assert_eq!(capability_specs.len(), MAX_ROOT_EXTENSION_CAPABILITIES);
        let result = validate_root_extensions(&extension_specs, &capability_specs);
        assert!(result.valid);
        assert_eq!(result.counts.extensions, MAX_ROOT_EXTENSIONS);
        assert_eq!(result.counts.capabilities, MAX_ROOT_EXTENSION_CAPABILITIES);

        let mut over_extensions = extensions.clone();
        over_extensions.push("extra:enabled".to_owned());
        let over_extension_specs: Vec<&str> = over_extensions.iter().map(String::as_str).collect();
        let result = validate_root_extensions(&over_extension_specs, &[]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "extensions");
        assert_eq!(result.issues[0].code, "too_many_extensions");

        let mut over_capabilities = capabilities.clone();
        over_capabilities.push("ext0:susfs".to_owned());
        let over_capability_specs: Vec<&str> =
            over_capabilities.iter().map(String::as_str).collect();
        let result = validate_root_extensions(&extension_specs, &over_capability_specs);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "capabilities");
        assert_eq!(result.issues[0].code, "too_many_capabilities");
    }

    #[test]
    fn root_extensions_unknown_state_is_declared_and_accepts_capability() {
        let result = validate_root_extensions(&["a:unknown"], &["a:blacklist"]);
        assert!(result.valid);
        assert_eq!(result.extensions[0].state, "unknown");
        assert_eq!(result.counts.enabled, 0);
        assert_eq!(result.counts.disabled, 0);
        assert_eq!(result.counts.unknown, 1);
        assert_eq!(result.counts.capabilities, 1);
    }

    #[test]
    fn root_integration_valid_set_sorted_and_counts() {
        let result = validate_root_integration(
            &[
                "zeta:linked",
                "alpha:linked",
                "off:unlinked",
                "mystery:unknown",
            ],
            &[
                "zeta:manager-interface",
                "zeta:zygisk-status",
                "alpha:lsposed-status",
                "mystery:manager-interface",
            ],
        );
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.kind, "root_integration_validation");
        assert!(!result.applied);
        assert!(!result.runtime_probe_performed);
        assert_eq!(result.counts.integrations, 4);
        assert_eq!(result.counts.linked, 2);
        assert_eq!(result.counts.unlinked, 1);
        assert_eq!(result.counts.unknown, 1);
        assert_eq!(result.counts.requirements, 4);
        assert_eq!(result.integrations[0].id, "alpha");
        assert_eq!(result.integrations[0].state, "linked");
        assert_eq!(result.integrations[3].id, "zeta");
        assert_eq!(result.requirements[0].id, "alpha");
        assert_eq!(result.requirements[0].capability, "lsposed-status");
        assert_eq!(result.requirements[1].id, "mystery");
        assert_eq!(result.requirements[1].capability, "manager-interface");
        assert_eq!(result.requirements[2].id, "zeta");
        assert_eq!(result.requirements[2].capability, "manager-interface");
        assert_eq!(result.requirements[3].id, "zeta");
        assert_eq!(result.requirements[3].capability, "zygisk-status");
    }

    #[test]
    fn root_integration_deduplicates_exact_entries() {
        let result = validate_root_integration(
            &["a:linked", "a:linked", "b:unlinked"],
            &[
                "a:manager-interface",
                "a:manager-interface",
                "a:zygisk-status",
            ],
        );
        assert!(result.valid);
        assert_eq!(result.integrations.len(), 2);
        assert_eq!(result.requirements.len(), 2);
        assert_eq!(result.counts.integrations, 2);
        assert_eq!(result.counts.requirements, 2);
    }

    #[test]
    fn root_integration_conflicting_state_without_last_wins() {
        let result = validate_root_integration(&["a:linked", "a:unlinked"], &[]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "state");
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "conflicting_state");
        assert_eq!(result.integrations.len(), 1);
        assert_eq!(result.integrations[0].state, "linked");
    }

    #[test]
    fn root_integration_requirement_on_unlinked_integration_is_an_issue() {
        let result = validate_root_integration(&["a:unlinked"], &["a:manager-interface"]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "requirement");
        assert_eq!(result.issues[0].entry, Some(0));
        assert_eq!(result.issues[0].code, "unlinked_integration");
        assert_eq!(result.requirements.len(), 1);
        assert_eq!(result.requirements[0].capability, "manager-interface");
    }

    #[test]
    fn root_integration_requirement_for_undeclared_integration_is_an_issue() {
        let result = validate_root_integration(
            &["a:linked"],
            &["a:manager-interface", "ghost:manager-interface"],
        );
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "requirement");
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "unknown_integration");
        assert_eq!(result.requirements.len(), 1);
    }

    #[test]
    fn root_integration_rejects_unknown_and_malformed_requirement() {
        for (raw, code) in [
            ("a:teleport", "invalid_capability"),
            ("a", "malformed_requirement"),
            ("a:zygisk-status:extra", "malformed_requirement"),
        ] {
            let result = validate_root_integration(&["a:linked"], &[raw]);
            assert!(!result.valid, "{raw:?}");
            assert!(result.requirements.is_empty(), "{raw:?}");
            assert_eq!(result.issues.len(), 1, "{raw:?}");
            assert_eq!(result.issues[0].field, "requirement", "{raw:?}");
            assert_eq!(result.issues[0].entry, Some(0), "{raw:?}");
            assert_eq!(result.issues[0].code, code, "{raw:?}");
        }
    }

    #[test]
    fn root_integration_rejects_malformed_id_spec_and_state() {
        for (raw, field, code) in [
            ("a", "integration", "malformed_integration"),
            ("a:linked:extra", "integration", "malformed_integration"),
            ("Bad:linked", "id", "invalid_id"),
            ("-lead:linked", "id", "invalid_id"),
            ("a.b:linked", "id", "invalid_id"),
            ("a:attached", "state", "invalid_state"),
        ] {
            let result = validate_root_integration(&[raw], &[]);
            assert!(!result.valid, "{raw:?}");
            assert!(result.integrations.is_empty(), "{raw:?}");
            assert_eq!(result.issues.len(), 1, "{raw:?}");
            assert_eq!(result.issues[0].field, field, "{raw:?}");
            assert_eq!(result.issues[0].code, code, "{raw:?}");
        }
        let too_long = "a".repeat(MAX_ROOT_INTEGRATION_ID_LEN + 1);
        let raw = format!("{too_long}:linked");
        let result = validate_root_integration(&[raw.as_str()], &[]);
        assert_eq!(result.issues[0].code, "invalid_id");
    }

    #[test]
    fn root_integration_rejects_empty_list() {
        let result = validate_root_integration(&[], &[]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "integrations");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "empty_integrations");
        assert_eq!(result.counts.integrations, 0);
        assert_eq!(result.counts.requirements, 0);
    }

    #[test]
    fn root_integration_accepts_caps_and_rejects_over_cap() {
        let integrations: Vec<String> = (0..MAX_ROOT_INTEGRATIONS)
            .map(|index| format!("int{index}:linked"))
            .collect();
        let integration_specs: Vec<&str> = integrations.iter().map(String::as_str).collect();
        let mut requirements: Vec<String> = Vec::new();
        for index in 0..MAX_ROOT_INTEGRATIONS {
            for capability in ROOT_INTEGRATION_CAPABILITIES {
                requirements.push(format!("int{index}:{capability}"));
            }
        }
        let requirement_specs: Vec<&str> = requirements.iter().map(String::as_str).collect();
        let mut filled = requirement_specs.clone();
        while filled.len() < MAX_ROOT_INTEGRATION_REQUIREMENTS {
            filled.push(requirement_specs[0]);
        }
        assert_eq!(filled.len(), MAX_ROOT_INTEGRATION_REQUIREMENTS);
        let result = validate_root_integration(&integration_specs, &filled);
        assert!(result.valid);
        assert_eq!(result.counts.integrations, MAX_ROOT_INTEGRATIONS);
        assert_eq!(result.counts.requirements, requirement_specs.len());

        let mut over_integrations = integrations.clone();
        over_integrations.push("extra:linked".to_owned());
        let over_integration_specs: Vec<&str> =
            over_integrations.iter().map(String::as_str).collect();
        let result = validate_root_integration(&over_integration_specs, &[]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "integrations");
        assert_eq!(result.issues[0].code, "too_many_integrations");

        let mut over_requirements = filled;
        over_requirements.push(requirement_specs[0]);
        let over_requirement_specs: Vec<&str> = over_requirements;
        let result = validate_root_integration(&integration_specs, &over_requirement_specs);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "requirements");
        assert_eq!(result.issues[0].code, "too_many_requirements");
    }

    #[test]
    fn root_integration_unknown_state_is_declared_and_accepts_requirement() {
        let result = validate_root_integration(&["a:unknown"], &["a:zygisk-status"]);
        assert!(result.valid);
        assert_eq!(result.integrations[0].state, "unknown");
        assert_eq!(result.counts.linked, 0);
        assert_eq!(result.counts.unlinked, 0);
        assert_eq!(result.counts.unknown, 1);
        assert_eq!(result.counts.requirements, 1);
    }

    #[test]
    fn root_audit_valid_list_is_sorted_and_counted_without_applying() {
        let result = validate_root_audit(&[
            "zeta:system:allowed",
            "alpha:authorization:allowed",
            "alpha:module:denied",
            "beta:configuration:error",
            "gamma:module:unknown",
        ]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.kind, "root_audit_validation");
        assert!(!result.applied);
        assert!(!result.runtime_probe_performed);
        let echo: Vec<_> = result
            .events
            .iter()
            .map(|event| (event.id.as_str(), event.category, event.outcome))
            .collect();
        assert_eq!(
            echo,
            [
                ("alpha", "authorization", "allowed"),
                ("alpha", "module", "denied"),
                ("beta", "configuration", "error"),
                ("gamma", "module", "unknown"),
                ("zeta", "system", "allowed"),
            ]
        );
        assert_eq!(result.counts.events, 5);
        assert_eq!(result.counts.allowed, 2);
        assert_eq!(result.counts.denied, 1);
        assert_eq!(result.counts.error, 1);
        assert_eq!(result.counts.unknown, 1);
    }

    #[test]
    fn root_audit_deduplicates_exact_entries() {
        let result = validate_root_audit(&[
            "app:authorization:allowed",
            "app:authorization:allowed",
            "app:system:denied",
            "app:system:denied",
        ]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.events.len(), 2);
        assert_eq!(result.counts.events, 2);
        assert_eq!(result.counts.allowed, 1);
        assert_eq!(result.counts.denied, 1);
    }

    #[test]
    fn root_audit_conflicting_outcome_retains_first_without_last_wins() {
        let result = validate_root_audit(&[
            "app:system:allowed",
            "app:system:denied",
            "app:module:error",
        ]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "outcome");
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "conflicting_outcome");
        let system = result
            .events
            .iter()
            .find(|event| event.id == "app" && event.category == "system")
            .unwrap();
        assert_eq!(system.outcome, "allowed");
        assert_eq!(result.events.len(), 2);
        assert_eq!(result.counts.allowed, 1);
        assert_eq!(result.counts.denied, 0);
        assert_eq!(result.counts.error, 1);
    }

    #[test]
    fn root_audit_rejects_unknown_category() {
        let result = validate_root_audit(&["app:kernel:allowed"]);
        assert!(!result.valid);
        assert!(result.events.is_empty());
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "category");
        assert_eq!(result.issues[0].entry, Some(0));
        assert_eq!(result.issues[0].code, "unknown_category");
    }

    #[test]
    fn root_audit_rejects_unknown_outcome() {
        let result = validate_root_audit(&["app:system:granted"]);
        assert!(!result.valid);
        assert!(result.events.is_empty());
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "outcome");
        assert_eq!(result.issues[0].entry, Some(0));
        assert_eq!(result.issues[0].code, "unknown_outcome");
    }

    #[test]
    fn root_audit_rejects_malformed_id() {
        for id in [
            "",
            "-leading",
            "Upper",
            "has space",
            "tab\tname",
            "slash/name",
            "dot.name",
            "unicod\u{e9}",
        ] {
            let raw = format!("{id}:system:allowed");
            let result = validate_root_audit(&[raw.as_str()]);
            assert!(!result.valid, "{id:?}");
            assert!(result.events.is_empty(), "{id:?}");
            assert_eq!(result.issues.len(), 1, "{id:?}");
            assert_eq!(result.issues[0].field, "id", "{id:?}");
            assert_eq!(result.issues[0].entry, Some(0), "{id:?}");
            assert_eq!(result.issues[0].code, "invalid_id", "{id:?}");
        }
        let too_long = "a".repeat(MAX_ROOT_AUDIT_ID_LEN + 1);
        let raw = format!("{too_long}:system:allowed");
        let result = validate_root_audit(&[raw.as_str()]);
        assert!(!result.valid);
        assert_eq!(result.issues[0].code, "invalid_id");
    }

    #[test]
    fn root_audit_rejects_malformed_entry_shape() {
        for raw in ["", "app", "app:system", "app:system:allowed:extra"] {
            let result = validate_root_audit(&[raw]);
            assert!(!result.valid, "{raw:?}");
            assert!(result.events.is_empty(), "{raw:?}");
            assert_eq!(result.issues.len(), 1, "{raw:?}");
            assert_eq!(result.issues[0].field, "event", "{raw:?}");
            assert_eq!(result.issues[0].entry, Some(0), "{raw:?}");
            assert_eq!(result.issues[0].code, "malformed_event", "{raw:?}");
        }
    }

    #[test]
    fn root_audit_rejects_empty_list() {
        let result = validate_root_audit(&[]);
        assert!(!result.valid);
        assert!(result.events.is_empty());
        assert_eq!(result.counts.events, 0);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "events");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "empty_events");
    }

    #[test]
    fn root_audit_accepts_cap_and_rejects_over_cap() {
        let owned: Vec<String> = (0..MAX_ROOT_AUDIT_EVENTS)
            .map(|index| format!("event{index}:system:allowed"))
            .collect();
        let specs: Vec<&str> = owned.iter().map(String::as_str).collect();
        let result = validate_root_audit(&specs);
        assert!(result.valid);
        assert_eq!(result.counts.events, MAX_ROOT_AUDIT_EVENTS);

        let extra = format!("event{MAX_ROOT_AUDIT_EVENTS}:system:allowed");
        let mut over = specs;
        over.push(extra.as_str());
        let result = validate_root_audit(&over);
        assert!(!result.valid);
        assert_eq!(result.counts.events, MAX_ROOT_AUDIT_EVENTS + 1);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "events");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "too_many_events");
    }

    #[test]
    fn root_policy_valid_list_is_sorted_and_counted_without_applying() {
        let result = validate_root_policy(&[
            "zeta:audit:system",
            "alpha:allow:authorization",
            "alpha:deny:module",
            "beta:audit:configuration",
            "gamma:deny:module",
        ]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.kind, "root_policy_validation");
        assert!(!result.applied);
        assert!(!result.runtime_probe_performed);
        let echo: Vec<_> = result
            .rules
            .iter()
            .map(|rule| (rule.id.as_str(), rule.effect, rule.scope))
            .collect();
        assert_eq!(
            echo,
            [
                ("alpha", "allow", "authorization"),
                ("alpha", "deny", "module"),
                ("beta", "audit", "configuration"),
                ("gamma", "deny", "module"),
                ("zeta", "audit", "system"),
            ]
        );
        assert_eq!(result.counts.rules, 5);
        assert_eq!(result.counts.allow, 1);
        assert_eq!(result.counts.deny, 2);
        assert_eq!(result.counts.audit, 2);
    }

    #[test]
    fn root_policy_deduplicates_exact_entries() {
        let result = validate_root_policy(&[
            "app:allow:authorization",
            "app:allow:authorization",
            "app:deny:system",
            "app:deny:system",
        ]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.rules.len(), 2);
        assert_eq!(result.counts.rules, 2);
        assert_eq!(result.counts.allow, 1);
        assert_eq!(result.counts.deny, 1);
    }

    #[test]
    fn root_policy_conflicting_effect_retains_first_without_last_wins() {
        let result = validate_root_policy(&[
            "app:allow:system",
            "app:deny:system",
            "app:audit:module",
        ]);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "effect");
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "conflicting_effect");
        let system = result
            .rules
            .iter()
            .find(|rule| rule.id == "app" && rule.scope == "system")
            .unwrap();
        assert_eq!(system.effect, "allow");
        assert_eq!(result.rules.len(), 2);
        assert_eq!(result.counts.allow, 1);
        assert_eq!(result.counts.deny, 0);
        assert_eq!(result.counts.audit, 1);
    }

    #[test]
    fn root_policy_allows_same_id_across_distinct_scopes() {
        let result = validate_root_policy(&[
            "app:allow:system",
            "app:deny:authorization",
            "app:audit:module",
        ]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.rules.len(), 3);
        assert_eq!(result.counts.rules, 3);
        assert_eq!(result.counts.allow, 1);
        assert_eq!(result.counts.deny, 1);
        assert_eq!(result.counts.audit, 1);
    }

    #[test]
    fn root_policy_rejects_unknown_scope() {
        let result = validate_root_policy(&["app:allow:kernel"]);
        assert!(!result.valid);
        assert!(result.rules.is_empty());
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "scope");
        assert_eq!(result.issues[0].entry, Some(0));
        assert_eq!(result.issues[0].code, "unknown_scope");
    }

    #[test]
    fn root_policy_rejects_unknown_effect() {
        let result = validate_root_policy(&["app:grant:system"]);
        assert!(!result.valid);
        assert!(result.rules.is_empty());
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "effect");
        assert_eq!(result.issues[0].entry, Some(0));
        assert_eq!(result.issues[0].code, "unknown_effect");
    }

    #[test]
    fn root_policy_rejects_malformed_id() {
        for id in [
            "",
            "-leading",
            "Upper",
            "has space",
            "tab\tname",
            "slash/name",
            "dot.name",
            "unicod\u{e9}",
        ] {
            let raw = format!("{id}:allow:system");
            let result = validate_root_policy(&[raw.as_str()]);
            assert!(!result.valid, "{id:?}");
            assert!(result.rules.is_empty(), "{id:?}");
            assert_eq!(result.issues.len(), 1, "{id:?}");
            assert_eq!(result.issues[0].field, "id", "{id:?}");
            assert_eq!(result.issues[0].entry, Some(0), "{id:?}");
            assert_eq!(result.issues[0].code, "invalid_id", "{id:?}");
        }
        let too_long = "a".repeat(MAX_ROOT_POLICY_ID_LEN + 1);
        let raw = format!("{too_long}:allow:system");
        let result = validate_root_policy(&[raw.as_str()]);
        assert!(!result.valid);
        assert_eq!(result.issues[0].code, "invalid_id");
    }

    #[test]
    fn root_policy_rejects_malformed_entry_shape() {
        for raw in ["", "app", "app:allow", "app:allow:system:extra"] {
            let result = validate_root_policy(&[raw]);
            assert!(!result.valid, "{raw:?}");
            assert!(result.rules.is_empty(), "{raw:?}");
            assert_eq!(result.issues.len(), 1, "{raw:?}");
            assert_eq!(result.issues[0].field, "rule", "{raw:?}");
            assert_eq!(result.issues[0].entry, Some(0), "{raw:?}");
            assert_eq!(result.issues[0].code, "malformed_rule", "{raw:?}");
        }
    }

    #[test]
    fn root_policy_rejects_empty_list() {
        let result = validate_root_policy(&[]);
        assert!(!result.valid);
        assert!(result.rules.is_empty());
        assert_eq!(result.counts.rules, 0);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "rules");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "empty_rules");
    }

    #[test]
    fn root_policy_accepts_cap_and_rejects_over_cap() {
        let owned: Vec<String> = (0..MAX_ROOT_POLICY_RULES)
            .map(|index| format!("rule{index}:allow:system"))
            .collect();
        let specs: Vec<&str> = owned.iter().map(String::as_str).collect();
        let result = validate_root_policy(&specs);
        assert!(result.valid);
        assert_eq!(result.counts.rules, MAX_ROOT_POLICY_RULES);

        let extra = format!("rule{MAX_ROOT_POLICY_RULES}:allow:system");
        let mut over = specs;
        over.push(extra.as_str());
        let result = validate_root_policy(&over);
        assert!(!result.valid);
        assert_eq!(result.counts.rules, MAX_ROOT_POLICY_RULES + 1);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "rules");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "too_many_rules");
    }
}
