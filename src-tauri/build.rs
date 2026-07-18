fn main() {
    // Tauri projects set this cfg on mobile targets; declare it so the
    // `unexpected_cfgs` lint does not fire on the `cfg_attr(mobile, ...)`
    // entry-point annotation in `lib.rs`.
    println!("cargo::rustc-check-cfg=cfg(mobile)");

    #[cfg(feature = "tauri")]
    tauri_build::build();
    validate_table("mcb-rating-mapping", "../docs/electrical/tables/mcb-rating-mapping.json");
    validate_table(
        "wire-size-calculation",
        "../docs/electrical/tables/wire-size-calculation.json",
    );
}

fn validate_table(name: &str, path: &str) {
    let content = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read {path}: {e}"));
    serde_json::from_str::<serde_json::Value>(&content)
        .unwrap_or_else(|e| panic!("Invalid {name} JSON: {e}"));
}
