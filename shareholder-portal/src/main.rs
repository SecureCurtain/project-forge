use axum::{
    extract::{ConnectInfo, Path, State},
    http::{Request, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use shared_core::{
    integrity::compute_chained_hash,
    models::{ShareholderTicket, TicketQuery, TicketStatus},
};
use std::{
    fs,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::{Arc, Mutex},
};
use uuid::Uuid;

const LOGO_PNG: &[u8] = include_bytes!("../securecurtain-icon.png");

async fn logo_handler() -> (
    [(axum::http::header::HeaderName, &'static str); 1],
    &'static [u8],
) {
    ([(axum::http::header::CONTENT_TYPE, "image/png")], LOGO_PNG)
}

const HMAC_SECRET_KEY: &[u8] = b"PROJECT_FORGE_LOCAL_TAMPER_GUARD_KEY_V1";
const INTAKE_FILE: &str = "intake_queue.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct IntakeStore {
    tickets: Vec<ShareholderTicket>,
    queries: Vec<TicketQuery>,
}

struct AppState {
    store: Mutex<IntakeStore>,
    storage_path: PathBuf,
}

#[derive(Deserialize)]
struct NewTicketRequest {
    submitter_name: String,
    submitter_role: String,
    title: String,
    description: String,
}

#[derive(Deserialize)]
struct NewQueryRequest {
    inquirer_name: String,
    question: String,
}

#[derive(Serialize)]
struct PublicTicketView {
    ticket_id: String,
    title: String,
    description: String,
    status: TicketStatus,
    developer_public_note: Option<String>,
    submitted_at: String,
    queries: Vec<PublicQueryView>,
}

#[derive(Serialize)]
struct PublicQueryView {
    inquirer_name: String,
    question: String,
    developer_reply: Option<String>,
    submitted_at: String,
}

/// Blocks any request that does not originate from Localhost, RFC-1918 LAN, or CGNAT VPN (Tailscale/WireGuard)
async fn lan_vpn_subnet_guard(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    if !is_allowed_private_ip(addr.ip()) {
        eprintln!("BLOCKED unauthorized non-LAN/VPN IP: {}", addr.ip());
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(next.run(req).await)
}

fn is_allowed_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ipv4) => {
            let octets = ipv4.octets();
            ipv4.is_loopback()
                || octets[0] == 10
                || (octets[0] == 172 && (16..=31).contains(&octets[1]))
                || (octets[0] == 192 && octets[1] == 168)
                || (octets[0] == 100 && (64..=127).contains(&octets[1])) // Tailscale / WireGuard CGNAT
        }
        IpAddr::V6(ipv6) => ipv6.is_loopback() || ipv6.is_unique_local(),
    }
}

fn load_or_init_store(path: &PathBuf) -> IntakeStore {
    if let Ok(data) = fs::read_to_string(path) {
        if let Ok(parsed) = serde_json::from_str::<IntakeStore>(&data) {
            return parsed;
        }
    }
    IntakeStore::default()
}

fn save_store(path: &PathBuf, store: &IntakeStore) -> Result<(), String> {
    let json = serde_json::to_string_pretty(store)
        .map_err(|e| format!("Failed to serialize intake store: {}", e))?;
    fs::write(path, json).map_err(|e| format!("Failed to write intake store: {}", e))
}

async fn serve_portal_ui() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn submit_ticket(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<NewTicketRequest>,
) -> impl IntoResponse {
    if payload.title.trim().is_empty() || payload.description.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Title and description are required." })),
        );
    }

    let mut store = state.store.lock().unwrap();
    let prev_hash = store
        .tickets
        .last()
        .map(|t| t.record_hash.clone())
        .unwrap_or_else(|| "GENESIS_TICKET_CHAIN".to_string());

    let short_id = Uuid::new_v4().to_string()[..6].to_uppercase();
    let ticket_id = format!("TCK-{}", short_id);

    let mut ticket = ShareholderTicket {
        ticket_id: ticket_id.clone(),
        submitter_name: payload.submitter_name.trim().to_string(),
        submitter_role: payload.submitter_role.trim().to_string(),
        title: payload.title.trim().to_string(),
        description: payload.description.trim().to_string(),
        target_project_id: None,
        status: TicketStatus::PendingReview,
        developer_public_note: None,
        submitted_at: Utc::now(),
        prev_hash: prev_hash.clone(),
        record_hash: String::new(),
    };

    match compute_chained_hash(&prev_hash, &ticket, HMAC_SECRET_KEY) {
        Ok(hash) => ticket.record_hash = hash,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            );
        }
    }

    store.tickets.push(ticket);
    if let Err(e) = save_store(&state.storage_path, &store) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        );
    }

    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "message": "Ticket submitted to isolated intake queue.",
            "ticket_id": ticket_id
        })),
    )
}

async fn lookup_ticket(
    State(state): State<Arc<AppState>>,
    Path(ticket_id): Path<String>,
) -> impl IntoResponse {
    let normalized_id = ticket_id.trim().to_uppercase();
    let store = state.store.lock().unwrap();

    let Some(ticket) = store.tickets.iter().find(|t| t.ticket_id == normalized_id) else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Ticket ID not found." })),
        );
    };

    let related_queries: Vec<PublicQueryView> = store
        .queries
        .iter()
        .filter(|q| q.ticket_id == normalized_id)
        .map(|q| PublicQueryView {
            inquirer_name: q.inquirer_name.clone(),
            question: q.question.clone(),
            developer_reply: q.developer_reply.clone(),
            submitted_at: q.submitted_at.to_rfc3339(),
        })
        .collect();

    let view = PublicTicketView {
        ticket_id: ticket.ticket_id.clone(),
        title: ticket.title.clone(),
        description: ticket.description.clone(),
        status: ticket.status.clone(),
        developer_public_note: ticket.developer_public_note.clone(),
        submitted_at: ticket.submitted_at.to_rfc3339(),
        queries: related_queries,
    };

    (StatusCode::OK, Json(serde_json::json!(view)))
}

async fn submit_ticket_query(
    State(state): State<Arc<AppState>>,
    Path(ticket_id): Path<String>,
    Json(payload): Json<NewQueryRequest>,
) -> impl IntoResponse {
    let normalized_id = ticket_id.trim().to_uppercase();
    if payload.question.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Query question cannot be empty." })),
        );
    }

    let mut store = state.store.lock().unwrap();
    if !store.tickets.iter().any(|t| t.ticket_id == normalized_id) {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Cannot attach query: Ticket ID not found." })),
        );
    }

    let prev_hash = store
        .queries
        .last()
        .map(|q| q.record_hash.clone())
        .unwrap_or_else(|| "GENESIS_QUERY_CHAIN".to_string());

    let mut query = TicketQuery {
        query_id: Uuid::new_v4(),
        ticket_id: normalized_id,
        inquirer_name: payload.inquirer_name.trim().to_string(),
        question: payload.question.trim().to_string(),
        developer_reply: None,
        submitted_at: Utc::now(),
        prev_hash: prev_hash.clone(),
        record_hash: String::new(),
    };

    match compute_chained_hash(&prev_hash, &query, HMAC_SECRET_KEY) {
        Ok(hash) => query.record_hash = hash,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            );
        }
    }

    store.queries.push(query);
    if let Err(e) = save_store(&state.storage_path, &store) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        );
    }

    (
        StatusCode::CREATED,
        Json(serde_json::json!({ "message": "Follow-up query appended to ticket." })),
    )
}

#[tokio::main]
async fn main() {
    let storage_path = PathBuf::from(INTAKE_FILE);
    let initial_store = load_or_init_store(&storage_path);

    let state = Arc::new(AppState {
        store: Mutex::new(initial_store),
        storage_path,
    });

    let app = Router::new()
        .route("/", get(serve_portal_ui))
        .route("/logo.png", axum::routing::get(logo_handler))
        .route("/favicon.ico", axum::routing::get(logo_handler))
        .route("/api/tickets", post(submit_ticket))
        .route("/api/tickets/:id", get(lookup_ticket))
        .route("/api/tickets/:id/queries", post(submit_ticket_query))
        .layer(middleware::from_fn(lan_vpn_subnet_guard))
        .with_state(state);

    let bind_addr = SocketAddr::from(([0, 0, 0, 0], 8443));
    println!("Shareholder Portal listening on http://{} (LAN & VPN Subnets Only)", bind_addr);

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], 8443));
    let cert_path = std::path::Path::new("portal_cert.pem");
    let key_path = std::path::Path::new("portal_key.pem");

    if cert_path.exists() && key_path.exists() {
        let config = axum_server::tls_rustls::RustlsConfig::from_pem_file(cert_path, key_path)
            .await
            .expect("Failed to load portal_cert.pem / portal_key.pem");
        println!("Shareholder Portal listening on https://{addr} (TLS Enabled)");
        axum_server::bind_rustls(addr, config)
            .serve(app.into_make_service_with_connect_info::<std::net::SocketAddr>())
            .await
            .unwrap();
    } else {
        println!("Shareholder Portal listening on http://{addr} (Generate TLS cert in desktop app for HTTPS)");
        let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap();
    }
}
