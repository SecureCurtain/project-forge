use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum MainFrameworkCategory {
    WaterfallAndSequential,
    AgileAndIterative,
    ScaledAgileAndEnterprise,
    LeanAndContinuousFlow,
    HybridFrameworks,
    MatrixAndOrganizational,
    ProductAndDesignStandards,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum CompositionRule {
    /// Cannot remove core events/roles, but allows attaching Piecemeal Add-ons (e.g., Scrum, LeSS, Shape Up)
    AtomicCombinable,
    /// Can be broken apart and injected piecemeal into other frameworks (e.g., XP, Kanban, Lean, DA)
    PiecemealAddon,
    /// Body of knowledge meant to be customized and blended (e.g., PMBOK, PRINCE2, SAFe, Crystal)
    TailorableHybrid,
    /// Strict phase-gate sequence; only combines via macro-wrappers (e.g., Pure Waterfall, V-Model)
    SequentialLocked,
    /// Organizational authority layer that wraps around an execution framework (e.g., Weak/Balanced/Strong Matrix)
    OrthogonalMatrixWrapper,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkSubtype {
    pub id: String,
    pub category: MainFrameworkCategory,
    pub name: String,
    pub curator: String,
    pub composition_rule: CompositionRule,
    pub rule_explanation: String,
    pub locked_core_elements: Vec<String>,
    pub optional_modules: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub owner_username: String,
    pub primary_framework_id: String,
    pub matrix_wrapper_id: Option<String>,
    pub attached_addons: Vec<AttachedAddon>,
    pub created_at: DateTime<Utc>,
    pub record_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachedAddon {
    pub source_framework_id: String,
    pub selected_modules: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TicketStatus {
    PendingReview,
    UnderEvaluation,
    ApprovedForBacklog,
    PromotedToRoadmap,
    Declined,
}

/// Submitted via the isolated LAN/VPN Shareholder Portal (Append-only)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareholderTicket {
    pub ticket_id: String, // e.g., "TCK-8A4F12"
    pub submitter_name: String,
    pub submitter_role: String,
    pub title: String,
    pub description: String,
    pub target_project_id: Option<Uuid>,
    pub status: TicketStatus,
    pub developer_public_note: Option<String>,
    pub submitted_at: DateTime<Utc>,
    pub prev_hash: String,
    pub record_hash: String,
}

/// Follow-up inquiry submitted by a shareholder referencing an existing Ticket ID
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketQuery {
    pub query_id: Uuid,
    pub ticket_id: String,
    pub inquirer_name: String,
    pub question: String,
    pub developer_reply: Option<String>,
    pub submitted_at: DateTime<Utc>,
    pub prev_hash: String,
    pub record_hash: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaskPriority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectTask {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub description: String,
    /// Dynamically maps to the active framework's columns/gates
    pub stage: String,
    pub priority: TaskPriority,
    /// Optional functional department owner when a Matrix wrapper is active
    pub functional_owner: Option<String>,
    /// Links back to a shareholder ticket ID if promoted from the LAN/VPN triage queue
    pub source_ticket_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub record_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReviewerRole {
    LeadArchitect,
    ProjectManager,
    SecurityOfficer,
    ProductOwner,
}

impl ReviewerRole {
    pub fn as_label(&self) -> &'static str {
        match self {
            ReviewerRole::LeadArchitect => "Lead Architect",
            ReviewerRole::ProjectManager => "Project Manager",
            ReviewerRole::SecurityOfficer => "Security Officer",
            ReviewerRole::ProductOwner => "Product Owner",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewerSignature {
    pub signature_id: Uuid,
    pub reviewer_name: String,
    pub reviewer_role: ReviewerRole,
    pub action: String,          // e.g., "TRIAGE:ApprovedForBacklog" or "PROMOTE_TO_BOARD"
    pub target_record_id: String, // e.g., "TCK-8A4F12"
    pub notes: Option<String>,
    pub signed_at: DateTime<Utc>,
    pub prev_hash: String,
    pub record_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AccessRole {
    Viewer,
    Editor,
    Administrator,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecurityClearance {
    Unclassified,
    Confidential,
    Secret,
    TopSecret,
    SCI,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum MembershipTier {
    Core,
    Extended,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GlobalPreferences {
    pub time_zone: String,
    pub working_hours: String,
    pub preferred_language: String,
    pub accessibility_needs: String,
    pub bandwidth_mode: String,
    pub communication_style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamMember {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub name: String,
    pub email: String,
    pub access_role: AccessRole,
    pub position: String,
    pub membership_tier: MembershipTier,
    pub availability: String,
    pub subteam: String,
    pub responsibilities: String,
    pub preferred_contact: String,
    pub manager: String,
    pub organization: String,
    pub global_prefs: GlobalPreferences,
    pub background_screened: bool,
    pub clearance_level: SecurityClearance,
    pub active_access: bool,
    pub invite_token: Option<String>,
    pub totp_secret_b32: Option<String>,
    pub totp_enrolled: bool,
    pub created_at: DateTime<Utc>,
    pub record_hash: String,
}
