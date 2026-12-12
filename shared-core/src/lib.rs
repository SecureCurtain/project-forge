pub mod frameworks;
pub mod integrity;
pub mod models;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::AttachedAddon;

    #[test]
    fn test_scrum_cannot_be_broken_apart() {
        let invalid_addon = vec![AttachedAddon {
            source_framework_id: "agile-scrum".into(),
            selected_modules: vec!["Daily Scrum".into()],
        }];

        let result = frameworks::validate_framework_composition(
            "wf-pure",
            None,
            &invalid_addon,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_scrum_plus_xp_and_strong_matrix_succeeds() {
        let valid_xp_addon = vec![AttachedAddon {
            source_framework_id: "agile-xp".into(),
            selected_modules: vec![
                "Test-Driven Development (TDD)".into(),
                "Pair Programming".into(),
            ],
        }];

        let result = frameworks::validate_framework_composition(
            "agile-scrum",
            Some("matrix-strong"),
            &valid_xp_addon,
        );
        assert!(result.is_ok());
    }
}
