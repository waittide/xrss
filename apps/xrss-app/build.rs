use std::path::Path;

fn emit_rerun_recursive(dir: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            emit_rerun_recursive(&path);
        } else {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}

fn main() {
    let dist_dir = Path::new("../../web/dist-client");
    if dist_dir.exists() {
        emit_rerun_recursive(dist_dir);
    } else {
        println!("cargo:rerun-if-changed=../../web/dist-client");
    }
    tauri_build::build();
}
