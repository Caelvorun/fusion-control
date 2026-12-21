mod kpm_backend;

use fusion_control::{
    capabilities, classify_root_evidence, feature, plan, registered_capabilities,
    validate_root_audit, validate_root_extensions, validate_root_grants, validate_root_integration,
    validate_root_modules, validate_root_policy, validate_root_profile, ProbeError,
    RootProfileInput, MAX_CONFIG_BYTES, SCHEMA_VERSION,
};
use kpm_backend::validate_kpm_backend;
use serde_json::{json, Value};
use std::io::{self, Read};
use std::process::ExitCode;

#[derive(Default)]
struct RootProfileArgs {
    uid: Option<String>,
    gid: Option<String>,
    groups: Option<String>,
    capabilities: Option<String>,
    selinux_context: Option<String>,
    framework: Option<String>,
}

fn parse_root_profile_args(args: &[String]) -> Result<RootProfileArgs, ProbeError> {
    let mut parsed = RootProfileArgs::default();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let slot = match flag.as_str() {
            "--uid" => &mut parsed.uid,
            "--gid" => &mut parsed.gid,
            "--groups" => &mut parsed.groups,
            "--capabilities" => &mut parsed.capabilities,
            "--selinux-context" => &mut parsed.selinux_context,
            "--framework" => &mut parsed.framework,
            _ => return Err(ProbeError::InvalidCommand),
        };
        if slot.is_some() {
            return Err(ProbeError::InvalidCommand);
        }
        let Some(value) = iter.next() else {
            return Err(ProbeError::InvalidCommand);
        };
        if value.starts_with("--") {
            return Err(ProbeError::InvalidCommand);
        }
        *slot = Some(value.clone());
    }
    Ok(parsed)
}

#[derive(Default)]
struct RootGrantsArgs {
    grants: Vec<String>,
}

fn parse_root_grants_args(args: &[String]) -> Result<RootGrantsArgs, ProbeError> {
    let mut parsed = RootGrantsArgs::default();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        if flag != "--grant" {
            return Err(ProbeError::InvalidCommand);
        }
        let Some(value) = iter.next() else {
            return Err(ProbeError::InvalidCommand);
        };
        if value.starts_with("--") {
            return Err(ProbeError::InvalidCommand);
        }
        parsed.grants.push(value.clone());
    }
    Ok(parsed)
}

#[derive(Default)]
struct RootModulesArgs {
    modules: Vec<String>,
    dependencies: Vec<String>,
    conflicts: Vec<String>,
}

fn parse_root_modules_args(args: &[String]) -> Result<RootModulesArgs, ProbeError> {
    let mut parsed = RootModulesArgs::default();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let slot = match flag.as_str() {
            "--module" => &mut parsed.modules,
            "--depends" => &mut parsed.dependencies,
            "--conflicts" => &mut parsed.conflicts,
            _ => return Err(ProbeError::InvalidCommand),
        };
        let Some(value) = iter.next() else {
            return Err(ProbeError::InvalidCommand);
        };
        if value.starts_with("--") {
            return Err(ProbeError::InvalidCommand);
        }
        slot.push(value.clone());
    }
    Ok(parsed)
}

#[derive(Default)]
struct RootExtensionsArgs {
    extensions: Vec<String>,
    capabilities: Vec<String>,
}

fn parse_root_extensions_args(args: &[String]) -> Result<RootExtensionsArgs, ProbeError> {
    let mut parsed = RootExtensionsArgs::default();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let slot = match flag.as_str() {
            "--extension" => &mut parsed.extensions,
            "--capability" => &mut parsed.capabilities,
            _ => return Err(ProbeError::InvalidCommand),
        };
        let Some(value) = iter.next() else {
            return Err(ProbeError::InvalidCommand);
        };
        if value.starts_with("--") {
            return Err(ProbeError::InvalidCommand);
        }
        slot.push(value.clone());
    }
    Ok(parsed)
}

#[derive(Default)]
struct RootIntegrationArgs {
    integrations: Vec<String>,
    requirements: Vec<String>,
}

fn parse_root_integration_args(args: &[String]) -> Result<RootIntegrationArgs, ProbeError> {
    let mut parsed = RootIntegrationArgs::default();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let slot = match flag.as_str() {
            "--integration" => &mut parsed.integrations,
            "--requires" => &mut parsed.requirements,
            _ => return Err(ProbeError::InvalidCommand),
        };
        let Some(value) = iter.next() else {
            return Err(ProbeError::InvalidCommand);
        };
        if value.starts_with("--") {
            return Err(ProbeError::InvalidCommand);
        }
        slot.push(value.clone());
    }
    Ok(parsed)
}

#[derive(Default)]
struct RootAuditArgs {
    events: Vec<String>,
}

fn parse_root_audit_args(args: &[String]) -> Result<RootAuditArgs, ProbeError> {
    let mut parsed = RootAuditArgs::default();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        if flag != "--event" {
            return Err(ProbeError::InvalidCommand);
        }
        let Some(value) = iter.next() else {
            return Err(ProbeError::InvalidCommand);
        };
        if value.starts_with("--") {
            return Err(ProbeError::InvalidCommand);
        }
        parsed.events.push(value.clone());
    }
    Ok(parsed)
}

#[derive(Default)]
struct RootPolicyArgs {
    rules: Vec<String>,
}

fn parse_root_policy_args(args: &[String]) -> Result<RootPolicyArgs, ProbeError> {
    let mut parsed = RootPolicyArgs::default();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        if flag != "--rule" {
            return Err(ProbeError::InvalidCommand);
        }
        let Some(value) = iter.next() else {
            return Err(ProbeError::InvalidCommand);
        };
        if value.starts_with("--") {
            return Err(ProbeError::InvalidCommand);
        }
        parsed.rules.push(value.clone());
    }
    Ok(parsed)
}

#[derive(Default)]
struct KpmBackendArgs {
    backends: Vec<String>,
}

fn parse_kpm_backend_args(args: &[String]) -> Result<KpmBackendArgs, ProbeError> {
    let mut parsed = KpmBackendArgs::default();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        if flag != "--backend" {
            return Err(ProbeError::InvalidCommand);
        }
        let Some(value) = iter.next() else {
            return Err(ProbeError::InvalidCommand);
        };
        if value.starts_with("--") {
            return Err(ProbeError::InvalidCommand);
        }
        parsed.backends.push(value.clone());
    }
    Ok(parsed)
}

fn run(args: &[String], input: impl Read) -> Result<Value, ProbeError> {
    let (read_config, args) = if args.first().is_some_and(|arg| arg == "--config-stdin") {
        (true, &args[1..])
    } else {
        (false, args)
    };
    if !read_config && matches!(args, [only] if only == "status") {
        return Ok(json!({
            "kind": "status",
            "version": env!("CARGO_PKG_VERSION"),
            "registered_capabilities": registered_capabilities(),
            "runtime_probe_performed": false,
            "runtime_state": "unknown",
        }));
    }
    enum Target<'a> {
        Capabilities,
        Feature(&'a str),
        Plan(&'a [String]),
        RootDetect(&'a [String]),
        RootProfile(RootProfileArgs),
        RootGrants(RootGrantsArgs),
        RootModules(RootModulesArgs),
        RootExtensions(RootExtensionsArgs),
        RootIntegration(RootIntegrationArgs),
        RootAudit(RootAuditArgs),
        RootPolicy(RootPolicyArgs),
        KpmBackend(KpmBackendArgs),
    }
    let target = match args {
        [only] if only == "capabilities" => Target::Capabilities,
        [first, second, id] if first == "feature" && second == "get" => Target::Feature(id),
        [first, second, rest @ ..] if first == "root" && second == "detect" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::RootDetect(rest)
        }
        [first, second, rest @ ..] if first == "root" && second == "profile" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::RootProfile(parse_root_profile_args(rest)?)
        }
        [first, second, rest @ ..] if first == "root" && second == "grants" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::RootGrants(parse_root_grants_args(rest)?)
        }
        [first, second, rest @ ..] if first == "root" && second == "modules" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::RootModules(parse_root_modules_args(rest)?)
        }
        [first, second, rest @ ..] if first == "root" && second == "extensions" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::RootExtensions(parse_root_extensions_args(rest)?)
        }
        [first, second, rest @ ..] if first == "root" && second == "integration" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::RootIntegration(parse_root_integration_args(rest)?)
        }
        [first, second, rest @ ..] if first == "root" && second == "audit" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::RootAudit(parse_root_audit_args(rest)?)
        }
        [first, second, rest @ ..] if first == "root" && second == "policy" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::RootPolicy(parse_root_policy_args(rest)?)
        }
        [first, second, rest @ ..] if first == "kpm" && second == "backend" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::KpmBackend(parse_kpm_backend_args(rest)?)
        }
        [first, rest @ ..] if first == "plan" => {
            if rest.is_empty() {
                return Err(ProbeError::InvalidCommand);
            }
            Target::Plan(rest)
        }
        _ => return Err(ProbeError::InvalidCommand),
    };
    let mut data = Vec::new();
    let config = if read_config {
        input
            .take((MAX_CONFIG_BYTES + 1) as u64)
            .read_to_end(&mut data)
            .map_err(|_| ProbeError::ReadFailed)?;
        Some(data.as_slice())
    } else {
        None
    };
    Ok(match target {
        Target::Capabilities => json!(capabilities(config)?),
        Target::Feature(id) => json!(feature(id, config)?),
        Target::Plan(ids) => {
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            json!(plan(&ids, config)?)
        }
        Target::RootDetect(evidence) => {
            let evidence: Vec<&str> = evidence.iter().map(String::as_str).collect();
            json!(classify_root_evidence(&evidence)?)
        }
        Target::RootProfile(profile) => {
            let input = RootProfileInput {
                uid: profile.uid.as_deref(),
                gid: profile.gid.as_deref(),
                groups: profile.groups.as_deref(),
                capabilities: profile.capabilities.as_deref(),
                selinux_context: profile.selinux_context.as_deref(),
                framework: profile.framework.as_deref(),
            };
            json!(validate_root_profile(&input))
        }
        Target::RootGrants(grants) => {
            let grants: Vec<&str> = grants.grants.iter().map(String::as_str).collect();
            json!(validate_root_grants(&grants))
        }
        Target::RootModules(modules) => {
            let module_specs: Vec<&str> = modules.modules.iter().map(String::as_str).collect();
            let dependency_specs: Vec<&str> =
                modules.dependencies.iter().map(String::as_str).collect();
            let conflict_specs: Vec<&str> = modules.conflicts.iter().map(String::as_str).collect();
            json!(validate_root_modules(
                &module_specs,
                &dependency_specs,
                &conflict_specs
            ))
        }
        Target::RootExtensions(extensions) => {
            let extension_specs: Vec<&str> =
                extensions.extensions.iter().map(String::as_str).collect();
            let capability_specs: Vec<&str> =
                extensions.capabilities.iter().map(String::as_str).collect();
            json!(validate_root_extensions(
                &extension_specs,
                &capability_specs
            ))
        }
        Target::RootIntegration(integration) => {
            let integration_specs: Vec<&str> = integration
                .integrations
                .iter()
                .map(String::as_str)
                .collect();
            let requirement_specs: Vec<&str> = integration
                .requirements
                .iter()
                .map(String::as_str)
                .collect();
            json!(validate_root_integration(
                &integration_specs,
                &requirement_specs
            ))
        }
        Target::RootAudit(audit) => {
            let event_specs: Vec<&str> = audit.events.iter().map(String::as_str).collect();
            json!(validate_root_audit(&event_specs))
        }
        Target::RootPolicy(policy) => {
            let rule_specs: Vec<&str> = policy.rules.iter().map(String::as_str).collect();
            json!(validate_root_policy(&rule_specs))
        }
        Target::KpmBackend(backend) => {
            let backend_specs: Vec<&str> = backend.backends.iter().map(String::as_str).collect();
            json!(validate_kpm_backend(&backend_specs))
        }
    })
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let args = args
        .into_iter()
        .map(|s| s.into_string().map_err(|_| ProbeError::InvalidCommand))
        .collect::<Result<Vec<_>, _>>();
    let result = args.and_then(|args| run(&args, io::stdin().lock()));
    let (ok, payload) = match result {
        Ok(value) => (true, json!({"result": value})),
        Err(error) => (
            false,
            json!({"error": {
                "code": error.code(),
                "message": error.message(),
                "recoverable": true,
            }}),
        ),
    };
    let mut envelope = json!({"schema_version": SCHEMA_VERSION, "request_id": null, "ok": ok});
    envelope
        .as_object_mut()
        .unwrap()
        .extend(payload.as_object().unwrap().clone());
    println!("{envelope}");
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}
