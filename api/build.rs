fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // Windows only: link libpq from a local PostgreSQL install (16-18).
    #[cfg(target_os = "windows")]
    {
        use std::env;
        use std::fs;
        use std::path::{Path, PathBuf};

        let candidates = [
            r"C:\Program Files\PostgreSQL\17",
            r"C:\Program Files\PostgreSQL\18",
            r"C:\Program Files\PostgreSQL\16",
        ];
        for pg_dir in candidates {
            let lib_path = Path::new(pg_dir).join("lib");
            let bin_path = Path::new(pg_dir).join("bin");
            if lib_path.join("libpq.lib").exists() {
                println!("cargo:rustc-link-search=native={}", lib_path.display());

                // Automatically copy runtime DLLs to target folder so cargo run, cargo test, and binaries always work
                if let Ok(out_dir) = env::var("OUT_DIR") {
                    let out_path = PathBuf::from(out_dir);
                    if let Some(target_dir) = out_path.ancestors().nth(3) {
                        if let Ok(entries) = fs::read_dir(&bin_path) {
                            for entry in entries.flatten() {
                                let path = entry.path();
                                if path.extension().and_then(|s| s.to_str()) == Some("dll") {
                                    if let Some(file_name) = path.file_name() {
                                        let dest = target_dir.join(file_name);
                                        let _ = fs::copy(&path, &dest);
                                    }
                                }
                            }
                        }
                    }
                }
                break;
            }
        }
    }
}
