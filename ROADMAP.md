# Project Roadmap

## Vision
Build a cross-platform (**Windows, Linux, macOS**), tamper-resistant project development application featuring a **local desktop workstation** and a **strictly isolated LAN/VPN web portal** for shareholders. The system supports **all project management methodologies**—from **Waterfall** and **Agile** through **Matrix** structures—while enforcing cryptographic integrity and strict privilege boundaries.

---

## Tech Stack (Cross-Platform & Tamper-Resistant)
* **Desktop Client:** **Tauri v2 (Rust backend + HTML/CSS/JS frontend)** — Compiles to native binaries on Windows, Linux, and macOS with a tiny footprint, managed sidecar execution, and strong memory safety.
* **Shareholder LAN/VPN Web Portal:** **Rust (Axum)** running as an isolated, sandboxed local/sidecar process restricted to private LAN and CGNAT VPN subnets.
* **Storage & Tamper Protection:** **JSON / Encrypted Vault at Rest** paired with **HMAC-SHA256 cryptographic hash-chaining** and **Role-Based Reviewer Signatures** on all audit logs, tickets, tasks, and project state records.

---

## Phase 1: Cross-Platform Architecture & Tamper-Proof Core (v0.1.0 – v0.2.0)
**Goal:** Establish a unified Windows/Linux/macOS build pipeline, tamper-evident storage, and strict isolation between the desktop app and LAN/VPN web server.
- [x] Initialize cross-platform repository separating `desktop-app/` (Tauri/Rust), `shareholder-portal/` (isolated Rust web server), and `shared-core/`
- [x] Enforce strict privilege boundaries between components:
  - Desktop app holds full Read/Write authority over project configurations and roadmaps.
  - Shareholder web portal operates through an **append-only intake queue** (`intake_queue.json`) with zero write/modify privileges to internal project states.
- [x] Implement **Cryptographic Tamper-Detection (Hash Chaining + HMAC-SHA256 signatures)** on records and audit trails (`integrity.rs`) so external file modification invalidates the chain and triggers an alert
- [x] Bind and restrict the Shareholder Portal strictly to private LAN (`192.168.0.0/16`, `10.0.0.0/8`, `172.16.0.0/12`) and VPN (`100.64.0.0/10` WireGuard/Tailscale) subnet ranges
- [x] Set up cross-platform automated GitHub Actions CI/CD workflows (`auto-tag.yml` & `release.yml`) for Windows, Linux, and macOS

## Phase 2: Universal Methodology & Framework Engine (v0.2.0 – v0.4.0)
**Goal:** Build the comprehensive cascading **Main Framework -> Subtype** registry covering traditional, agile, hybrid, and matrix organizational frameworks.
- [x] Create a read-only default **Framework & Methodology Registry** (`frameworks.rs`) enforcing creator composition rules (`AtomicCombinable`, `PiecemealAddon`, `TailorableHybrid`, `SequentialLocked`, `OrthogonalMatrixWrapper`) across cascading categories:
  1. **Waterfall & Sequential** -> *Pure Waterfall, V-Model (Verification & Validation), Spiral Model, Stage-Gate / Phase-Gate, Critical Path Method (CPM)*
  2. **Agile & Iterative** -> *Scrum, Kanban, Scrumban, Extreme Programming (XP), Crystal, Feature-Driven Development (FDD), Dynamic Systems Development Method (DSDM)*
  3. **Scaled Agile & Enterprise** -> *SAFe (Scaled Agile Framework), LeSS (Large-Scale Scrum), Nexus, Disciplined Agile (DA), Spotify Squad Model*
  4. **Lean & Continuous Flow** -> *Lean Software Development, Six Sigma (DMAIC / DMADV), Theory of Constraints (TOC), DevOps / Continuous Delivery*
  5. **Hybrid & Governance Frameworks** -> *PRINCE2, PMBOK / Traditional PMI, Water-Scrum-Fall, Agile-Stage-Gate, Bimodal IT*
  6. **Matrix & Organizational Wrappers** -> *Functional Matrix, Weak Matrix, Balanced Matrix, Strong Matrix, Projectized Matrix, Cross-Functional Pod Matrix*
  7. **Product & Design Standards** -> *Shape Up (Basecamp), Design Thinking, Dual-Track Agile*
- [x] Build cascading **Main Framework -> Subtype** dropdowns and Piecemeal Add-on selectors in the Tauri desktop GUI
- [x] Dynamically adapt project board stages, columns, and terminology based on the chosen methodology and Matrix wrapper
- [x] Implement live `ROADMAP.md` generation and workspace export

## Phase 3: Sandboxed LAN/VPN Shareholder Portal, Sidecar & Governance Ledger (v0.5.0 – v0.9.0)
**Goal:** Deploy the locked-down browser GUI for local network and VPN shareholders, bundle it as a managed sidecar, and enforce signed governance auditing.
- [x] Build a minimalist, static-asset **Shareholder Web GUI** (`shareholder-portal/static/index.html`) branded with the SecureCurtain emblem and zero access to internal routes or admin controls
- [x] Implement **New Idea / Backlog Submission** workflow generating a unique, signed public Ticket ID (`TCK-XXXXXX`)
- [x] Implement **Existing Ticket Query** workflow allowing shareholders to look up a Ticket ID, view sanitized public status, and append follow-up inquiries
- [x] Bundle `shareholder-portal` as a **Tauri v2 managed sidecar** with an in-app **Start / Stop Portal (:8443)** toggle and one-click **Copy LAN/VPN Portal URL** button
- [x] Build the **Developer Triage Queue** in the desktop app to inspect, reply to, archive, or promote incoming shareholder tickets into active framework tasks
- [x] Build the interactive **Cryptographic Tamper-Audit Ledger (HMAC-SHA256)** inspecting Tickets, Projects, and Reviewer Signatures block-by-block
- [x] Enforce **Role-Based Reviewer Signatures** (`Lead Architect`, `Project Manager`, `Security Officer`, `Product Owner`) recorded in an immutable `review_ledger.json` chain on every triage and board promotion

## Phase 4: Encrypted Vault, VPN Hardening & v1.0.0 Release (v1.0.0)
**Goal:** Finalize encryption at rest, remote VPN/TLS security, operator documentation, and signed native installers across all three major operating systems.

- [X] Implement **Encrypted Vault Storage at Rest** (AES-256-GCM / ChaCha20-Poly1305 or SQLCipher) for `projects.json`, `project_tasks.json`, and `review_ledger.json`

- [X] Add local TLS/HTTPS certificate generation for encrypted browser connections over LAN and VPN (WireGuard, Tailscale, OpenVPN)

- [X] Provide built-in **LAN/VPN Network Inspector** verifying that the shareholder portal is never accidentally exposed to a public WAN IP

- [X] Implement tamper-evident encrypted workspace backups (`.zip` with SHA-256 manifest)

- [X] Write **`ADMIN_AND_USER_MANUAL.md`** covering installation, Tailscale/LAN setup, and governance workflows

- [x] Build native cross-platform packages for **Windows (`.msi`/`.exe`)**, **Linux (`.AppImage`/`.deb`/`.rpm`/Arch `.pkg.tar.zst`)**, and **macOS Universal (`.dmg`)** via GitHub Actions

---

## Phase 5: Authentication, Workspace Navigation & Access Control (v1.1.0)
**Goal:** Introduce workstation authentication, multi-page workspace navigation, and granular team member onboarding/revocation.

- [ ] **Workstation Login & Navigation Hub:**
  - Build a Login Page with default credentials (`User = Admin` / `Password = Admin`) and mandatory/guided password change on first login

- [ ] **Simple & Intuitive Progressive-Disclosure GUI ("Guided Mode" vs. "Full PM Mode"):**
  - **One-Click Complexity Toggle:** Provide a clean **Guided / Simple Mode** for casual users and new team members (showing only active tasks, status updates, and essential actions) alongside **Full Enterprise PM Mode** (unlocking advanced governance, matrices, and audit controls) so users are never overwhelmed
  - **Contextual Tooltips & Guided Workflows:** Embed plain-language explanations and step-by-step wizards across every screen so new users can navigate methodologies without formal PM training

- [ ] **Automated Ticket Routing & System Trend Analytics:**
  - **Rule-Based Ticket Auto-Routing:** Automatically route incoming `TCK-XXXXXX` shareholder/help-desk tickets to the appropriate subteam or functional owner based on category, priority, or project tag while keeping the submitter updated throughout resolution
  - **Ticket Performance & Post-Change Trend Reports:** Generate visual reports tracking ticket volume, resolution speed, recurring bottlenecks, and pre/post-upgrade issue reduction rates

  - Route authenticated users to a central **Main Navigation Hub** with link buttons to all workspace modules (Project Setup, Active Board, Governance & Audit, Team Directory, Org Chart, RAM, Whiteboard, Business Case)
  - Display an active project quick-switch bar on the Main Hub once a project is configured to jump directly into editing specific project modules
 
 - [ ] **Four-Pillar Project Charter Builder & Cryptographic Sponsor Sign-Off:**
  - **1. General Project Information Header:** Capture **Project Name**, concise **Description** (propagating automatically to dashboards and reports), **Version Number & Revision Date**, **Project Manager**, and **Project Sponsor**
  - **2. Project Vision Section:** Define clear, observable **Objectives**, **Purpose** (business case & strategic alignment), **Preliminary Scope** (*In-Scope* vs. *Out-of-Scope* boundaries), **Success Criteria** (time, cost, scope, quality, or relationship/impact metrics), and **Expected Benefits**
  - **3. Organization Overview Section:** Link **Key Stakeholders**, **Customers & End-Users** (internal/external groups and demographics), **Project Roles** (PM, Sponsor, Steering Committee, Project Board), **Team Members & Responsibilities**, and a live snapshot of the **Project Organization Chart**
  - **4. Implementation Overview Section:** Summarize **Timeline & Critical Milestones** (auto-synced with the Milestone Chart), **Resource Requirements** (labor, equipment, materials, capital), **High-Impact / High-Probability Risks** (linking to the full Risk Register), distinct **Assumptions** (assumed true) vs. **Constraints** (known truths/limits), and **High-Level Anticipated Budget**
  - **Collaborative Draft Review & Sponsor Sign-Off:** Support team collaboration on concise three-sentence-max charter sections followed by formal cryptographic sign-off from the **Project Sponsor** (via your HMAC-SHA256 Role-Based Signature engine) to lock the charter as the immutable source of truth

- [ ] **Living Project Scope Statement Module (Preliminary -> Detailed Scope Baseline):**
  - **One-Click Charter Inheritance & Maturity Progression:** Auto-seed a **Preliminary Scope Statement** directly from the signed Project Charter's *Project Vision*, *Preliminary Scope*, *Success Criteria*, and *Assumptions/Constraints*, then iteratively mature it into the **Detailed Scope Statement** during planning with revision history tagged by preparer **Name, Role, and Date**
  - **Six-Section Structured Scope Template:**
    - **Living Project Scope Description:** Expanded intent and operational execution summary

- [ ] **Post-Setup Project Definition & Bulk Ticket Backlog Seeder:**
  - **Immediate Post-Setup Project Definition Wizard:** Launches automatically right after initial framework selection to capture the project's core description, preliminary deliverables, and scope boundaries before entering the main workspace
  - **Batch Founding Ticket Generator (`TCK-XXXXXX`):** High-speed internal intake mode allowing the PM or Product Owner to enter multi-line founding requirements or import a `.csv` / `.xlsx` backlog list—batch-minting cryptographically signed `TCK-XXXXXX` tickets directly into the hash-chained ledger with `ApprovedForBacklog` status so every day-one deliverable has full audit provenance and flows straight into the **Backlog Refinement Studio**
  - **Project Acceptance Criteria:** Granular, measurable pass/fail outcomes expanding on high-level charter success criteria
  - **Project Deliverables (In Scope):** Explicit list of required deliverables (enforcing the rule that anything unlisted is excluded) that automatically feed WBS/board task creation
  - **Project Exclusions (Out of Scope):** Targeted scope-creep boundary log highlighting adjacent systems and historically contested processes
  - **Dynamic Assumptions & Constraints Tracker:** Living log allowing items to promote/demote cleanly between **Assumptions** and **Constraints** as assumptions are proven true (becoming constraints) or unproven constraints are reclassified

- [ ] **Team Member Directory & Onboarding System:**
  - Build a Team Member management module starting with **Name** and **Email Address** (used as username)
  - Capture full member profile metadata: **Position**, **Core/Extended status**, **Availability**, **Subteam or Grouping**, **Project Responsibilities**, **Preferred Contact Methods**, **Manager**, and **Organization**
  - Add a **Send Secure Onboarding Invite** button generating a secure setup link so team members can configure their `desktop-app` viewer, set their password, and enroll **2FA via an authenticator app (TOTP)**

- [ ] **Instant Access Revocation Slider:**
  - Add an active/disabled **Access Slider Toggle** next to each team member to immediately revoke workspace and portal access when their role on the project ends
  - **Global Distribution, Accessibility & Tech-Constraint Preferences:** Capture each member's **Home Time Zone & Working Hours**, **Preferred Language & Captioning/Interpreter Needs**, **Bandwidth/Hardware Mode** (e.g., audio-only/low-bandwidth mode or storm/power-outage async fallback), and **Communication Style Preferences** (e.g., written async vs. live discussion or private 1-on-1 issue escalation)

- [ ] **Least-Privilege RBAC, MFA & Personnel Security Clearance Engine (*Sections 5.2.6 & 5.2.7*):**
  - **Three-Tier Least-Privilege Role Matrix (*Viewer, Editor, Administrator*):** Enforce granular role-based access control across all workspace modules—restricting **Viewers** (e.g., external stakeholders) to read-only dashboards/models, **Editors** (core team members) to editing tasks/diagrams/groups, and **Administrators** (PM + designated proxies) to user management, organization settings, and key rotation
  - **Multi-Factor Authentication (MFA) & Directory/LDAP Sync:** Require at least two authentication factors across *Something You Know* (password/PIN), *Something You Have* (TOTP authenticator app, smart card, or YubiKey hardware token), and *Something You Are* (OS biometrics), with optional corporate **LDAP / SSO** directory binding
  - **Background Screening & Security Clearance Level Gating:** Record pre-project **Background Screening** completion and organizational/national security **Clearance Levels** (*Public/Unclassified*, *Confidential*, *Secret*, *Top Secret*, and *Sensitive Compartmented Information [SCI]*) on each Team Member profile—automatically blocking assignment or file access on clearance-mandated projects unless the member holds the required clearance level
  - **Operational & Physical Security Policy Checklist:** Track project-level **Removable Media (USB)** restrictions, **Mobile Device Management (MDM)** enrollment for remote devices, and **Facility/Server-Cabinet Access** sign-offs

- [ ] **Hybrid On-Premises Server & Client Deployment Architecture:**
  - **Headless On-Premises Forge Server Mode:** Package a unified server daemon (`systemd` unit for Linux/Arch and Windows Service wrapper) hosting the central encrypted project vault, team workspace API, and isolated Shareholder Intake Portal on a single LAN/VPN server node
  - **Desktop Workstation Server-Connect & Offline Sync Mode:** Allow `desktop-app` clients to connect directly to a central on-premises Forge Server URL over LAN or Tailscale VPN (eliminating per-machine data silos and single-device lock-in) while retaining local offline caching for travel or storm outages
  - **Tauri Built-In Auto-Updater & TCO Deployment Guide:** Enable signed self-updates for desktop clients from the on-premises server and document **CapEx vs. OpEx / Total Cost of Ownership (TCO)** sizing in `ADMIN_AND_USER_MANUAL.md`

-----

## Phase 6: Visual Authority Mapping — Org Charts & Responsibility Assignment Matrix (v1.2.0)
**Goal:** Clarify reporting lines, dual-matrix authority, and task-level accountability across all project roles.

- [ ] **Interactive Project Organizational Chart:**
  - Render a visual, color-coded organizational chart displaying project interfaces and authority distribution across:
    - **Sponsor(s)**
    - **Steering Committee / Advisory Group**
    - **Project Manager** (top of the main execution chart)
    - **Logical Groupings** (by phase/subgroup for large projects or functional expertise for smaller teams, color-coded for Internal vs. External and Core vs. Extended members)
  - Support **Solid Lines** (direct reporting) and **Dotted Lines** (indirect/matrix management) across **Projectized**, **Non-Projectized**, **Weak Matrix**, and **Strong Matrix** structures

- [ ] **Responsibility Assignment Matrix (RAM / RACI Grid):**
  - Build an interactive matrix mapping **Activities / WBS Elements / PBIs** (with reference numbers and descriptions) as rows against **Team Members & Stakeholders** (with name and title/function) as columns
  - Support **R** (*Responsible*), **A** (*Accountable* — enforcing a single accountable owner rule per activity for clear sign-off authority), **C** (*Consulted* SME/QA), and **I** (*Informed*) badges with optional color-coding and grouping

- [ ] **Stakeholder Engagement & Register Module:**
  - **Stakeholder Identification & Mind Map:** Capture individual stakeholders and stakeholder groups (with designated point-of-contact representatives) categorized by relationship (contributing resources, contributing work, impacted workflow, or enthusiastic supporter)
  - **Interactive Power/Impact Grid:** Plot stakeholders across four priority quadrants—**High Power / High Impact** (*Manage Closely*), **High Power / Low Impact** (*Keep Satisfied*), **Low Power / High Impact** (*Keep Informed*), and **Low Power / Low Impact** (*Monitor*)—with dynamic reclassification as project phases evolve
  - **Stakeholder Register & Engagement Plan:** Maintain a structured table tracking **Stakeholder**, **Point of Contact**, **Power & Influence levels**, **Project Phase**, **Engagement Needs**, **Engagement Approach**, **Communication Methods**, and **Engagement Frequency** (*Very Frequent*, *Frequent*, *Less Frequent*, *Rarely*)
  - **Automated Portal-to-Register Sync:** Automatically detect repeat submitters and inquirers from verified `intake_queue.json` tickets and follow-up queries to pre-populate **Stakeholder**, **Point of Contact**, **Engagement Needs**, **Methods** (*LAN/VPN Portal*), and suggested **Engagement Frequency** without exposing the register to the web portal

- [ ] **Synchronized Three-Tier Timeline & Scheduling Suite (Interactive Zoom Views):**
  - **Tier 1 — Executive Project Roadmap View (High-Level):** Quarterly/release-level visual summary cards displaying major feature rollouts and go-live targets for executive briefings and press-release-style overviews
  - **Tier 2 — Interactive Milestone Chart (Mid-Level Checkpoints):** Horizontal left-to-right timeline plotting critical project checkpoints, deadlines, JAD/design sessions, code locks, and phase reviews for project charters and stakeholder presentations
  - **Tier 3 — Detailed Gantt Chart (Task & Dependency Execution):** Interactive task-by-time bar grid displaying activity durations, start/end dates, and directional dependency arrows between tasks across planning, execution, and closing phases
  - **Automated Critical Path, Bottleneck & Resource Allocation Engine:** Automatically highlight the project's **Critical Path** (zero-slack tasks), flag schedule **Bottlenecks** and dependency conflicts, and display team member **Resource Allocation** workloads across Gantt tasks
  - **Live Cross-Chart Synchronization:** Connect all three views to a single unified schedule data store so dragging a task bar or updating a dependency in the **Gantt Chart** automatically recalculates dates on the **Milestone Chart** and rolls up progress into the **Executive Roadmap** (and clicking any milestone filters its underlying Gantt tasks)

- [ ] **Team Life-Cycle & Tuckman Stage Tracker (*Forming -> Storming -> Norming -> Performing -> Adjourning*):**
  - **Interactive Five-Stage Cohesion Indicator:** Track the project team's current maturity stage across **Forming**, **Storming**, **Norming**, **Performing**, and **Adjourning**, paired with stage-specific PM leadership playbooks (e.g., *Ground Rules & Purpose* in Forming; *Role Clarity & Early Conflict Mediation* in Storming; *Low-Interference Observation* in Norming; *Autonomy & Recognition* in Performing; *Closure & Accomplishment Awards* in Adjourning)
  - **Regression & Disruption Early-Warning Alerts:** Automatically flag potential regressions back into the **Storming** stage whenever the **Team Member Directory** adds/removes core members or the **Backlog Refinement Studio** undergoes major priority churn during *Norming* or *Performing*
  - **Adjourning & Project Closure Recognition Workflow:** Guided offboarding checklist linking team accomplishment summaries and recognition certificates with the Phase 5 **Access Revocation Sliders** and **Lessons Learned Vault** when a project formally adjourns

-----

## Phase 7: Collaborative Whiteboard, Non-Repudiation Docs & Team Chat (v1.3.0)
**Goal:** Enable real-time team planning, communications, and tamper-evident documentation tied to verified member IDs.
- [ ] **Project Planning Whiteboard & Non-Repudiation Documentation System:** 

- [ ] Shared planning canvas and structured documentation workspace accessible to all active team members

- [ ] Automatically log and timestamp every addition or edit tagged with the contributing Team Member ID and cryptographic signature for full non-repudiation

- [ ] **Informative Meeting Templates & Whiteboard-Linked Stand-Up Mode:**
  - **15-Minute Daily Stand-Up Mode (Linked to Whiteboard & Kanban Board):** Strict 15-minute timeboxed stand-up view (supporting in-person or videoconference sessions) that pins the live **Kanban/Stage Board** and **Collaborative Whiteboard** side-by-side so team members can review **WIP**, priorities, blockers, resolve quick `< 2-minute` issues on the spot, and spin off deeper brainstorming threads onto the Whiteboard without dragging out the stand-up
  - **Product Demonstration & Sprint Review Workspace:** Interactive demo template linking live feature walkthroughs, videos, or Phase 8 slide decks with a real-time stakeholder Q&A and backlog-adjustment log (enabling the **Product Owner** to promote stakeholder feedback directly into prioritized backlog items)
  - **Audience-Calibrated Project Status Dashboard:** Auto-generated, digestible point-in-time status summary cards (with configurable cadence for frequent internal syncs vs. periodic external customer updates) designed to prevent information overload while highlighting key schedule, budget, and risk deltas

- [ ] **Federated Personal-to-Master Team Calendar & Interactive Meeting Suite:**
  - **Individual Team Member Calendars Coalescing into a Master Team Calendar:** Give every team member a personal calendar (configurable with daily **Work Hours**, **Lunch / Out-of-Office** blocks, personal appointments, and dedicated **Task Focus Blocks**) that automatically rolls up into a unified **Master Availability & Schedule Calendar**—eliminating double-booking across projects
  - **Day spreads out to hourly when clicked and can be scheduled out in 15 minute incraments**
  - **Multi-Project Color-Coding, Reminders & Cross-Organization Sharing:** Assign distinct color tags per project so multi-project staff see commitments at a glance, configure deadline/task reminders, and generate secure external booking/read-only `.ics` / CalDAV links for cross-organization stakeholders
  - **Real-Time Meeting Surveys & Live Voting Polls:** Built-in multiple-choice polling tool (prepared in advance or launched live during meetings) allowing simultaneous silent voting for icebreakers, rapid consensus-building, and binding decisions—with live result charts archived directly into meeting minutes
  - **Print-Ready Workshop & Training Media Exporter:** One-click PDF/printable packet generator producing physical workbooks, calculation sheets, large-format diagramming templates, and workshop handouts for hands-on in-person sessions
  - **Full-Featured Conferencing Controls & Decisive Guardrails:** Integrated screen sharing, in-call file sharing, session recording, automated **Attendance Tracking** (feeding into formal governance minutes), advance **Decision-Maker** flags, and `<= 8` attendee warnings for decisive meetings

  - **Unified Meeting & Milestone Calendar:** Built-in interactive calendar (with `.ics` calendar invite export and automatic conflict checks against team member availability) for scheduling recurring **Daily Stand-Ups**, **Sprint Demos**, **Status Reviews**, **Task-Setting Sessions**, **Steering Committee Meetings**, and **Backlog Refinements**
  - **Decisive Meeting Guardrails & Decision-Maker Prep:** Flag required **Decision-Makers** in advance on calendar invites, warn when attendee counts exceed the optimal `<= 8` interactive group threshold, and highlight explicit **Required Decisions** on the agenda so sessions stay focused
  - **Meeting-Type Action Workflows:**
    - **Task-Setting Mode:** Rapidly assign discrete post-meeting action items with individual owners, due dates, and follow-up plans directly onto the active methodology board
    - **Steering Committee Governance Mode:** Present schedule/budget health to executive stakeholders to record signed funding, priority, and scope-trimming decisions

- [ ] **Distributed Team Overlap Heat-Map & Accessibility/Low-Bandwidth Suite:**
  - **Interactive Global Time-Zone Overlap Grid:** Automatically calculate and color-code hour-by-hour **Overlap Probability** (`0%` to `100%`) across all invited team members' local time zones and working hours (highlighting peak synchronous windows and suggesting split/recorded async updates when teams span continents)
  - **Live Closed Captioning & Multi-Language Transcript Support (`whisper.cpp`):** Real-time closed captions during video conferences plus instant post-meeting written transcripts and recordings so non-native speakers or members needing extra processing time stay fully engaged
  - **Low-Bandwidth & Offline-Resilient Sync Mode:** One-click audio-only / screen-share-light conference mode and local offline queue syncing for team members experiencing slow internet, storm-related outages, or hardware/monitor limits
  - **Anonymous / 1-on-1 Issue Escalation Channel:** Allow team members from risk-averse or indirect organizational cultures to flag blockers privately to the PM or Facilitator when uncomfortable raising issues in large group calls

- [ ] **Interactive Backlog Refinement Studio:**
  - **Ordered Value-Ranked Backlog View:** Dedicated backlog grooming workspace ranking items from lowest to highest priority so top items are thoroughly refined into actionable tasks while lower items remain high-level ideas
  - **Five Core Refinement Operations:** Visual controls to **Estimate** effort/story points, **Insert** newly promoted shareholder ideas, **Re-Prioritize** items via drag-and-drop, **Split Large Items** into smaller granular sub-elements, and **Delete/Archive** obsolete items—with **Product Owner** priority sign-off and team feasibility confirmation

- [ ] **Collaborative Meeting & Workshop Planner (Focus Groups, JAD & Brainstorming):**
  - **Session Sizing, Ground Rules & Breakout Room Orchestrator:** Target the optimal `8–20` participant window for interactive sessions, automatically configure virtual/in-person **Breakout Rooms** for larger groups, and display pinned **Ground Rules** (e.g., 90-minute break timers, no multitasking) and session **Success Criteria**
  - **Customer Focus Group Designer:** Configure structured customer/stakeholder question guides across five moderation styles—**Single-Moderator**, **Dual-Moderator** (facilitator + quality check), **Dueling-Moderator** (opposing viewpoints), **Two-Way** (observer group), and **Respondent-Moderator** (rotating participants)—capturing real-time user reactions directly into requirements
  - **Joint Application Development (JAD) Workshop Mode:** Cross-functional business + IT + customer co-design template (supporting both Waterfall design gates and Agile iterations) with an off-topic "Parking Lot" tabler to prevent technical rabbit holes while accelerating early product alignment
  - **Whiteboard-Integrated Brainstorming Engine:** Interactive, categorized sticky-note brainstorming modes on the **Collaborative Whiteboard** supporting **Rapid Brainstorming** (3–5 ideas under a short timer before senior management speaks), **Reverse Brainstorming** (identifying failure modes to uncover solutions), **Stop-and-Go Brainstorming** (10-minute generate/critique cycles), and **Round-Robin Brainstorming** (equal turn-taking)—with one-click promotion of refined ideas into the **Backlog Refinement Studio**
  - **Communication Security & External NDA Tracking (*Section 4.3.5*):** Automatically re-evaluate Records Management rules whenever the Communication Plan changes, enforce encrypted-only transit (`TLS/HTTPS`), and require a verified **Non-Disclosure Agreement (NDA)** flag on external vendors/contractors in the Stakeholder Register before granting access to *Confidential* or *Critical / Restricted* records
  - **Read-Only PMO Compliance & Audit Vault:** Lock closed projects into an immutable, read-only centralized PMO archive (`HMAC-SHA256` + `ChaCha20-Poly1305` sealed) supporting post-project **Compliance Audits**, **Vendor Selection & Contract Retention**, **Legal/Litigation Discovery Exports**, and cross-project trend analysis
  - **Communication Integrity & Reality-Check Verification:** Consolidate scattered decisions from chat, email, and meeting notes into a single **Summarized Decision Digest**, and cross-check outgoing status reports against live board/budget metrics before distribution to catch unintentional dashboard errors or overly optimistic reporting

- [ ] **Multi-Modal Team & Stakeholder Communication Hub (*Email, Chat, SMS, VoIP/Phone, Video, Face-to-Face & Internal Social Feed*):**
  - **Smart Channel Selector & Four-Factor Guardrails (*Timing, Format, Formality & Audience*):** Built-in setup wizard recommending the optimal channel based on urgency, historical-record needs, and **Internal vs. External** membership—automatically enforcing filtered formal templates and Legal/Compliance review flags for external recipients while blocking external guests from internal-only feeds
  - **Direct (1-on-1 A-to-B) & Group Chat Channels:** Real-time and asynchronous LAN/VPN messaging for short conversational Q&As, subteam channels, and follow-up nudges—with a one-click **"Promote Thread to Formal Record / Email"** button so key decisions aren't buried in chronological scroll
  - **Integrated Email Gateway (SMTP/IMAP & Mailto Hooks):** Cross-organization asynchronous email client for longer messages, mass updates, and orderly historical thread tracking linked directly to active tickets and tasks
  - **SMS / Cellular Alert Gateway (Offline Reach):** Optional SMS gateway hook (Twilio / local GSM modem) for short, high-priority team broadcasts when field staff or remote members lack active internet access
  - **1-on-1 Video Calls, Full Videoconferencing & VoIP/Phone Dial-In Bridge:** Built-in WebRTC 1-on-1 video calls and multi-party videoconferencing (with screen sharing, file sharing, audio-only bandwidth toggles, and one-click *"This email should be a meeting"* escalation), paired with **VoIP / Telephone audio dial-in** hooks for live voice calls away from a desk
  - **Face-to-Face Session Planner:** Room/location scheduler and sensitive-topic preparation checklist for in-person relationship-building and high-stakes alignment meetings
  - **Internal-Only Enterprise Activity Feed & Broadcast Stream:** Scoped internal micro-blogging and announcement feed (strictly restricted to internal employees, excluding external vendors/customers) for peer-to-peer updates, voting/commenting on internal ideas, and team culture channels
  - **Formal vs. Informal Record Capture:** Tag official decisions, phase-gate approvals, and formal memos for automatic archival in the **Records Management Repository** while keeping casual chatter lightweight
- [ ] **Communication Management Plan Builder & Cadence Engine (*Sections 4.3.1 & 4.3.2*):**
  - **6-Step Guided Communication Requirements Wizard:** Walk the PM through **1. Identify Stakeholders**, **2. Capture Preferences** (via built-in **Stakeholder Preference Survey** links or direct entry for time zones, working hours, detail depth, and consumption style), **3. Populate the Nine-Element Matrix**, **4. Share & Finalize** with recipient sign-off, **5. Auto-Schedule Everything** onto the Federated Calendar, and **6. Lifecycle Revision Tracking**
  - **Nine-Element Communication Matrix:** Structured plan builder capturing **1. Communication Goals**, **2. Stakeholders** (auto-pulled from the Phase 6 Stakeholder Register with expertise, needed inputs, topics & preferences), **3. Team Members** (auto-pulled from Phase 5 with active project phases & expertise), **4. Communication Artifacts** (minimalist set of dashboard snapshots, slide decks, shared links & text summaries), **5. Communication Channels**, **6. Recipients & Formality Level**, **7. Frequency & Schedule**, **8. Expected Outcomes** (approvals, feedback, or issue support), and **9. Artifact Owner / Sender** (defaulting to PM with support for delegated owners)
  - **Pre-Built 7-Tier Cadence Templates & Upstream/Downstream Triggers:** One-click starter templates with automatic dependency offsets—**Kickoff Meeting** (*one-time*), **Steering Committee** (*weekly*), **Status Report** (*auto-scheduled 24 hours before Steering Committee*), **Team Meeting** (*auto-scheduled 24 hours before Status Report is due*), **Daily Stand-Up** (*15-min business-day start*), **Milestone Review** (*at milestone gates*), and **Lessons Learned** (*at project closure*)
  - **Existing-Channel Piggyback & Anti-Overcommunication Guardrails:** Allow piggybacking updates onto existing recurring stakeholder meetings (e.g., a director's monthly review) instead of creating redundant meetings, while flagging over-communication vs. under-communication mismatches
  - **Smart Calendar-Variance & Cadence Scheduler:** Integrates directly with the Phase 7 **Federated Calendar** to reserve prep tasks, recurring meetings, and async status reminders—including smart month-variance handling (e.g., adjusting biweekly or last-Friday schedules when a month contains four vs. five Fridays)
  - **One-Click Plan Export & Governance Sign-Off:** Export the formatted Communication Management Plan to Markdown/Word/PDF and archive it in the **Records Management Repository**
- [ ] **Multi-Tier Escalation Matrix & Trigger Engine (*Sections 4.3.3 & 4.3.4*):**
  - **Four-Field Canonical Scenario Matrix (Separate From Issue/Risk Logs):** Structure every reusable escalation rule around **1. Category** (*Operational*, *Scheduling*, *Obtaining Instructions*, *Customer Information*, *Service Information*, *Obtaining Materials*, *Performance Issues*, and *Service Cancellations*), **2. Sequential Level** (`1st Level -> 2nd Level -> 3rd Level`), **3. Single Escalation Owner / Role per Level**, and **4. Trigger Conditions**—clearly separating escalation *process rules* from active *issue/risk logs*
  - **Configurable Owners, Dual Event/Timed Triggers & Emergency Channels:** Map **1st Level**, **2nd Level**, and **3rd Level** escalation owners (supporting both internal team leads and external escalation owners outside the core stakeholder group) triggered by either **Observable Event Triggers** (e.g., team member offboarding/departure, failed customer transaction) or **Timed SLA Triggers** (e.g., environment down `> 60 minutes` or `15-min` response / `2-hour` resolution windows) across irregular emergency channels
  - **Stagnant-Blocker Anti-Reluctance Nudge & Live Auto-Escalation:** Connect rules directly to your `TCK-XXXXXX` ticketing queue and board blockers—flagging "almost resolved" tasks lingering across multiple status cycles with a constructive PM escalation nudge, auto-alerting the next escalation tier when an SLA timer expires, and logging an audit entry in the **Records Management Repository**
  - **Iterative Expansion & External Owner Sign-Off:** Allow starting with a lightweight baseline matrix during initiation, adding new problem scenarios throughout execution, and routing updates for team + external escalation-owner approval

- [ ] **Structured Meeting Governance, Artifacts & Local AI Scribe Module (`whisper.cpp`):**
  - **POWER Start Agenda Builder & Advance Prep Distribution:** Guided agenda creator using the **POWER** framework—**Purpose**, **Outcomes**, **What's in It for Me (WIIFM)**, **Engagement**, and **Roles & Responsibilities**—with automated pre-meeting email/chat distribution so attendees bring required metrics and ask clarifying questions in advance
  - **Prioritized Timebox Builder & Live Facilitator Timer:** Assign fixed minute **Timeboxes**, **Presenters**, and **Mandatory vs. Optional** priority flags to every agenda topic (preventing runaway discussions while protecting flexibility), paired with a live Facilitator countdown timer
  - **Temporary Meeting Role Assignment & Scribe Advisor:** Assign session-scoped **Target Audience**, **Facilitator**, and **Scribe** roles and automatically recommend Scribe formality (*Formal Governance Minutes* with roll call, timestamps, and approvals vs. *Lightweight Small-Team Recap*)
  - **Action Items Capture & Board Sync:** Dedicated live **Action Items** panel capturing clear, descriptive post-meeting tasks with full meeting context and assigned owners so sessions stay focused instead of executing work mid-meeting—syncing directly to your active methodology board
  - **Local Offline Speech-to-Text Scribe (`whisper-rs` / `whisper.cpp`) & Follow-Up Automation:** Built-in offline transcription engine (with `vosk` fallback) generating timestamped minutes, attaching supplemental slide decks/research links, routing formal minutes for reviewer sign-off, and dispatching **Automated Follow-Up Emails** to all invitees with action-item reminders and next-meeting dates

- [ ] **Built-In PM Diagramming Templates on the Collaborative Whiteboard (*Section 4.2.5*):**
  - **As-Is & Future-State Flowcharts:** Drag-and-drop process flow templates (start/end ovals, action boxes, decision diamonds, directional arrows) to map current *As-Is* workflows vs. post-project *Future-State* processes for slide decks and training
  - **Multi-Factor Decision Trees:** Structured tree builder with **Internal Nodes** (decision/factor points), **Branches** (conditions/paths), and **Leaf Nodes** (final outcomes) for evaluating single complex decisions across multiple variables
  - **Data Flow Diagrams (DFDs):** Clear technical-to-nontechnical system templates mapping external entities, process steps, data stores, and labeled information flows
  - **Central-Theme Mind Maps:** Radial brainstorming canvas grouping categories and sub-ideas around a core theme with one-click conversion of mind-map branches into backlog tickets
  - **Customizable Four-Quadrant Prioritization Grids (Effort vs. Impact):** Interactive 2×2 matrix templates—including the **Effort / Impact Grid** (**Quick Wins** [*Low Effort / High Impact*], **Major Projects** [*High Effort / High Impact*], **Fill-In Jobs** [*Low Effort / Low Impact*], and **Thankless Tasks** [*High Effort / Low Impact*]) as well as custom two-factor comparisons—with SVG/PNG export and external `.drawio`/`.vsdx` sync

- [ ] **Sequential E-Signature & Multi-Authoring Revision Control Engine:**
  - **Real-Time Collaborative Editing with One-Click Version Rollback:** Live multi-user editing on shared project documents and whiteboards with granular file-level permissions (*Read-Only*, *Edit*, *Create/Delete* locks), duplicate-file prevention, and full **Revision History** preview/rollback
  - **Ordered Multi-Party E-Signature & Contract Approval Pipeline:** Configurable sequential signing workflows for charters, scope baselines, vendor contracts, and purchase approvals—automatically notifying each required signer in order, tracking pending vs. collected cryptographic signatures (`HMAC-SHA256` + timestamp/IP audit stamp), and offering a printable wet-signature fallback for stakeholders preferring paper
  - **Scoped Link-Based File Sharing Guardrails:** Central link-sharing controls replacing raw email attachments with per-file access permissions, expiration dates, and strict external-recipient security checks

- [ ] **Dual-Layer Team Wiki & Curated Knowledge Base (KB):**
  - **Crowdsourced Internal Team Wiki:** Collaborative, full-text-searchable knowledge space where all active team members contribute living technical notes, architecture tips, and field lessons—with optional moderator/fact-checker review badges
  - **Curated Standard Operating Knowledge Base & Public FAQ Sync:** Polished, author-controlled documentation library for standard internal procedures (e.g., how to use the ticketing & triage system) with one-click publishing of sanitized **External FAQ Articles** straight to the isolated **Shareholder Portal** to deflect duplicate support tickets

- [ ] **Records Management Plan & Project Artifact Repository:**
  - **Centralized Observable Artifact Store & Four Record Categories:** Store, categorize, and index tangible digital project artifacts—including **Project Management Artifacts** (budgets, stakeholder plans), **Project Artifacts** (written procedures, data diagrams, blueprints), **Legal Documents** (contracts, binding agreements), and **Communications** (status reports, audio/video recordings, plus quick decision-summary capture with decision-maker sign-off)—with SHA-256 integrity hashes and contributor timestamps
  - **Mandatory Four-Tier Data Classification & Access Enforcement:** Tag every record and uploaded file at creation with **Public**, **Internal**, **Confidential** (role/case-by-case restricted, PII/HIPAA-grade), or **Restricted** (top-secret, encrypted storage-only, strict download/external-share blocks)
  - **Three-Stage Records Lifecycle Engine:**
    - **1. Creation:** Enforce project-prefix **Naming Conventions** (e.g., `P475-...`), assign **File Owners**, and require data classification tags upon upload
    - **2. Storage & Retrieval:** Route files to approved storage tiers with version history, link-only sharing rules (preventing raw email attachment sprawl), and external-party access controls
    - **3. Archival & Disposition:** Automate cleanup rules for superseded drafts/markups and enforce post-closure **Retention Schedules** (e.g., 7-year compliance lock) with SHA-256 tamper verification
  - **Pre-Project Discovery & Takeover Intake:** Group existing baseline artifacts (such as current system metrics, department budgets, workarounds, and in-flight deliverables) so PMs taking over an active project or researching a new initiative can quickly orient themselves
  - **Cross-Project Lessons Learned & Reusable Templates:** Index completed project artifacts and **Lessons Learned Logs** across prior projects in the workspace so teams can search past outcomes and clone proven artifact templates when starting a new project

-----

## Phase 8: Business Case Builder, Office Interop & Advanced Security (v1.4.0+)
- [ ] **Productivity Suite Default Launcher & File-Watcher Governance (*Text, Word, Spreadsheet, Presentation & Diagramming*):**
  - **Configurable External App Defaults per Tool Category:** Settings panel allowing users/admins to assign their preferred local application for each of the five productivity tiers—**Text Editor** (e.g., Notepad++, VS Code, Neovim for unformatted text/code), **Word Processor** (LibreOffice Writer / MS Word for formatted docs & outlining), **Spreadsheet** (LibreOffice Calc / MS Excel for tables, math & filtering), **Presentation** (LibreOffice Impress / MS PowerPoint for visual slide decks), and **Diagramming** (Draw.io / Visio / Inkscape for process & system shapes)
  - **Lightweight Built-In Quick-Capture & One-Click "Open in Default App":** Pair built-in plain-text scratchpads, structured tables, and whiteboard canvases for instant edits with a one-click **Open in Default App** button that launches the user's configured external tool directly on any project artifact
  - **Automatic Save-Hook & SHA-256 Re-Signing:** Background file watcher that detects when an external editor saves changes to a tracked `.docx`/`.odt`, `.xlsx`/`.ods`, `.pptx`/`.odp`, or diagram file, automatically increments its version, computes a fresh **SHA-256 hash**, and logs the update in the **Records Management Repository**

**Goal:** Add executive financial/business case reporting, office suite interoperability, hardware keys, and local AI assistance.

- [ ] **Business Case Builder & Office Interoperability**
	- Build a Business Case module with full graphing and charting capabilities
	- Import structured data from Microsoft Office (.xlsx, .docx) and LibreOffice (.ods, .odt) files and export formatted business cases directly to Email and Word / LibreOffice Writer

- [ ] **Solution Design Document (HLD/LLD) & Tradeoff Analytics Suite (*Sections 5.0 – 5.1.7*):**
  - **15-Section Canonical SDD Template (Conceptual HLD + Detailed LLD):** Collaborative workspace for the **Lead Architect / Solution Architect** and SMEs authoring paired **High-Level Design (HLD)** blueprints (conceptual feasibility, Data Flow Diagrams & process flowcharts without premature vendor lock-in) and **Low-Level Design (LLD)** specifications (granular software/hardware configs, API contracts, licenses & WBS/user-story references) across all 15 canonical sections (*Overview, Audience, Purpose, References, Glossary, Existing Functionality, Functional Requirements, NFRs, Assumptions & Prerequisites, HLD, LLD, Impact Analysis, Out-of-Scope, Risks & Mitigation, and Appendix*)
  - **Functional Requirements vs. NFR ("-ilities") Classifier & Agile Rolling-Wave Mode:** Separate scenario-specific **Functional Requirements** from ongoing organizational **Nonfunctional Requirements** (*Usability, Maintainability, Scalability, Availability/Reliability, Extensibility, Security, Portability/Compatibility, and Compliance*), automatically adapting depth by methodology—supporting full upfront LLDs for **Waterfall** vs. lightweight NFR baselines expanded across a rolling **1–3 iteration window** as user stories for **Agile**
  - **Weighted Criteria Profiling & Enterprise Compatibility Evaluator:** Side-by-side product/vendor comparison grid scoring candidate software suites against mandatory vs. weighted Functional/NFR targets, documenting tradeoffs, and verifying compatibility with existing enterprise infrastructure and legacy systems
  - **IT Infrastructure Needs & Capacity Assessment:** Checklist and sizing calculator evaluating compute, storage, network bandwidth, security/TLS boundaries, and licensing requirements before locking the technical baseline
  - **Diminishing Returns Curve, Dual-Axis Pareto ("80/20") & Quality Chart Integration:** Interactive decision charts plotting **Cost vs. Improvement/Performance Curves** (identifying "good enough" vs. "great" vs. overengineered diminishing-return thresholds across staffing, overtime, and `99.999%` availability) alongside **Dual-Axis Pareto Charts** (descending frequency columns + cumulative percentage line isolating the vital `20%` of causes driving `80%` of value), archiving signed HLD/LLD revisions in the **Records Management Repository**

- [ ] **IT Infrastructure, Cloud XaaS & Regulatory/IP Compliance Suite (*Sections 5.2 – 5.2.5*):**
  - **N-Tier & Cloud Deployment Modeler (*On-Premises vs. IaaS / PaaS / SaaS / XaaS*):** Interactive architecture planner mapping **Single-Tier** vs. **Three-Tier / N-Tier** (*Presentation, Application, Data/Warehouse*) topologies, network/storage/environmental plans, and **On-Premises vs. IaaS / PaaS / SaaS** tradeoff matrices
  - **Enterprise Software Connector Hooks (*ERP, Financial, CRM, EDMS & CMS*):** Standardized import/export adapters for pulling resource/time allocations from **ERP**, budget actuals from **Financial Systems**, customer issue trends from **CRM**, automated form templates from **EDMS/RMS**, and internal portal pages from **CMS**
  - **PII / PHI Depersonalization & Jurisdictional Privacy Compliance Checklist (*GDPR, CPRA, VCDPA, HIPAA*):** Built-in data sensitivity scanner flagging **PII** (names, emails, SSNs, accounts) and **PHI** (medical/insurance records), offering one-click statistical **Depersonalization/Anonymization** for analytics, and generating jurisdictional compliance checklists based on end-user location (*EU GDPR*, *California CPRA*, *Virginia VCDPA*, *US HIPAA*)
  - **Intellectual Property (IP), Trade Secret & Corporate Branding Guardrails:** Distinguish public registered IP (*Patents, Copyrights, Trademarks*) from **Trade Secrets** (automatically enforcing *Confidential* or *Restricted* classification and non-disclosure locks on trade-secret algorithms/formulas), while enforcing **Corporate Branding Restrictions** (approved logo placement, color palettes, typography, and document templates) across all exported artifacts

- [ ] **Audience-Tailored Project Kickoff Generator & Presentation Module (`.pptx` / `.odp`):**
  - **Initiation-to-Planning Gate Check:** Verify that the **Project Charter** is sponsor-signed and the **Preliminary Scope Statement** is drafted before launching the live synchronous kickoff workflow
  - **Audience-Adaptive Kickoff Packet Assembler:** Automatically tailor the kickoff agenda, formality level, and embedded workspace artifacts across four target audiences:
  - **Agile Teams (*Informal*):** Pulls *Project Plan*, *Success Criteria*, *Preliminary Scope Statement*, *Schedule of Agile Events*, and *Agile Team Roles* (e.g., Scrum Master, Product Owner)
  - **Internal Teams (*Informal*):** Pulls *Project Plan*, *SMART Objectives*, *Preliminary Scope Statement*, *Milestone Chart*, and *Project Organizational Chart*
  - **Executive Sponsor (*Formal*):** Pulls *Business Case*, *Summarized Objectives*, *Executive Summary*, *Executive Project Roadmap*, and *Project Organizational Chart*
  - **External Customers (*Formal*):** Pulls *Project Plan*, *Project Brief*, *Preliminary Scope Statement*, *Executive Project Roadmap*, and *Key Stakeholders*
  - **Native Presentation Slide Deck Builder & Office Interop:** Built-in slide deck editor and one-click generator converting assembled kickoff packets (including embedded Milestone/Roadmap charts and Org Charts) into formatted slide decks with full import/export for **Microsoft PowerPoint (`.pptx`)** and **LibreOffice Impress (`.odp`)**
  - **Kickoff Q&A, Misalignment & Decision Capture:** Live kickoff meeting notes panel that logs attendee questions, clarifies scope ambiguities directly into the **Living Scope Statement**, and records stakeholder alignment sign-offs in the **Records Management Repository**

- [ ] **Goal-Setting, Financial Tracking & Performance Measurement Engine:**
  - **Financial & Quantitative Target Entry:** Dedicated budget, revenue, cost, and numeric actual-vs-target inputs across project planning and tracking (with direct import from `.xlsx`/`.ods` spreadsheets and live variance calculations)
  - **KPI Health Dashboard & Threshold Gauges:** Track ongoing operational and project health metrics supporting **One-Value Maximum** (e.g., error ceilings), **One-Value Minimum** (e.g., satisfaction floors), and **Two-Value Range** targets (e.g., resource utilization within `+/- 10%` of budget), paired with both **Leading Indicators** (predictive) and **Lagging Indicators** (reflective, such as revenue and defect escape rates)
  - **SMART Objective Builder:** Guided goal-refinement wizard validating that every project charter objective is **Specific**, **Measurable**, **Achievable**, **Relevant**, and **Time-Bound**
  - **OKR Alignment Tracker:** Link qualitative top-level **Objectives** to up to five quantitative **Key Results** per team or subteam so short-term execution cycles align directly with organizational priorities

- [ ] Custom User-Defined Methodology Builder: Allow organizations to create custom methodology templates with signed template sharing

- [ ] Hardware Security Key Support: Add YubiKey / WebAuthn hardware verification for critical desktop admin and sign-off actions

- [ ] Local AI Triage Assistant: Cluster duplicate shareholder ideas and suggest framework stage mappings locally without cloud data exposure
