use std::path::Path;
use topcoat_ui::Registry;

#[test]
fn demo_uses_registry_sources() {
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let registry = Registry::load(library).unwrap();
    let modules = include_str!("../src/components.rs");
    for name in registry.names() {
        let component = registry.get(name).unwrap();
        let file = component.file_name();
        assert!(modules.contains(&format!(
            r#"#[path = "../../components/{file}"]
pub mod {name};"#
        )));
    }
}
