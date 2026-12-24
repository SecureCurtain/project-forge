#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use chrono::Utc;
use serde::{Deserialize, Serialize};
use shared_core::{
    frameworks::{
        get_framework_registry, get_methodology_stages, render_project_roadmap_md,
        validate_framework_composition,
    },
    integrity::{
        compute_chained_hash, load_encrypted_json, load_or_init_vault_key, save_encrypted_json,
        sha256_digest,verify_chained_hash,
    },
        models::{
        AccessRole, AttachedAddon, FrameworkSubtype, GlobalPreferences, MembershipTier,
        ProjectConfig, ProjectTask, ReviewerRole, ReviewerSignature, SecurityClearance,
        ShareholderTicket, TaskPriority, TeamMember, TicketQuery, TicketStatus,
    },
};
use std::io::{Read, Write};
use std::net::IpAddr;
use std::sync::Mutex;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tauri::{Manager, State, WindowEvent};
use tauri_plugin_shell::process::CommandChild;
use tauri_plugin_shell::ShellExt;
use totp_rs::{Builder, Secret};
use uuid::Uuid;

const HMAC_SECRET_KEY: &[u8] = b"PROJECT_FORGE_LOCAL_TAMPER_GUARD_KEY_V1";
const INTAKE_FILE: &str = "intake_queue.json";
const PROJECTS_FILE: &str = "projects.json";
const TASKS_FILE: &str = "project_tasks.json";
const REVIEW_LEDGER_FILE: &str = "review_ledger.json";
const VAULT_KEY_FILE: &str = "vault.key";
const TLS_CERT_FILE: &str = "portal_cert.pem";
const TLS_KEY_FILE: &str = "portal_key.pem";
const USERS_FILE: &str = "users_vault.json";
const TEAM_FILE: &str = "team_directory.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UserAccount {
    username: String,
    display_name: String,
    password_hash: String,
    role: String,
    must_change_password: bool,
    active: bool,
    #[serde(default)]
    totp_secret_b32: Option<String>,
    #[serde(default)]
    totp_enabled: bool,
}

#[derive(Serialize)]
pub struct AuthSessionResponse {
    authenticated: bool,
    username: String,
    display_name: String,
    role: String,
    must_change_password: bool,
    totp_required: bool,
}

fn generate_totp_b32() -> String {
    Secret::generate().to_base32()
}

fn verify_totp_code(secret_b32: &str, code: &str) -> bool {
    let clean_code = code.trim().replace(' ', "");
    if clean_code.len() != 6 {
        return false;
    }
    let Ok(secret) = Secret::try_from_base32(secret_b32.trim()) else {
        return false;
    };
    let Ok(totp) = Builder::new().with_secret(secret).build() else {
        return false;
    };
    totp.check_current(&clean_code).is_some()
}

fn hash_password(username: &str, password: &str) -> String {
    let salted = format!(
        "PF_AUTH_SALT_V1:{}:{}",
        username.trim().to_lowercase(),
        password
    );
    sha256_digest(salted.as_bytes())
}

fn load_or_init_users() -> Result<Vec<UserAccount>, String> {
    let key = vault_key()?;
    let path = Path::new(USERS_FILE);
    let mut users: Vec<UserAccount> = load_encrypted_json(path, &key)?;

    if users.is_empty() {
        users.push(UserAccount {
            username: "Admin".to_string(),
            display_name: "System Administrator".to_string(),
            password_hash: hash_password("Admin", "Admin"),
            role: "Administrator".to_string(),
            must_change_password: true,
            active: true,
            totp_secret_b32: None,
            totp_enabled: false,
        });
        save_encrypted_json(path, &users, &key)?;
    }
    Ok(users)
}


fn tls_enabled() -> bool {
    Path::new(TLS_CERT_FILE).exists() && Path::new(TLS_KEY_FILE).exists()
}

fn vault_key() -> Result<[u8; 32], String> {
    load_or_init_vault_key(Path::new(VAULT_KEY_FILE))
}

fn record_reviewer_signature(
    reviewer_name: String,
    reviewer_role: ReviewerRole,
    action: String,
    target_record_id: String,
    notes: Option<String>,
) -> Result<ReviewerSignature, String> {
    if reviewer_name.trim().is_empty() {
        return Err("Reviewer identity is required to sign this action.".into());
    }

    let key = vault_key()?;
    let mut ledger: Vec<ReviewerSignature> = load_encrypted_json(Path::new(REVIEW_LEDGER_FILE), &key)?;

    let prev_hash = ledger
        .last()
        .map(|s: &ReviewerSignature| s.record_hash.clone())
        .unwrap_or_else(|| "GENESIS_REVIEW_CHAIN".into());

    let mut sig = ReviewerSignature {
        signature_id: Uuid::new_v4(),
        reviewer_name: reviewer_name.trim().to_string(),
        reviewer_role,
        action,
        target_record_id,
        notes: notes.and_then(|n| {
            let trimmed = n.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        }),
        signed_at: Utc::now(),
        prev_hash,
        record_hash: String::new(),
    };

    sig.record_hash = compute_chained_hash(&sig.prev_hash, &sig, HMAC_SECRET_KEY)?;
    ledger.push(sig.clone());

    save_encrypted_json(Path::new(REVIEW_LEDGER_FILE), &ledger, &key)?;
    Ok(sig)
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct IntakeStore {
    tickets: Vec<ShareholderTicket>,
    queries: Vec<TicketQuery>,
}

#[derive(Serialize)]
struct VerifiedIntakeReport {
    tamper_detected: bool,
    tamper_message: Option<String>,
    tickets: Vec<ShareholderTicket>,
    queries: Vec<TicketQuery>,
}

fn intake_path() -> PathBuf {
    let local = PathBuf::from(INTAKE_FILE);
    if local.exists() {
        return local;
    }
    let parent = PathBuf::from("../").join(INTAKE_FILE);
    if parent.exists() {
        return parent;
    }
    local
}

fn projects_path() -> PathBuf {
    PathBuf::from(PROJECTS_FILE)
}

#[tauri::command]
fn fetch_frameworks() -> Vec<FrameworkSubtype> {
    get_framework_registry()
}

#[tauri::command]
fn compose_project(
    name: String,
    primary_framework_id: String,
    matrix_wrapper_id: Option<String>,
    attached_addons: Vec<AttachedAddon>,
    state: State<'_, AuthState>,
) -> Result<ProjectConfig, String> {
    if name.trim().is_empty() {
        return Err("Project name cannot be empty.".into());
    }
    
    let owner_username = {
        let guard = state.current_user.lock().map_err(|e| e.to_string())?;
        guard
            .as_ref()
            .map(|u| u.username.clone())
            .ok_or_else(|| "Authentication required to create a project.".to_string())?
    };

    validate_framework_composition(
        &primary_framework_id,
        matrix_wrapper_id.as_deref(),
        &attached_addons,
    )?;

    let key = vault_key()?;
    let mut existing: Vec<ProjectConfig> = load_encrypted_json(&projects_path(), &key)?;

    let prev_hash = existing
        .last()
        .map(|p| p.record_hash.clone())
        .unwrap_or_else(|| "GENESIS_PROJECT_CHAIN".into());

    let mut project = ProjectConfig {
        id: Uuid::new_v4(),
        name: name.trim().to_string(),
        owner_username,
        primary_framework_id,
        matrix_wrapper_id,
        attached_addons,
        created_at: Utc::now(),
        record_hash: String::new(),
    };

    project.record_hash = compute_chained_hash(&prev_hash, &project, HMAC_SECRET_KEY)?;
    existing.push(project.clone());

    save_encrypted_json(&projects_path(), &existing, &key)?;
    Ok(project)
}

#[tauri::command]
fn list_projects(state: State<'_, AuthState>) -> Vec<ProjectConfig> {
    let current_user = match state.current_user.lock() {
        Ok(guard) => guard.as_ref().map(|u| u.username.clone()),
        Err(_) => None,
    };

    let Some(username) = current_user else {
        return Vec::new();
    };
     
    vault_key()
        .and_then(|key| load_encrypted_json::<Vec<ProjectConfig>>(&projects_path(), &key))
        .unwrap_or_default()
        .into_iter()
        .filter(|p| {
            p.owner_username.eq_ignore_ascii_case(&username)
                || (p.owner_username.is_empty() && username.eq_ignore_ascii_case("Admin"))
        })
        .collect()
}

#[tauri::command]
fn load_and_verify_tickets() -> VerifiedIntakeReport {
    let store: IntakeStore = fs::read_to_string(intake_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let mut tamper_detected = false;
    let mut tamper_message = None;

    let mut expected_prev = "GENESIS_TICKET_CHAIN".to_string();
    for ticket in &store.tickets {
        let mut check_copy = ticket.clone();
        let recorded_hash = check_copy.record_hash.clone();
        check_copy.record_hash = String::new();

        if ticket.prev_hash != expected_prev
            || !verify_chained_hash(&expected_prev, &check_copy, &recorded_hash, HMAC_SECRET_KEY)
        {
            tamper_detected = true;
            tamper_message = Some(format!(
                "SECURITY ALERT: Hash chain broken at ticket '{}'. External tampering detected!",
                ticket.ticket_id
            ));
            break;
        }
        expected_prev = recorded_hash;
    }

    VerifiedIntakeReport {
        tamper_detected,
        tamper_message,
        tickets: store.tickets,
        queries: store.queries,
    }
}

#[tauri::command]
fn triage_ticket(
    ticket_id: String,
    new_status: TicketStatus,
    public_note: Option<String>,
    reviewer_name: String,
    reviewer_role: ReviewerRole,
) -> Result<ReviewerSignature, String> {
    let sig = record_reviewer_signature(
        reviewer_name.clone(),
        reviewer_role.clone(),
        format!("TRIAGE:{:?}", new_status),
        ticket_id.clone(),
        public_note.clone(),
    )?;

    let path = intake_path();
    let mut store: IntakeStore = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .ok_or_else(|| "No intake_queue.json found yet.".to_string())?;

    let target = store
        .tickets
        .iter_mut()
        .find(|t| t.ticket_id == ticket_id)
        .ok_or_else(|| format!("Ticket '{}' not found.", ticket_id))?;

    target.status = new_status;
    let signed_stamp = format!(
        "[Signed by {} ({}) • Sig {}]",
        sig.reviewer_name,
        sig.reviewer_role.as_label(),
        &sig.record_hash[..10]
    );
    target.developer_public_note = Some(match public_note {
        Some(note) if !note.trim().is_empty() => format!("{} {}", note.trim(), signed_stamp),
        _ => signed_stamp,
    });

    let mut prev = "GENESIS_TICKET_CHAIN".to_string();
    for t in &mut store.tickets {
        t.prev_hash = prev.clone();
        t.record_hash = String::new();
        let new_hash = compute_chained_hash(&prev, t, HMAC_SECRET_KEY)?;
        t.record_hash = new_hash.clone();
        prev = new_hash;
    }

    let json = serde_json::to_string_pretty(&store).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(sig)
}

#[tauri::command]
fn get_project_stages(primary_id: String, matrix_wrapper_id: Option<String>) -> Vec<String> {
    get_methodology_stages(&primary_id, matrix_wrapper_id.as_deref())
}

#[tauri::command]
fn list_project_tasks(project_id: Uuid) -> Vec<ProjectTask> {
    vault_key()
        .and_then(|key| load_encrypted_json::<Vec<ProjectTask>>(Path::new(TASKS_FILE), &key))
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.project_id == project_id)
        .collect()
}

#[tauri::command]
fn create_project_task(
    project_id: Uuid,
    title: String,
    description: String,
    stage: String,
    priority: TaskPriority,
    functional_owner: Option<String>,
    source_ticket_id: Option<String>,
    reviewer_name: Option<String>,
    reviewer_role: Option<ReviewerRole>,
) -> Result<ProjectTask, String> {
    if title.trim().is_empty() {
        return Err("Task title cannot be empty.".into());
    }

    if let Some(ref ticket_id) = source_ticket_id {
        let r_name = reviewer_name
            .filter(|n| n.trim().len() >= 2)
            .ok_or_else(|| {
                "Reviewer name (min 2 chars) is required to promote a shareholder ticket."
                    .to_string()
            })?;
        let r_role = reviewer_role.ok_or_else(|| {
            "Authorized reviewer role is required to promote a shareholder ticket.".to_string()
        })?;

        record_reviewer_signature(
            r_name,
            r_role,
            "PROMOTE_TO_ROADMAP".to_string(),
            ticket_id.clone(),
            Some(format!("Promoted to stage '{}'", stage)),
        )?;
    }

    let key = vault_key()?;
    let mut all_tasks: Vec<ProjectTask> = load_encrypted_json(Path::new(TASKS_FILE), &key)?;

    if let Some(ref ticket_id) = source_ticket_id {
        if all_tasks
            .iter()
            .any(|t| t.source_ticket_id.as_deref() == Some(ticket_id.as_str()))
        {
            return Err(format!(
                "Ticket '{}' has already been promoted to a project board.",
                ticket_id
            ));
        }
    }

    let prev_hash = all_tasks
        .last()
        .map(|t| t.record_hash.clone())
        .unwrap_or_else(|| "GENESIS_TASK_CHAIN".into());

    let mut task = ProjectTask {
        id: Uuid::new_v4(),
        project_id,
        title: title.trim().to_string(),
        description: description.trim().to_string(),
        stage,
        priority,
        functional_owner,
        source_ticket_id,
        created_at: Utc::now(),
        record_hash: String::new(),
    };

    task.record_hash = compute_chained_hash(&prev_hash, &task, HMAC_SECRET_KEY)?;
    all_tasks.push(task.clone());

    save_encrypted_json(Path::new(TASKS_FILE), &all_tasks, &key)?;
    Ok(task)
}
#[tauri::command]
fn move_project_task(task_id: Uuid, new_stage: String) -> Result<(), String> {
    let key = vault_key()?;
    let mut all_tasks: Vec<ProjectTask> = load_encrypted_json(Path::new(TASKS_FILE), &key)?;

    if all_tasks.is_empty() {
        return Err("No tasks file found.".to_string());
    }

    let target = all_tasks
        .iter_mut()
        .find(|t| t.id == task_id)
        .ok_or_else(|| "Task not found.".to_string())?;

    target.stage = new_stage;

    let mut prev = "GENESIS_TASK_CHAIN".to_string();
    for t in &mut all_tasks {
        t.record_hash = String::new();
        let h = compute_chained_hash(&prev, t, HMAC_SECRET_KEY)?;
        t.record_hash = h.clone();
        prev = h;
    }

    save_encrypted_json(Path::new(TASKS_FILE), &all_tasks, &key)?;
    Ok(())
}

#[tauri::command]
fn export_project_roadmap_md(project_id: Uuid) -> Result<String, String> {
    let key = vault_key()?;
    let projects: Vec<ProjectConfig> = load_encrypted_json(&projects_path(), &key)?;

    let project = projects
        .into_iter()
        .find(|p| p.id == project_id)
        .ok_or_else(|| "Project not found.".to_string())?;

    let tasks = list_project_tasks(project_id);
    let markdown = render_project_roadmap_md(&project, &tasks);

    let safe_filename = format!(
        "ROADMAP_{}.md",
        project
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect::<String>()
    );

    fs::write(&safe_filename, &markdown).map_err(|e| e.to_string())?;
    Ok(safe_filename)
}

#[derive(Serialize)]
struct AuditBlockEntry {
    index: usize,
    chain_type: String,
    record_id: String,
    summary: String,
    timestamp: String,
    prev_hash_short: String,
    record_hash_short: String,
    valid: bool,
    failure_reason: Option<String>,
}

#[derive(Serialize)]
struct AuditChainReport {
    total_blocks: usize,
    valid_blocks: usize,
    tampered_blocks: usize,
    blocks: Vec<AuditBlockEntry>,
}

fn short_hash(h: &str) -> String {
    if h.len() > 14 {
        format!("{}…{}", &h[..8], &h[h.len() - 6..])
    } else {
        h.to_string()
    }
}

#[tauri::command]
fn inspect_audit_chain() -> AuditChainReport {
    let mut blocks = Vec::new();
    let key = vault_key().unwrap_or([0u8; 32]);

    // 1. Audit Shareholder Ticket Chain (intake_queue.json)
    let store: IntakeStore = fs::read_to_string(intake_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let mut expected_ticket_prev = "GENESIS_TICKET_CHAIN".to_string();
    for (idx, ticket) in store.tickets.iter().enumerate() {
        let mut check_copy = ticket.clone();
        let recorded_hash = check_copy.record_hash.clone();
        check_copy.record_hash = String::new();

        let prev_matches = ticket.prev_hash == expected_ticket_prev;
        let hash_matches =
            verify_chained_hash(&expected_ticket_prev, &check_copy, &recorded_hash, HMAC_SECRET_KEY);
        let valid = prev_matches && hash_matches;

        let failure_reason = if !prev_matches {
            Some("Broken prev_hash link (block deleted or reordered)".to_string())
        } else if !hash_matches {
            Some("HMAC-SHA256 payload mismatch (record modified on disk)".to_string())
        } else {
            None
        };

        blocks.push(AuditBlockEntry {
            index: idx + 1,
            chain_type: "Ticket".to_string(),
            record_id: ticket.ticket_id.clone(),
            summary: format!("{} (by {})", ticket.title, ticket.submitter_name),
            timestamp: ticket.submitted_at.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
            prev_hash_short: short_hash(&ticket.prev_hash),
            record_hash_short: short_hash(&recorded_hash),
            valid,
            failure_reason,
        });

        expected_ticket_prev = recorded_hash;
    }

    // 2. Audit Project Configuration Chain (projects.json - Encrypted Vault)
    let projects: Vec<ProjectConfig> =
        load_encrypted_json(&projects_path(), &key).unwrap_or_default();

    let mut expected_proj_prev = "GENESIS_PROJECT_CHAIN".to_string();
    for (idx, proj) in projects.iter().enumerate() {
        let mut check_copy = proj.clone();
        let recorded_hash = check_copy.record_hash.clone();
        check_copy.record_hash = String::new();

        let valid = verify_chained_hash(
            &expected_proj_prev,
            &check_copy,
            &recorded_hash,
            HMAC_SECRET_KEY,
        );

        blocks.push(AuditBlockEntry {
            index: idx + 1,
            chain_type: "Project".to_string(),
            record_id: proj.id.to_string()[..8].to_uppercase(),
            summary: format!("{} [{}]", proj.name, proj.primary_framework_id),
            timestamp: proj.created_at.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
            prev_hash_short: short_hash(&expected_proj_prev),
            record_hash_short: short_hash(&recorded_hash),
            valid,
            failure_reason: if valid {
                None
            } else {
                Some("HMAC-SHA256 mismatch in projects.json".to_string())
            },
        });

        expected_proj_prev = recorded_hash;
    }

    // 3. Audit Role-Based Reviewer Signature Ledger (review_ledger.json - Encrypted Vault)
    let reviews: Vec<ReviewerSignature> =
        load_encrypted_json(Path::new(REVIEW_LEDGER_FILE), &key).unwrap_or_default();

    let mut expected_rev_prev = "GENESIS_REVIEW_CHAIN".to_string();
    for (idx, sig) in reviews.iter().enumerate() {
        let mut check_copy = sig.clone();
        let recorded_hash = check_copy.record_hash.clone();
        check_copy.record_hash = String::new();

        let prev_matches = sig.prev_hash == expected_rev_prev;
        let hash_matches =
            verify_chained_hash(&expected_rev_prev, &check_copy, &recorded_hash, HMAC_SECRET_KEY);
        let valid = prev_matches && hash_matches;

        blocks.push(AuditBlockEntry {
            index: idx + 1,
            chain_type: "Signature".to_string(),
            record_id: sig.target_record_id.clone(),
            summary: format!(
                "{} signed {} as {}",
                sig.reviewer_name,
                sig.action,
                sig.reviewer_role.as_label()
            ),
            timestamp: sig.signed_at.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
            prev_hash_short: short_hash(&sig.prev_hash),
            record_hash_short: short_hash(&recorded_hash),
            valid,
            failure_reason: if valid {
                None
            } else {
                Some("Broken reviewer signature chain in review_ledger.json".to_string())
            },
        });

        expected_rev_prev = recorded_hash;
    }

    let total_blocks = blocks.len();
    let valid_blocks = blocks.iter().filter(|b| b.valid).count();
    let tampered_blocks = total_blocks - valid_blocks;

    AuditChainReport {
        total_blocks,
        valid_blocks,
        tampered_blocks,
        blocks,
    }
}
#[derive(Serialize)]
struct BackupReport {
    zip_filename: String,
    included_files: usize,
    manifest_hash: String,
}

#[tauri::command]
fn create_workspace_backup() -> Result<BackupReport, String> {
    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let zip_filename = format!("project_forge_backup_{timestamp}.zip");
    let file = fs::File::create(&zip_filename)
        .map_err(|e| format!("Failed to create backup archive: {e}"))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let candidates = [
        PROJECTS_FILE,
        TASKS_FILE,
        REVIEW_LEDGER_FILE,
        INTAKE_FILE,
    ];

    let mut manifest_lines = vec![
        format!("Project Forge Tamper-Evident Workspace Backup"),
        format!("Created: {}", Utc::now().to_rfc3339()),
        format!("Note: vault.key is intentionally excluded for security; store vault.key separately."),
        String::new(),
    ];

    let mut included_files = 0usize;
    for name in candidates {
        let path = if name == INTAKE_FILE {
            intake_path()
        } else {
            PathBuf::from(name)
        };
        if path.exists() {
            let bytes = fs::read(&path)
                .map_err(|e| format!("Failed to read '{}' for backup: {e}", name))?;
            let digest = sha256_digest(&bytes);
            manifest_lines.push(format!("{digest}  {name}"));

            zip.start_file(name, options)
                .map_err(|e| format!("Zip entry error for '{name}': {e}"))?;
            zip.write_all(&bytes)
                .map_err(|e| format!("Zip write error for '{name}': {e}"))?;
            included_files += 1;
        }
    }

    let manifest_body = manifest_lines.join("\n");
    let manifest_hash = sha256_digest(manifest_body.as_bytes());

    zip.start_file("MANIFEST.sha256", options)
        .map_err(|e| format!("Failed to add MANIFEST.sha256: {e}"))?;
    zip.write_all(manifest_body.as_bytes())
        .map_err(|e| format!("Failed to write MANIFEST.sha256: {e}"))?;

    zip.finish()
        .map_err(|e| format!("Failed to finalize backup zip: {e}"))?;

    Ok(BackupReport {
        zip_filename,
        included_files,
        manifest_hash,
    })
}

#[tauri::command]
fn verify_workspace_backup(zip_filename: String) -> Result<String, String> {
    let file = fs::File::open(zip_filename.trim())
        .map_err(|e| format!("Could not open '{}': {e}", zip_filename.trim()))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Invalid zip archive: {e}"))?;

    let mut manifest_text = String::new();
    {
        let mut mf = archive
            .by_name("MANIFEST.sha256")
            .map_err(|_| "SECURITY ALERT: MANIFEST.sha256 missing from backup archive!".to_string())?;
        mf.read_to_string(&mut manifest_text)
            .map_err(|e| format!("Failed to read MANIFEST.sha256: {e}"))?;
    }

    let mut verified_count = 0usize;
    for line in manifest_text.lines() {
        let mut parts = line.splitn(2, "  ");
        if let (Some(expected_hash), Some(fname)) = (parts.next(), parts.next()) {
            if expected_hash.len() == 64 {
                let mut entry = archive
                    .by_name(fname)
                    .map_err(|_| format!("SECURITY ALERT: Listed file '{fname}' missing from zip!"))?;
                let mut buf = Vec::new();
                entry
                    .read_to_end(&mut buf)
                    .map_err(|e| format!("Error reading '{fname}': {e}"))?;
                let actual_hash = sha256_digest(&buf);
                if actual_hash != expected_hash {
                    return Err(format!(
                        "SECURITY ALERT: SHA-256 mismatch for '{fname}' inside backup archive!"
                    ));
                }
                verified_count += 1;
            }
        }
    }

    Ok(format!(
        "Backup Verified: {verified_count} encrypted vault/intake files match MANIFEST.sha256."
    ))
}

#[derive(Serialize)]
struct NetworkInterfaceEntry {
    name: String,
    ip: String,
    zone: String,
    portal_allowed: bool,
}

#[derive(Serialize)]
struct NetworkSecurityReport {
    wan_exposed: bool,
    status_summary: String,
    recommended_url: String,
    interfaces: Vec<NetworkInterfaceEntry>,
}

#[tauri::command]
fn inspect_network_interfaces() -> NetworkSecurityReport {
    let mut interfaces = Vec::new();
    let mut wan_exposed = false;
    let mut vpn_ip: Option<String> = None;
    let mut lan_ip: Option<String> = None;

    if let Ok(list) = local_ip_address::list_afinet_netifas() {
        for (name, ip) in list {
            if let IpAddr::V4(v4) = ip {
                let octets = v4.octets();
                let (zone, allowed) = if v4.is_loopback() {
                    ("Loopback (Local Only)".to_string(), true)
                } else if octets[0] == 100 && (64..=127).contains(&octets[1]) {
                    if vpn_ip.is_none() {
                        vpn_ip = Some(v4.to_string());
                    }
                    ("VPN Subnet (Tailscale / CGNAT 100.64/10)".to_string(), true)
                } else if v4.is_private() {
                    if lan_ip.is_none() {
                        lan_ip = Some(v4.to_string());
                    }
                    ("Private LAN (RFC 1918)".to_string(), true)
                } else if v4.is_link_local() {
                    ("Link-Local (169.254/16)".to_string(), false)
                } else {
                    wan_exposed = true;
                    ("PUBLIC WAN IP (Blocked by Portal Middleware)".to_string(), false)
                };

                interfaces.push(NetworkInterfaceEntry {
                    name,
                    ip: v4.to_string(),
                    zone,
                    portal_allowed: allowed,
                });
            }
        }
    }

let scheme = if tls_enabled() { "https" } else { "http" };
let recommended_url = format!(
    "{scheme}://{}:8443",
    vpn_ip
        .or(lan_ip)
        .unwrap_or_else(|| "127.0.0.1".to_string())
);


    let status_summary = if wan_exposed {
        "NOTICE: Public WAN interface detected on host — Shareholder Portal middleware actively blocks WAN connections.".to_string()
    } else {
        "ISOLATED: Zero public WAN interfaces detected. Portal (:8443) restricted to Loopback, Private LAN, and VPN subnets.".to_string()
    };

    NetworkSecurityReport {
        wan_exposed,
        status_summary,
        recommended_url,
        interfaces,
    }
}

#[derive(Serialize)]
struct TlsCertReport {
    cert_file: String,
    key_file: String,
    san_entries: Vec<String>,
    fingerprint_short: String,
}

#[tauri::command]
fn generate_local_tls_cert() -> Result<TlsCertReport, String> {
    let mut sans = vec!["localhost".to_string(), "127.0.0.1".to_string()];

    if let Ok(list) = local_ip_address::list_afinet_netifas() {
        for (_name, ip) in list {
            if let IpAddr::V4(v4) = ip {
                let octets = v4.octets();
                let is_vpn = octets[0] == 100 && (64..=127).contains(&octets[1]);
                if (v4.is_private() || is_vpn) && !v4.is_loopback() {
                    let s = v4.to_string();
                    if !sans.contains(&s) {
                        sans.push(s);
                    }
                }
            }
        }
    }

    let certified = rcgen::generate_simple_self_signed(sans.clone())
        .map_err(|e| format!("Failed to generate TLS certificate: {e}"))?;

    let cert_pem = certified.cert.pem();
    let key_pem = certified.signing_key.serialize_pem();

    fs::write(TLS_CERT_FILE, &cert_pem)
        .map_err(|e| format!("Failed to write {TLS_CERT_FILE}: {e}"))?;
    fs::write(TLS_KEY_FILE, &key_pem)
        .map_err(|e| format!("Failed to write {TLS_KEY_FILE}: {e}"))?;

    let full_fp = sha256_digest(cert_pem.as_bytes());
    let fingerprint_short = format!("{}…{}", &full_fp[..10], &full_fp[full_fp.len() - 8..]);

    Ok(TlsCertReport {
        cert_file: TLS_CERT_FILE.to_string(),
        key_file: TLS_KEY_FILE.to_string(),
        san_entries: sans,
        fingerprint_short,
    })
}

#[derive(Serialize)]
pub struct OnboardingInviteResponse {
    member_id: Uuid,
    email: String,
    invite_token: String,
    totp_secret_b32: String,
    otpauth_uri: String,
}

#[tauri::command]
fn list_team_members() -> Vec<TeamMember> {
    vault_key()
        .and_then(|key| load_encrypted_json(Path::new(TEAM_FILE), &key))
        .unwrap_or_default()
}

#[tauri::command]
fn upsert_team_member(
    id: Option<Uuid>,
    project_id: Option<Uuid>,
    name: String,
    email: String,
    access_role: AccessRole,
    position: String,
    membership_tier: MembershipTier,
    availability: String,
    subteam: String,
    responsibilities: String,
    preferred_contact: String,
    manager: String,
    organization: String,
    global_prefs: GlobalPreferences,
    background_screened: bool,
    clearance_level: SecurityClearance,
) -> Result<TeamMember, String> {
    let clean_name = name.trim().to_string();
    let clean_email = email.trim().to_lowercase();
    if clean_name.is_empty() || !clean_email.contains('@') {
        return Err("Valid Full Name and Email Address are required.".into());
    }

    let key = vault_key()?;
    let mut members: Vec<TeamMember> = load_encrypted_json(Path::new(TEAM_FILE), &key)?;

    if let Some(target_id) = id {
        let m = members
            .iter_mut()
            .find(|m| m.id == target_id)
            .ok_or_else(|| "Team member not found.".to_string())?;
        m.project_id = project_id;
        m.name = clean_name;
        m.email = clean_email;
        m.access_role = access_role;
        m.position = position.trim().to_string();
        m.membership_tier = membership_tier;
        m.availability = availability.trim().to_string();
        m.subteam = subteam.trim().to_string();
        m.responsibilities = responsibilities.trim().to_string();
        m.preferred_contact = preferred_contact.trim().to_string();
        m.manager = manager.trim().to_string();
        m.organization = organization.trim().to_string();
        m.global_prefs = global_prefs;
        m.background_screened = background_screened;
        m.clearance_level = clearance_level;
        let updated = m.clone();
        save_encrypted_json(Path::new(TEAM_FILE), &members, &key)?;
        return Ok(updated);
    }

    if members.iter().any(|m| m.email == clean_email) {
        return Err(format!("A team member with email '{clean_email}' already exists."));
    }

    let prev_hash = members
        .last()
        .map(|m| m.record_hash.clone())
        .unwrap_or_else(|| "GENESIS_TEAM_CHAIN".into());

    let mut member = TeamMember {
        id: Uuid::new_v4(),
        project_id,
        name: clean_name,
        email: clean_email,
        access_role,
        position: position.trim().to_string(),
        membership_tier,
        availability: availability.trim().to_string(),
        subteam: subteam.trim().to_string(),
        responsibilities: responsibilities.trim().to_string(),
        preferred_contact: preferred_contact.trim().to_string(),
        manager: manager.trim().to_string(),
        organization: organization.trim().to_string(),
        global_prefs,
        background_screened,
        clearance_level,
        active_access: true,
        invite_token: None,
        totp_secret_b32: None,
        totp_enrolled: false,
        created_at: Utc::now(),
        record_hash: String::new(),
    };

    member.record_hash = compute_chained_hash(&prev_hash, &member, HMAC_SECRET_KEY)?;
    members.push(member.clone());
    save_encrypted_json(Path::new(TEAM_FILE), &members, &key)?;
    Ok(member)
}

#[tauri::command]
fn generate_member_invite(member_id: Uuid) -> Result<OnboardingInviteResponse, String> {
    let key = vault_key()?;
    let mut members: Vec<TeamMember> = load_encrypted_json(Path::new(TEAM_FILE), &key)?;
    let member = members
        .iter_mut()
        .find(|m| m.id == member_id)
        .ok_or_else(|| "Team member not found.".to_string())?;

    let token = format!(
        "PF-INV-{}",
        Uuid::new_v4().to_string()[..8].to_uppercase()
    );
    let secret_b32 = generate_totp_b32();
    let otpauth_uri = format!(
        "otpauth://totp/ProjectForge:{}?secret={}&issuer=ProjectForge&algorithm=SHA1&digits=6&period=30",
        member.email, secret_b32
    );

    member.invite_token = Some(token.clone());
    member.totp_secret_b32 = Some(secret_b32.clone());
    member.active_access = true;

    let email = member.email.clone();
    save_encrypted_json(Path::new(TEAM_FILE), &members, &key)?;

    Ok(OnboardingInviteResponse {
        member_id,
        email,
        invite_token: token,
        totp_secret_b32: secret_b32,
        otpauth_uri,
    })
}

#[tauri::command]
fn complete_member_onboarding(
    email: String,
    invite_token: String,
    new_password: String,
    totp_code: String,
    state: State<'_, AuthState>,
) -> Result<AuthSessionResponse, String> {
    if new_password.trim().len() < 8 {
        return Err("Password must be at least 8 characters long.".into());
    }

    let key = vault_key()?;
    let mut members: Vec<TeamMember> = load_encrypted_json(Path::new(TEAM_FILE), &key)?;
    let member = members
        .iter_mut()
        .find(|m| m.email.eq_ignore_ascii_case(email.trim()))
        .ok_or_else(|| "No team member found with that email address.".to_string())?;

    if !member.active_access {
        return Err("Access Revoked: Your invite has been disabled by an administrator.".into());
    }

    let expected_token = member
        .invite_token
        .as_deref()
        .ok_or_else(|| "No active onboarding invite found for this account.".to_string())?;

    if expected_token != invite_token.trim() {
        return Err("Invalid onboarding invite token.".into());
    }

    let secret_b32 = member
        .totp_secret_b32
        .as_deref()
        .ok_or_else(|| "2FA secret missing on invite.".to_string())?;

    if !verify_totp_code(secret_b32, &totp_code) {
        return Err("Invalid 6-digit authenticator app code. Scan or enter the secret key and try again.".into());
    }

    member.invite_token = None;
    member.totp_enrolled = true;

    let role_str = match member.access_role {
        AccessRole::Viewer => "Viewer",
        AccessRole::Editor => "Editor",
        AccessRole::Administrator => "Administrator",
    }
    .to_string();

    let mut users = load_or_init_users()?;
    users.retain(|u| !u.username.eq_ignore_ascii_case(&member.email));
    users.push(UserAccount {
        username: member.email.clone(),
        display_name: member.name.clone(),
        password_hash: hash_password(&member.email, &new_password),
        role: role_str.clone(),
        must_change_password: false,
        active: true,
        totp_secret_b32: Some(secret_b32.to_string()),
        totp_enabled: true,
    });

    let session = AuthSessionResponse {
        authenticated: true,
        username: member.email.clone(),
        display_name: member.name.clone(),
        role: role_str,
        must_change_password: false,
        totp_required: false,
    };

    save_encrypted_json(Path::new(TEAM_FILE), &members, &key)?;
    save_encrypted_json(Path::new(USERS_FILE), &users, &key)?;

    let mut guard = state.current_user.lock().map_err(|e| e.to_string())?;
    *guard = Some(AuthSessionResponse {
        authenticated: true,
        username: session.username.clone(),
        display_name: session.display_name.clone(),
        role: session.role.clone(),
        must_change_password: false,
        totp_required: false,
    });

    Ok(session)
}

#[tauri::command]
fn toggle_member_access(
    member_id: Uuid,
    active_access: bool,
    reviewer_name: String,
) -> Result<TeamMember, String> {
    let key = vault_key()?;
    let mut members: Vec<TeamMember> = load_encrypted_json(Path::new(TEAM_FILE), &key)?;
    let member = members
        .iter_mut()
        .find(|m| m.id == member_id)
        .ok_or_else(|| "Team member not found.".to_string())?;

    member.active_access = active_access;
    let updated = member.clone();

    let mut users = load_or_init_users()?;
    if let Some(acc) = users
        .iter_mut()
        .find(|u| u.username.eq_ignore_ascii_case(&updated.email))
    {
        acc.active = active_access;
    }

    save_encrypted_json(Path::new(TEAM_FILE), &members, &key)?;
    save_encrypted_json(Path::new(USERS_FILE), &users, &key)?;

    let actor = if reviewer_name.trim().len() >= 2 {
        reviewer_name.trim().to_string()
    } else {
        "System Administrator".to_string()
    };

    let _ = record_reviewer_signature(
        actor,
        ReviewerRole::SecurityOfficer,
        if active_access {
            "ACCESS_GRANTED".to_string()
        } else {
            "ACCESS_REVOKED".to_string()
        },
        updated.email.clone(),
        Some(format!("{} access set to {}", updated.name, active_access)),
    );

    Ok(updated)
}

pub struct AuthState {
    pub current_user: Mutex<Option<AuthSessionResponse>>,
}

#[tauri::command]
fn login_user(
    username: String,
    password: String,
    totp_code: Option<String>,
    state: State<'_, AuthState>,
) -> Result<AuthSessionResponse, String> {
    let uname = username.trim();
    if uname.is_empty() || password.is_empty() {
        return Err("Username and password are required.".into());
    }

    let users = load_or_init_users()?;
    let account = users
        .iter()
        .find(|u| {
            u.username.eq_ignore_ascii_case(uname) || u.display_name.eq_ignore_ascii_case(uname)
        })
        .ok_or_else(|| "Invalid username or password.".to_string())?;

    if !account.active {
        return Err("Access Revoked: This account has been disabled by an administrator.".into());
    }

    let candidate_hash = hash_password(&account.username, &password);
    if candidate_hash != account.password_hash {
        return Err("Invalid username or password.".to_string());
    }

    if account.totp_enabled {
        let Some(ref code) = totp_code.filter(|c| !c.trim().is_empty()) else {
            return Ok(AuthSessionResponse {
                authenticated: false,
                username: account.username.clone(),
                display_name: account.display_name.clone(),
                role: account.role.clone(),
                must_change_password: account.must_change_password,
                totp_required: true,
            });
        };
        let secret = account
            .totp_secret_b32
            .as_deref()
            .ok_or_else(|| "2FA configuration missing on account.".to_string())?;
        if !verify_totp_code(secret, code) {
            return Err("Invalid 6-digit authenticator code.".into());
        }
    }

    let session = AuthSessionResponse {
        authenticated: true,
        username: account.username.clone(),
        display_name: account.display_name.clone(),
        role: account.role.clone(),
        must_change_password: account.must_change_password,
        totp_required: false,
    };

    if !account.must_change_password {
        let mut guard = state.current_user.lock().map_err(|e| e.to_string())?;
        *guard = Some(AuthSessionResponse {
            authenticated: true,
            username: account.username.clone(),
            display_name: account.display_name.clone(),
            role: account.role.clone(),
            must_change_password: false,
            totp_required: false,
        });
    }

    Ok(session)
}

#[tauri::command]
fn change_own_password(
    username: String,
    current_password: String,
    new_password: String,
    display_name: Option<String>,
    state: State<'_, AuthState>,
) -> Result<AuthSessionResponse, String> {
    if new_password.trim().len() < 8 {
        return Err("New password must be at least 8 characters long.".into());
    }
    if new_password == "Admin" || new_password == current_password {
        return Err("New password cannot be 'Admin' or match your temporary password.".into());
    }

    let key = vault_key()?;
    let mut users = load_or_init_users()?;
    let account = users
        .iter_mut()
        .find(|u| u.username.eq_ignore_ascii_case(username.trim()))
        .ok_or_else(|| "User account not found.".to_string())?;

    if hash_password(&account.username, &current_password) != account.password_hash {
        return Err("Current password is incorrect.".into());
    }

    account.password_hash = hash_password(&account.username, &new_password);
    account.must_change_password = false;
    if let Some(dname) = display_name {
        if !dname.trim().is_empty() {
            account.display_name = dname.trim().to_string();
        }
    }

    let session = AuthSessionResponse {
        authenticated: true,
        username: account.username.clone(),
        display_name: account.display_name.clone(),
        role: account.role.clone(),
        must_change_password: false,
        totp_required: false,
    };

    save_encrypted_json(Path::new(USERS_FILE), &users, &key)?;

    let mut guard = state.current_user.lock().map_err(|e| e.to_string())?;
    *guard = Some(AuthSessionResponse {
        authenticated: true,
        username: session.username.clone(),
        display_name: session.display_name.clone(),
        role: session.role.clone(),
        must_change_password: false,
        totp_required: false,
    });

    Ok(session)
}

#[tauri::command]
fn logout_user(state: State<'_, AuthState>) -> Result<(), String> {
    let mut guard = state.current_user.lock().map_err(|e| e.to_string())?;
    *guard = None;
    Ok(())
}

pub struct PortalState {
    pub child: Mutex<Option<CommandChild>>,
}

#[tauri::command]
fn start_portal(app: tauri::AppHandle, state: State<'_, PortalState>) -> Result<String, String> {
    let mut guard = state.child.lock().map_err(|e| e.to_string())?;
    if guard.is_some() {
        return Ok("running".to_string());
    }

    let sidecar = app
        .shell()
        .sidecar("shareholder-portal")
        .map_err(|e| format!("Failed to locate sidecar binary: {e}"))?;

    let (_rx, child) = sidecar
        .spawn()
        .map_err(|e| format!("Failed to start shareholder-portal: {e}"))?;

    *guard = Some(child);
    Ok("running".to_string())
}

#[tauri::command]
fn stop_portal(state: State<'_, PortalState>) -> Result<String, String> {
    let mut guard = state.child.lock().map_err(|e| e.to_string())?;
    if let Some(child) = guard.take() {
        child
            .kill()
            .map_err(|e| format!("Failed to stop shareholder-portal: {e}"))?;
    }
    Ok("stopped".to_string())
}

#[tauri::command]
fn portal_status(state: State<'_, PortalState>) -> Result<String, String> {
    let guard = state.child.lock().map_err(|e| e.to_string())?;
    Ok(if guard.is_some() { "running" } else { "stopped" }.to_string())
}

#[tauri::command]
fn get_portal_url() -> String {
    let mut vpn_ip: Option<String> = None;
    let mut lan_ip: Option<String> = None;

    if let Ok(interfaces) = local_ip_address::list_afinet_netifas() {
        for (_name, ip) in interfaces {
            if let IpAddr::V4(v4) = ip {
                if v4.is_loopback() {
                    continue;
                }
                let octets = v4.octets();
                if octets[0] == 100 && (64..=127).contains(&octets[1]) {
                    vpn_ip = Some(v4.to_string());
                } else if v4.is_private() && lan_ip.is_none() {
                    lan_ip = Some(v4.to_string());
                }
            }
        }
    }

let scheme = if tls_enabled() { "https" } else { "http" };
let host = vpn_ip
    .or(lan_ip)
    .unwrap_or_else(|| "127.0.0.1".to_string());
format!("{scheme}://{host}:8443")

}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(PortalState {
            child: Mutex::new(None),
        })
        .manage(AuthState {
         current_user: Mutex::new(None),
       })
        .on_window_event(|window, event| {
            if let WindowEvent::Destroyed = event {
                if let Some(state) = window.try_state::<PortalState>() {
                    if let Ok(mut guard) = state.child.lock() {
                        if let Some(child) = guard.take() {
                            let _ = child.kill();
                        }
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            fetch_frameworks,
            compose_project,
            list_projects,
            load_and_verify_tickets,
            triage_ticket,
            get_project_stages,
            list_project_tasks,
            create_project_task,
            move_project_task,
            export_project_roadmap_md,
            start_portal,
            stop_portal,
            portal_status,
            get_portal_url,
            inspect_audit_chain,
            create_workspace_backup,
            verify_workspace_backup,
            inspect_network_interfaces,
            generate_local_tls_cert,
            login_user,
            change_own_password,
            logout_user,
            list_team_members,
            upsert_team_member,
            generate_member_invite,
            complete_member_onboarding,
            toggle_member_access
        ])
        .run(tauri::generate_context!())
        .expect("error while running Project Forge desktop application");
}
