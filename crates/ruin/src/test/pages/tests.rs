
use super::*;
use crate::Damage;
use crate::document::Severity;

#[test]
fn every_page_opens_clean_and_every_step_changes_it() {
    for page in PAGES {
        let mut doc = page.open();
        assert_eq!(doc.update(page.viewport()), Damage::Full);
        for step in page.steps {
            let name = step.change(&mut doc);
            assert_ne!(doc.update(page.viewport()), Damage::None, "{}, {name}", page.name);
        }
        let errors: Vec<_> = doc.diagnostics();
        let errors: Vec<_> = errors.into_iter().filter(|d| d.severity == Severity::Error).collect();
        assert!(errors.is_empty(), "{}", doc.render_diagnostics(&errors));
    }
}
