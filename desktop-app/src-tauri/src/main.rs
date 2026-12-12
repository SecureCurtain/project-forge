#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chrono::Utc;
use serde::{Deserialize, Serialize};
use shared_core::{
    frameworks::{get_framework_registry, validate_framework_composition},
    integrity::{compute_chained_hash, verify_chained_hash},
    models::{
        AttachedAddon, FrameworkSubtype, ProjectConfig, ShareholderTicket, TicketQuery,
        TicketStatus,
    },
};
use std::{fs, path::PathBuf};
use uuid::Uuid;

const HMAC_SECRET_KEY: &[u8] = b"PROJECT_FORGE_LOCAL_TAMPER_GUARD_KEY_V1";
const INTAKE_FILE: &str = "intake_queue.json";
const PROJECTS_FILE: &str = "projects.json";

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
) -> Result<(), String> {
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
    if let Some(note) = public_note {
        if !note.trim().is_empty() {
            target.developer_public_note = Some(note.trim().to_string());
        }
    }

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
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            fetch_frameworks,
            compose_project,
            list_projects,
            load_and_verify_tickets,
            triage_ticket
        ])
        .run(tauri::generate_context!())
        .expect("error while running Project Forge desktop application");
}
