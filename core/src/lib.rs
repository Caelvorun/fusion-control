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
                "Use status, capabilities, feature get ID, plan ID or root detect [EVIDENCE...]. Config queries accept --config-stdin."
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
        evidence: &[
            "bakasu:manager",
            "bakasu:authorization",
            "bakasu:modules",
        ],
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
        evidence: &[
            "magisk:manager",
            "magisk:authorization",
            "magisk:modules",
        ],
    },
    RootFramework {
        id: "apatch",
        evidence: &[
            "apatch:manager",
            "apatch:authorization",
            "apatch:modules",
        ],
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
        let ids: Vec<_> = result.candidates.iter().map(|candidate| candidate.id).collect();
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
        let result =
            classify_root_evidence(&["magisk:manager", "apatch:authorization"]).unwrap();
        assert!(result.ambiguous);
        for (id, token) in [("magisk", "magisk:manager"), ("apatch", "apatch:authorization")] {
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
}
