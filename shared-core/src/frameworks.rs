use crate::models::{
    AttachedAddon, CompositionRule, FrameworkSubtype, MainFrameworkCategory, ProjectConfig,
    ProjectTask,
};

/// Returns the complete built-in registry of Main Frameworks and Subtypes
pub fn get_framework_registry() -> Vec<FrameworkSubtype> {
    vec![
        // 1. WATERFALL & SEQUENTIAL
        FrameworkSubtype {
            id: "wf-pure".into(),
            category: MainFrameworkCategory::WaterfallAndSequential,
            name: "Pure Waterfall".into(),
            curator: "Winston W. Royce (Traditional)".into(),
            composition_rule: CompositionRule::SequentialLocked,
            rule_explanation: "Strict sequential phases. Cannot skip stages, but can be wrapped in a Matrix or Water-Scrum-Fall hybrid.".into(),
            locked_core_elements: vec![
                "Requirements Specification".into(),
                "System Design".into(),
                "Implementation".into(),
                "Verification & Testing".into(),
                "Deployment & Maintenance".into(),
            ],
            optional_modules: vec![],
        },
        FrameworkSubtype {
            id: "wf-vmodel".into(),
            category: MainFrameworkCategory::WaterfallAndSequential,
            name: "V-Model (Verification & Validation)".into(),
            curator: "German Federal Administration / Systems Engineering".into(),
            composition_rule: CompositionRule::SequentialLocked,
            rule_explanation: "Every development stage is locked to a parallel test plan. Cannot be broken apart without violating compliance.".into(),
            locked_core_elements: vec![
                "Requirements <-> Acceptance Testing".into(),
                "System Design <-> System Testing".into(),
                "Architecture <-> Integration Testing".into(),
                "Module Design <-> Unit Testing".into(),
            ],
            optional_modules: vec![],
        },
        FrameworkSubtype {
            id: "wf-spiral".into(),
            category: MainFrameworkCategory::WaterfallAndSequential,
            name: "Spiral Model".into(),
            curator: "Barry Boehm".into(),
            composition_rule: CompositionRule::TailorableHybrid,
            rule_explanation: "Combines iterative prototyping with systematic risk analysis; loops can be tailored per risk profile.".into(),
            locked_core_elements: vec![
                "Determine Objectives".into(),
                "Identify & Resolve Risks".into(),
                "Development & Test".into(),
                "Plan Next Iteration".into(),
            ],
            optional_modules: vec!["Risk Prototype Spike".into(), "Formal Gate Review".into()],
        },
        FrameworkSubtype {
            id: "wf-stagegate".into(),
            category: MainFrameworkCategory::WaterfallAndSequential,
            name: "Stage-Gate (Phase-Gate)".into(),
            curator: "Robert G. Cooper".into(),
            composition_rule: CompositionRule::TailorableHybrid,
            rule_explanation: "Macro-level Go/Kill decision gates designed to wrap Agile or Waterfall work inside individual stages.".into(),
            locked_core_elements: vec!["Scoping Gate".into(), "Business Case Gate".into(), "Launch Gate".into()],
            optional_modules: vec!["Embedded Agile Sprints".into(), "Post-Launch Review".into()],
        },

        // 2. AGILE & ITERATIVE
        FrameworkSubtype {
            id: "agile-scrum".into(),
            category: MainFrameworkCategory::AgileAndIterative,
            name: "Scrum".into(),
            curator: "Ken Schwaber & Jeff Sutherland (The Scrum Guide)".into(),
            composition_rule: CompositionRule::AtomicCombinable,
            rule_explanation: "IMMUTABLE CORE: Scrum cannot be broken apart or have core events removed, but can be combined with XP, Kanban, or Matrix wrappers.".into(),
            locked_core_elements: vec![
                "Roles: Product Owner, Scrum Master, Developers".into(),
                "Artifacts: Product Backlog, Sprint Backlog, Increment".into(),
                "Events: Sprint, Sprint Planning, Daily Scrum, Sprint Review, Sprint Retrospective".into(),
            ],
            optional_modules: vec![],
        },
        FrameworkSubtype {
            id: "agile-xp".into(),
            category: MainFrameworkCategory::AgileAndIterative,
            name: "Extreme Programming (XP)".into(),
            curator: "Kent Beck".into(),
            composition_rule: CompositionRule::PiecemealAddon,
            rule_explanation: "PIECEMEAL TOOLKIT: Explicitly designed to be broken apart and adopted selectively to strengthen Scrum or other frameworks.".into(),
            locked_core_elements: vec![],
            optional_modules: vec![
                "Test-Driven Development (TDD)".into(),
                "Pair Programming".into(),
                "Continuous Integration (CI)".into(),
                "Refactoring".into(),
                "Simple Design".into(),
                "Collective Code Ownership".into(),
                "Planning Game".into(),
            ],
        },
        FrameworkSubtype {
            id: "agile-kanban".into(),
            category: MainFrameworkCategory::AgileAndIterative,
            name: "Kanban".into(),
            curator: "David J. Anderson".into(),
            composition_rule: CompositionRule::PiecemealAddon,
            rule_explanation: "PIECEMEAL / OVERLAY: Non-disruptive flow method meant to be layered over any existing workflow.".into(),
            locked_core_elements: vec![],
            optional_modules: vec![
                "Visual Workflow Board".into(),
                "Work-In-Progress (WIP) Limits".into(),
                "Explicit Flow Policies".into(),
                "Lead/Cycle Time Metrics".into(),
            ],
        },
        FrameworkSubtype {
            id: "agile-scrumban".into(),
            category: MainFrameworkCategory::AgileAndIterative,
            name: "Scrumban".into(),
            curator: "Corey Ladas".into(),
            composition_rule: CompositionRule::TailorableHybrid,
            rule_explanation: "Hybrid blending Scrum structure with Kanban pull-based WIP limits; teams can dial sprint ceremonies up or down.".into(),
            locked_core_elements: vec!["Pull-Based Board".into(), "WIP Limits".into()],
            optional_modules: vec!["On-Demand Planning".into(), "Iteration Reviews".into(), "Retrospectives".into()],
        },
        FrameworkSubtype {
            id: "agile-crystal".into(),
            category: MainFrameworkCategory::AgileAndIterative,
            name: "Crystal (Clear / Yellow / Orange)".into(),
            curator: "Alistair Cockburn".into(),
            composition_rule: CompositionRule::TailorableHybrid,
            rule_explanation: "Tailored per project based on team size and system criticality.".into(),
            locked_core_elements: vec!["Frequent Delivery".into(), "Reflective Improvement".into(), "Osmotic Communication".into()],
            optional_modules: vec!["Crystal Clear (1-6 devs)".into(), "Crystal Yellow (7-20)".into(), "Crystal Orange (21-40)".into()],
        },
        FrameworkSubtype {
            id: "agile-fdd".into(),
            category: MainFrameworkCategory::AgileAndIterative,
            name: "Feature-Driven Development (FDD)".into(),
            curator: "Jeff De Luca".into(),
            composition_rule: CompositionRule::TailorableHybrid,
            rule_explanation: "Model-driven short-iteration process; combines cleanly with Scrum or XP.".into(),
            locked_core_elements: vec![
                "Develop Overall Model".into(),
                "Build Feature List".into(),
                "Plan by Feature".into(),
                "Design by Feature".into(),
                "Build by Feature".into(),
            ],
            optional_modules: vec!["Chief Programmer Work Packages".into()],
        },
        FrameworkSubtype {
            id: "agile-dsdm".into(),
            category: MainFrameworkCategory::AgileAndIterative,
            name: "DSDM (Dynamic Systems Development Method)".into(),
            curator: "Agile Business Consortium".into(),
            composition_rule: CompositionRule::AtomicCombinable,
            rule_explanation: "Requires adherence to its 8 core principles and MoSCoW timeboxing; integrates with PRINCE2.".into(),
            locked_core_elements: vec!["Feasibility & Foundations".into(), "Evolutionary Development".into(), "MoSCoW Prioritization".into()],
            optional_modules: vec![],
        },

                // 3. SCALED AGILE & ENTERPRISE
        FrameworkSubtype {
            id: "scaled-safe".into(),
            category: MainFrameworkCategory::ScaledAgileAndEnterprise,
            name: "SAFe (Scaled Agile Framework)".into(),
            curator: "Scaled Agile, Inc.".into(),
            composition_rule: CompositionRule::TailorableHybrid,
            rule_explanation: "Configurable enterprise layers (Essential, Large Solution, Portfolio) embedding Scrum, Kanban, and XP.".into(),
            locked_core_elements: vec!["Agile Release Train (ART)".into(), "PI Planning".into()],
            optional_modules: vec!["Essential SAFe".into(), "Large Solution Layer".into(), "Lean Portfolio Management".into()],
        },
        FrameworkSubtype {
            id: "scaled-less".into(),
            category: MainFrameworkCategory::ScaledAgileAndEnterprise,
            name: "LeSS (Large-Scale Scrum)".into(),
            curator: "Craig Larman & Bas Vodde".into(),
            composition_rule: CompositionRule::AtomicCombinable,
            rule_explanation: "IMMUTABLE CORE: Preserves single Product Owner and single Product Backlog across teams; accepts XP/CI add-ons.".into(),
            locked_core_elements: vec!["One Product Owner".into(), "One Product Backlog".into(), "Synchronized Sprints".into()],
            optional_modules: vec![],
        },
        FrameworkSubtype {
            id: "scaled-da".into(),
            category: MainFrameworkCategory::ScaledAgileAndEnterprise,
            name: "Disciplined Agile (DA)".into(),
            curator: "PMI / Scott Ambler & Mark Lines".into(),
            composition_rule: CompositionRule::PiecemealAddon,
            rule_explanation: "PROCESS DECISION TOOLKIT: Explicitly built to mix and match strategies from Scrum, XP, Lean, and Waterfall.".into(),
            locked_core_elements: vec![],
            optional_modules: vec!["Inception Phase".into(), "Construction Phase".into(), "Transition Phase".into(), "Goal-Driven Process Blades".into()],
        },
        FrameworkSubtype {
            id: "scaled-spotify".into(),
            category: MainFrameworkCategory::ScaledAgileAndEnterprise,
            name: "Spotify Model".into(),
            curator: "Henrik Kniberg".into(),
            composition_rule: CompositionRule::PiecemealAddon,
            rule_explanation: "Modular organizational patterns meant to be adopted piecemeal rather than as a rigid rulebook.".into(),
            locked_core_elements: vec![],
            optional_modules: vec!["Autonomous Squads".into(), "Tribes".into(), "Chapters".into(), "Guilds".into()],
        },

        // 4. LEAN & CONTINUOUS FLOW
        FrameworkSubtype {
            id: "lean-lsd".into(),
            category: MainFrameworkCategory::LeanAndContinuousFlow,
            name: "Lean Software Development".into(),
            curator: "Mary & Tom Poppendieck".into(),
            composition_rule: CompositionRule::PiecemealAddon,
            rule_explanation: "Principles and tools designed to inject waste elimination into any methodology.".into(),
            locked_core_elements: vec![],
            optional_modules: vec!["Value Stream Mapping".into(), "Eliminate Waste".into(), "Decide as Late as Possible".into(), "Build Integrity In".into()],
        },
        FrameworkSubtype {
            id: "lean-sixsigma".into(),
            category: MainFrameworkCategory::LeanAndContinuousFlow,
            name: "Six Sigma (DMAIC / DMADV)".into(),
            curator: "Motorola / Bill Smith".into(),
            composition_rule: CompositionRule::PiecemealAddon,
            rule_explanation: "Statistical defect-reduction toolkit that layers onto manufacturing, Waterfall, or Lean workflows.".into(),
            locked_core_elements: vec![],
            optional_modules: vec!["DMAIC (Improve Existing)".into(), "DMADV (Design New)".into(), "Root Cause / 5 Whys".into()],
        },

        // 5. HYBRID FRAMEWORKS
        FrameworkSubtype {
            id: "hybrid-waterscrumfall".into(),
            category: MainFrameworkCategory::HybridFrameworks,
            name: "Water-Scrum-Fall".into(),
            curator: "Dave West (Forrester)".into(),
            composition_rule: CompositionRule::TailorableHybrid,
            rule_explanation: "Wraps Scrum development sprints between upfront Waterfall budgeting/requirements and downstream Waterfall release gates.".into(),
            locked_core_elements: vec!["Upfront Requirements Gate".into(), "Iterative Scrum Sprints".into(), "Release Governance Gate".into()],
            optional_modules: vec!["Compliance Sign-off".into()],
        },

        // 6. MATRIX & ORGANIZATIONAL STRUCTURES (GOVERNANCE WRAPPERS)
        FrameworkSubtype {
            id: "matrix-functional".into(),
            category: MainFrameworkCategory::MatrixAndOrganizational,
            name: "Functional Organization".into(),
            curator: "PMI / Organizational Theory".into(),
            composition_rule: CompositionRule::OrthogonalMatrixWrapper,
            rule_explanation: "ORGANIZATIONAL WRAPPER: Functional Manager holds 100% authority and budget; wraps around your chosen execution framework.".into(),
            locked_core_elements: vec!["Functional Manager Authority".into(), "Departmental Silos".into()],
            optional_modules: vec![],
        },
        FrameworkSubtype {
            id: "matrix-weak".into(),
            category: MainFrameworkCategory::MatrixAndOrganizational,
            name: "Weak Matrix".into(),
            curator: "PMI / PMBOK".into(),
            composition_rule: CompositionRule::OrthogonalMatrixWrapper,
            rule_explanation: "ORGANIZATIONAL WRAPPER: Functional Manager controls budget; Project Coordinator/Expediter assists part-time.".into(),
            locked_core_elements: vec!["Functional Budget Control".into(), "Part-Time Project Coordinator".into()],
            optional_modules: vec![],
        },
        FrameworkSubtype {
            id: "matrix-balanced".into(),
            category: MainFrameworkCategory::MatrixAndOrganizational,
            name: "Balanced Matrix".into(),
            curator: "PMI / PMBOK".into(),
            composition_rule: CompositionRule::OrthogonalMatrixWrapper,
            rule_explanation: "ORGANIZATIONAL WRAPPER: Shared authority and shared budget between Functional Manager and Project Manager.".into(),
            locked_core_elements: vec!["Dual-Reporting Lines".into(), "Shared Budget & Resource Authority".into()],
            optional_modules: vec![],
        },
        FrameworkSubtype {
            id: "matrix-strong".into(),
            category: MainFrameworkCategory::MatrixAndOrganizational,
            name: "Strong Matrix".into(),
            curator: "PMI / PMBOK".into(),
            composition_rule: CompositionRule::OrthogonalMatrixWrapper,
            rule_explanation: "ORGANIZATIONAL WRAPPER: Full-time Project Manager controls project budget and priorities; Functional Manager assigns staff.".into(),
            locked_core_elements: vec!["Full-Time PM Budget Authority".into(), "PMO Oversight".into()],
            optional_modules: vec![],
        },
        FrameworkSubtype {
            id: "matrix-projectized".into(),
            category: MainFrameworkCategory::MatrixAndOrganizational,
            name: "Projectized Matrix".into(),
            curator: "PMI / PMBOK".into(),
            composition_rule: CompositionRule::OrthogonalMatrixWrapper,
            rule_explanation: "ORGANIZATIONAL WRAPPER: Project Manager has total authority and dedicated full-time cross-functional team.".into(),
            locked_core_elements: vec!["Dedicated Project Team".into(), "100% PM Authority".into()],
            optional_modules: vec![],
        },

                // 7. PRODUCT & DESIGN STANDARDS
        FrameworkSubtype {
            id: "std-pmbok".into(),
            category: MainFrameworkCategory::ProductAndDesignStandards,
            name: "PMBOK Guide / PMI Standard".into(),
            curator: "Project Management Institute (PMI)".into(),
            composition_rule: CompositionRule::TailorableHybrid,
            rule_explanation: "Tailorable body of knowledge meant to be adapted and blended with Agile, Hybrid, or Predictive workflows.".into(),
            locked_core_elements: vec![],
            optional_modules: vec!["Charter & Scope".into(), "Risk Register".into(), "Earned Value Management".into(), "Stakeholder Register".into()],
        },
        FrameworkSubtype {
            id: "std-prince2".into(),
            category: MainFrameworkCategory::ProductAndDesignStandards,
            name: "PRINCE2 / PRINCE2 Agile".into(),
            curator: "PeopleCert / Axelos".into(),
            composition_rule: CompositionRule::TailorableHybrid,
            rule_explanation: "Its 7 Principles are mandatory, while its 7 Themes and Processes are explicitly tailored to fit project scale or Agile delivery.".into(),
            locked_core_elements: vec!["7 Mandatory Principles".into(), "Continued Business Justification".into()],
            optional_modules: vec!["Tailored Themes".into(), "Agile Delivery Interface".into()],
        },
        FrameworkSubtype {
            id: "std-shapeup".into(),
            category: MainFrameworkCategory::ProductAndDesignStandards,
            name: "Shape Up".into(),
            curator: "Basecamp (Ryan Singer)".into(),
            composition_rule: CompositionRule::AtomicCombinable,
            rule_explanation: "IMMUTABLE CORE: Requires fixed 6-week cycles, 2-week cooldowns, and Betting Tables; accepts XP/Kanban technical practices.".into(),
            locked_core_elements: vec!["Shaping Pitch".into(), "Betting Table (No Backlog)".into(), "6-Week Build Cycle".into(), "2-Week Cooldown".into()],
            optional_modules: vec![],
        },
    ]
}

/// Validates whether a primary framework, optional matrix wrapper, and piecemeal add-ons obey creator composition rules
pub fn validate_framework_composition(
    primary_id: &str,
    matrix_wrapper_id: Option<&str>,
    addons: &[AttachedAddon],
) -> Result<(), String> {
    let registry = get_framework_registry();

    let primary = registry
        .iter()
        .find(|f| f.id == primary_id)
        .ok_or_else(|| format!("Unknown primary framework: {}", primary_id))?;

    if primary.composition_rule == CompositionRule::OrthogonalMatrixWrapper {
        return Err(
            "A Matrix structure is an organizational wrapper and must be paired with an execution framework (e.g., Scrum, Waterfall, Kanban)."
                .into(),
        );
    }

    if let Some(matrix_id) = matrix_wrapper_id {
        let matrix = registry
            .iter()
            .find(|f| f.id == matrix_id)
            .ok_or_else(|| format!("Unknown matrix wrapper: {}", matrix_id))?;

        if matrix.composition_rule != CompositionRule::OrthogonalMatrixWrapper {
            return Err(format!(
                "'{}' is not an organizational Matrix wrapper.",
                matrix.name
            ));
        }
    }

    for addon in addons {
        let source = registry
            .iter()
            .find(|f| f.id == addon.source_framework_id)
            .ok_or_else(|| format!("Unknown add-on framework: {}", addon.source_framework_id))?;

        match source.composition_rule {
            CompositionRule::PiecemealAddon | CompositionRule::TailorableHybrid => {
                // Allowed to be broken apart or tailored into another framework
            }
            CompositionRule::AtomicCombinable => {
                return Err(format!(
                    "Curator Rule Violation: '{}' is an Atomic framework and cannot be broken apart into piecemeal add-ons.",
                    source.name
                ));
            }
            CompositionRule::SequentialLocked => {
                return Err(format!(
                    "Curator Rule Violation: '{}' is Sequential-Locked and cannot be injected piecemeal.",
                    source.name
                ));
            }
            CompositionRule::OrthogonalMatrixWrapper => {
                return Err(format!(
                    "'{}' must be applied as a Matrix Wrapper, not a piecemeal add-on.",
                    source.name
                ));
            }
        }
    }

    Ok(())
}

/// Returns the ordered workflow columns/gates tailored to the composed methodology + Matrix wrapper
pub fn get_methodology_stages(
    primary_id: &str,
    matrix_wrapper_id: Option<&str>,
) -> Vec<String> {
    let registry = get_framework_registry();
    let mut stages = match registry.iter().find(|f| f.id == primary_id) {
        Some(fw) => match fw.composition_rule {
            CompositionRule::SequentialLocked => fw.locked_core_elements.clone(),
            CompositionRule::AtomicCombinable if fw.id == "std-shapeup" => vec![
                "Raw Ideas / Shaping".into(),
                "Betting Table".into(),
                "6-Week Build Cycle".into(),
                "2-Week Cooldown".into(),
                "Shipped".into(),
            ],
            CompositionRule::AtomicCombinable => vec![
                "Product Backlog".into(),
                "Sprint Backlog".into(),
                "In Progress".into(),
                "Sprint Review / QA".into(),
                "Done Increment".into(),
            ],
            _ => vec![
                "Backlog".into(),
                "Ready / Selected".into(),
                "In Progress".into(),
                "Verification".into(),
                "Completed".into(),
            ],
        },
        None => vec!["To Do".into(), "In Progress".into(), "Done".into()],
    };

    if let Some(m_id) = matrix_wrapper_id {
        if let Some(matrix) = registry.iter().find(|f| f.id == m_id) {
            stages.push(format!("{} Sign-Off", matrix.name));
        }
    }

    stages
}

/// Generates a structured, human-readable ROADMAP.md string from a composed project and its tasks
pub fn render_project_roadmap_md(
    project: &ProjectConfig,
    tasks: &[ProjectTask],
) -> String {
    let registry = get_framework_registry();
    let primary_name = registry
        .iter()
        .find(|f| f.id == project.primary_framework_id)
        .map(|f| f.name.clone())
        .unwrap_or_else(|| project.primary_framework_id.clone());

    let matrix_name = project
        .matrix_wrapper_id
        .as_ref()
        .and_then(|id| registry.iter().find(|f| &f.id == id))
        .map(|f| f.name.clone())
        .unwrap_or_else(|| "None (Standard Execution)".into());

    let mut md = String::new();
    md.push_str(&format!("# {} — Project Roadmap\n\n", project.name));
    md.push_str("## Methodology Architecture\n");
    md.push_str(&format!("- **Primary Framework:** {}\n", primary_name));
    md.push_str(&format!("- **Organizational Matrix Wrapper:** {}\n", matrix_name));

    if !project.attached_addons.is_empty() {
        md.push_str("- **Attached Piecemeal Add-Ons:**\n");
        for addon in &project.attached_addons {
            md.push_str(&format!(
                "  - `{}`: {}\n",
                addon.source_framework_id,
                addon.selected_modules.join(", ")
            ));
        }
    }
    md.push_str(&format!(
        "- **Integrity Hash (HMAC-SHA256):** `{}`\n\n---\n\n",
        project.record_hash
    ));

    let stages = get_methodology_stages(
        &project.primary_framework_id,
        project.matrix_wrapper_id.as_deref(),
    );

    for stage in stages {
        md.push_str(&format!("## {}\n", stage));
        let stage_tasks: Vec<&ProjectTask> = tasks
            .iter()
            .filter(|t| t.project_id == project.id && t.stage == stage)
            .collect();

        if stage_tasks.is_empty() {
            md.push_str("_No items currently in this stage._\n\n");
        } else {
            for t in stage_tasks {
                let checked = if t.stage.contains("Done")
                    || t.stage.contains("Completed")
                    || t.stage.contains("Shipped")
                    || t.stage.contains("Maintenance")
                {
                    "x"
                } else {
                    " "
                };
                let ticket_tag = t
                    .source_ticket_id
                    .as_ref()
                    .map(|id| format!(" `[Ticket: {}]`", id))
                    .unwrap_or_default();
                let owner_tag = t
                    .functional_owner
                    .as_ref()
                    .filter(|o| !o.trim().is_empty())
                    .map(|o| format!(" _(Owner: {})_", o))
                    .unwrap_or_default();

                md.push_str(&format!(
                    "- [{}] **[{}]** {}{}{}\n",
                    checked,
                    format!("{:?}", t.priority).to_uppercase(),
                    t.title,
                    ticket_tag,
                    owner_tag
                ));
                if !t.description.trim().is_empty() {
                    md.push_str(&format!("  - {}\n", t.description.trim()));
                }
            }
            md.push('\n');
        }
    }

    md
}
