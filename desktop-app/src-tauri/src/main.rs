#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::sync::Mutex;
use tauri::{Manager, State, WindowEvent};
use tauri_plugin_shell::process::CommandChild;
use tauri_plugin_shell::ShellExt;
use chrono::Utc;
use std::net::IpAddr;
use serde::{Deserialize, Serialize};
use shared_core::{
    frameworks::{
        get_framework_registry, get_methodology_stages, render_project_roadmap_md,
        validate_framework_composition,
    },
    integrity::{compute_chained_hash, verify_chained_hash},
    models::{
        AttachedAddon, FrameworkSubtype, ProjectConfig, ProjectTask, ReviewerRole, ReviewerSignature, ShareholderTicket,
        TaskPriority, TicketQuery, TicketStatus,
    },
};

use std::{fs, path::PathBuf};
use uuid::Uuid;

const HMAC_SECRET_KEY: &[u8] = b"PROJECT_FORGE_LOCAL_TAMPER_GUARD_KEY_V1";
const INTAKE_FILE: &str = "intake_queue.json";
const PROJECTS_FILE: &str = "projects.json";
const TASKS_FILE: &str = "project_tasks.json";
const REVIEW_LEDGER_FILE: &str = "review_ledger.json";

fn record_reviewer_signature(
    reviewer_name: String,
    reviewer_role: ReviewerRole,
    action: String,
    target_record_id: String,
    notes: Option<String>,
) -> Result<ReviewerSignature, String> {
    if reviewer_name.trim().len() == 0 {
        return Err("Reviewer name cannot be empty.".into());
    }
    let mut ledger: Vec<ReviewerSignature> = fs::read_to_string(REVIEW_LEDGER_FILE)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let prev_hash = ledger
        .last()
        .map(|s| s.record_hash.clone())
        .unwrap_or_else(|| "GENESIS_REVIEW_CHAIN".into());

    let mut sig = ReviewerSignature {
        signature_id: Uuid::new_v4(),
        reviewer_name: reviewer_name.trim().to_string(),
        reviewer_role,
        action,
        target_record_id,
        notes: notes.and_then(|n| {
            let trimmed = n.trim().to_string();
            if trimmed.is_empty() { None } else { Some(trimmed) }
        }),
        signed_at: Utc::now(),
        prev_hash,
        record_hash: String::new(),
    };

    sig.record_hash = compute_chained_hash(&sig.prev_hash, &sig, HMAC_SECRET_KEY)?;
    ledger.push(sig.clone());

    let json = serde_json::to_string_pretty(&ledger).map_err(|e| e.to_string())?;
    fs::write(REVIEW_LEDGER_FILE, json).map_err(|e| e.to_string())?;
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
    // Checks current directory or parent workspace root so it shares the exact file with shareholder-portal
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
) -> Result<ProjectConfig, String> {
    println!(
        "DEBUG compose_project invoked: name='{}', primary='{}'",
        name, primary_framework_id
    );
    if name.trim().is_empty() {
        return Err("Project name cannot be empty.".into());
    }


    // Enforce creator rules (blocks splitting Scrum/Waterfall, allows XP/Kanban add-ons & Matrix wrappers)
    validate_framework_composition(
        &primary_framework_id,
        matrix_wrapper_id.as_deref(),
        &attached_addons,
    )?;

    let mut existing: Vec<ProjectConfig> = fs::read_to_string(projects_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let prev_hash = existing
        .last()
        .map(|p| p.record_hash.clone())
        .unwrap_or_else(|| "GENESIS_PROJECT_CHAIN".into());

    let mut project = ProjectConfig {
        id: Uuid::new_v4(),
        name: name.trim().to_string(),
        primary_framework_id,
        matrix_wrapper_id,
        attached_addons,
        created_at: Utc::now(),
        record_hash: String::new(),
    };

    project.record_hash = compute_chained_hash(&prev_hash, &project, HMAC_SECRET_KEY)?;
    existing.push(project.clone());

    let json = serde_json::to_string_pretty(&existing).map_err(|e| e.to_string())?;
    fs::write(projects_path(), json).map_err(|e| e.to_string())?;

    Ok(project)
}

#[tauri::command]
fn list_projects() -> Vec<ProjectConfig> {
    fs::read_to_string(projects_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

#[tauri::command]
fn load_and_verify_tickets() -> VerifiedIntakeReport {
    let store: IntakeStore = fs::read_to_string(intake_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let mut tamper_detected = false;
    let mut tamper_message = None;

    // Verify cryptographic hash chain across all shareholder tickets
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

    // Re-sign the ticket hash chain cleanly after developer triage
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
    fs::read_to_string(TASKS_FILE)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<ProjectTask>>(&s).ok())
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
            .ok_or_else(|| "Reviewer name (min 2 chars) is required to promote a shareholder ticket.".to_string())?;
        let r_role = reviewer_role
            .ok_or_else(|| "Authorized reviewer role is required to promote a shareholder ticket.".to_string())?;

        record_reviewer_signature(
            r_name,
            r_role,
            "PROMOTE_TO_ROADMAP".to_string(),
            ticket_id.clone(),
            Some(format!("Promoted to stage '{}'", stage)),
        )?;
    }

    let mut all_tasks: Vec<ProjectTask> = fs::read_to_string(TASKS_FILE)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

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

    let json = serde_json::to_string_pretty(&all_tasks).map_err(|e| e.to_string())?;
    fs::write(TASKS_FILE, json).map_err(|e| e.to_string())?;

    Ok(task)
}

#[tauri::command]
fn move_project_task(task_id: Uuid, new_stage: String) -> Result<(), String> {
    let mut all_tasks: Vec<ProjectTask> = fs::read_to_string(TASKS_FILE)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .ok_or_else(|| "No tasks file found.".to_string())?;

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

    let json = serde_json::to_string_pretty(&all_tasks).map_err(|e| e.to_string())?;
    fs::write(TASKS_FILE, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn export_project_roadmap_md(project_id: Uuid) -> Result<String, String> {
    let projects: Vec<ProjectConfig> = fs::read_to_string(projects_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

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

    // 2. Audit Project Configuration Chain (projects.json)
    let projects: Vec<ProjectConfig> = fs::read_to_string(projects_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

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

    // 3. Audit Role-Based Reviewer Signature Ledger (review_ledger.json)
    let reviews: Vec<ReviewerSignature> = fs::read_to_string(REVIEW_LEDGER_FILE)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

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
                // Tailscale / CGNAT VPN range: 100.64.0.0/10 (100.64.x.x - 100.127.x.x)
                if octets[0] == 100 && (64..=127).contains(&octets[1]) {
                    vpn_ip = Some(v4.to_string());
                } else if v4.is_private() && lan_ip.is_none() {
                    lan_ip = Some(v4.to_string());
                }
            }
        }
    }

    let host = vpn_ip
        .or(lan_ip)
        .unwrap_or_else(|| "127.0.0.1".to_string());
    format!("http://{host}:8443")
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(PortalState {
            child: Mutex::new(None),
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
            start_portal,
            stop_portal,
            portal_status,
            get_portal_url,
            inspect_audit_chain

        ])
        .run(tauri::generate_context!())
        .expect("error while running Project Forge desktop application");
}


