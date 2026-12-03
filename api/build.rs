fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    embed_migrations();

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

/// Embeds every `migrations/V*.sql` file into the binaries (same as SKY). Writes
/// `$OUT_DIR/migrations.rs` with `MIGRATIONS: &[(version, sql)]` sorted by file name,
/// which `utils::migrate` includes.
fn embed_migrations() {
    use std::env;
    use std::fs;
    use std::path::Path;

    println!("cargo:rerun-if-changed=migrations");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest_path = Path::new(&out_dir).join("migrations.rs");
    let migrations_dir = Path::new("migrations");

    let mut entries: Vec<(String, String)> = Vec::new();
    if migrations_dir.is_dir() {
        for entry in fs::read_dir(migrations_dir).expect("read migrations directory") {
            let path = entry.expect("read migration entry").path();
            if path.extension().and_then(|s| s.to_str()) != Some("sql") {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let abs = fs::canonicalize(&path).expect("canonicalize migration path");
                entries.push((stem.to_string(), abs.to_string_lossy().replace('\\', "/")));
            }
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut code = String::from("const MIGRATIONS: &[(&str, &str)] = &[\n");
    for (version, path) in entries {
        code.push_str(&format!("    ({version:?}, include_str!({path:?})),\n"));
    }
    code.push_str("];\n");
    fs::write(&dest_path, code).expect("write generated migrations.rs");
}
