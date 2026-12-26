//! Compatibility data is separate from layout fixture outcomes. The standards
//! inventory includes names the implementation has never heard of.
use std::fmt::Write;

use ruin::dom::json;
use ruin::style::props::{DeclError, lookup};

pub const CATALOG: &str = include_str!("../compatibility/catalog.json");
pub const AUDIT: &str = include_str!("../compatibility/audit.json");
pub const BASELINE: &str = include_str!("../compatibility/baseline.json");

pub fn json() -> String {
    let catalog = json::parse(CATALOG).expect("checked-in CSS catalog must be valid JSON");
    let mut out = format!("{{\"catalog\":{CATALOG},\"audit\":{AUDIT},\"baseline\":{BASELINE},\"properties\":{{");
    for (i, entry) in catalog
        .at("features")
        .items()
        .iter()
        .filter(|e| e.at("kind").as_str() == Some("property"))
        .enumerate()
    {
        let name = entry.at("name").as_str().expect("catalog feature name");
        let (status, note) = match lookup(name) {
            Ok(_) => (
                "subset",
                "Implemented value subset; see accepted syntax and known differences.".to_owned(),
            ),
            Err(DeclError::Planned { milestone }) => ("planned", format!("Planned {milestone}; not implemented.")),
            Err(DeclError::Unsupported { reason }) => ("excluded", reason.to_owned()),
            Err(_) => (
                "missing",
                "No implementation; the property is not recognized.".to_owned(),
            ),
        };
        if i != 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{}:{{\"status\":{},\"note\":{}}}",
            json::string(name),
            json::string(status),
            json::string(&note)
        );
    }
    out.push_str("}}");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_preserves_missing_features_and_real_parser_classification() {
        let report = json::parse(&json()).unwrap();
        let properties = report.at("properties");
        for (name, status) in [
            ("width", "subset"),
            ("writing-mode", "subset"),
            ("initial-letter", "missing"),
            ("all", "subset"),
            ("list-style-type", "subset"),
            ("list-style-image", "subset"),
            ("list-style-position", "subset"),
            ("list-style", "subset"),
            ("table-layout", "excluded"),
            ("-webkit-align-items", "excluded"),
            ("perspective", "subset"),
            ("transform-style", "subset"),
        ] {
            assert_eq!(properties.at(name).at("status").as_str(), Some(status), "{name}");
        }
        let catalog = report.at("catalog");
        for (kind, count) in [
            ("property", 843),
            ("selector", 162),
            ("at-rule", 55),
            ("function", 172),
            ("descriptor", 106),
            ("grammar", 531),
        ] {
            assert_eq!(
                catalog
                    .at("features")
                    .items()
                    .iter()
                    .filter(|v| v.at("kind").as_str() == Some(kind))
                    .count(),
                count
            );
        }
    }

    /// Every property a major browser ships is one Ruin supports, plans, leaves out on purpose, or lists as not
    /// supported yet, so `ruin check` never calls real CSS unknown.
    #[test]
    fn no_property_browsers_ship_is_unknown() {
        let baseline = json::parse(BASELINE).unwrap();
        let mut unknown: Vec<&str> = baseline
            .at("entries")
            .items()
            .iter()
            .filter(|e| e.at("kind").as_str() == Some("property"))
            .filter(|e| {
                ["chrome", "edge", "firefox", "safari"]
                    .iter()
                    .any(|b| e.at("support").at(b).as_str().is_some_and(|v| !v.is_empty()))
            })
            .filter_map(|e| e.at("name").as_str())
            .filter(|n| matches!(lookup(n), Err(DeclError::Unknown { .. })))
            .collect();
        unknown.sort_unstable();
        unknown.dedup();
        assert_eq!(unknown, ruin::style::props::NOT_YET);
    }

    /// `ruin spec` lists the units the audit says are supported, all of them and no others.
    #[test]
    fn the_spec_lists_every_supported_unit() {
        let audit = json::parse(AUDIT).unwrap();
        let mut audited: Vec<String> = audit
            .at("groups")
            .items()
            .iter()
            .filter(|g| g.at("kind").as_str() == Some("unit") && g.at("status").as_str() != Some("missing"))
            .flat_map(|g| g.at("names").items().iter().filter_map(|n| n.as_str()))
            .map(str::to_owned)
            .collect();
        let spec = json::parse(&ruin::spec_json()).unwrap();
        let mut listed: Vec<String> = spec
            .at("units")
            .items()
            .iter()
            .filter_map(|u| u.as_str()?.split(' ').next())
            .map(str::to_owned)
            .collect();
        audited.sort_unstable();
        listed.sort_unstable();
        assert_eq!(listed, audited);
    }

    #[test]
    fn audit_evidence_exists_and_nonstandard_properties_are_explained() {
        let audit = json::parse(AUDIT).unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for section in ["groups", "additions", "differences"] {
            for entry in audit.at(section).items() {
                let evidence = entry.at("evidence").as_str().unwrap();
                assert!(root.join(evidence).is_file(), "missing evidence: {evidence}");
            }
        }
        let catalog = json::parse(CATALOG).unwrap();
        for property in ruin::style::props::PROPERTIES {
            let standard = catalog
                .at("features")
                .items()
                .iter()
                .any(|v| v.at("kind").as_str() == Some("property") && v.at("name").as_str() == Some(property.name));
            if !standard {
                assert!(
                    audit
                        .at("additions")
                        .items()
                        .iter()
                        .any(|v| v.at("kind").as_str() == Some("property")
                            && v.at("name").as_str() == Some(property.name)),
                    "explain property outside pinned catalog: {}",
                    property.name
                );
            }
        }
    }
}
