use std::{env, fs, path::PathBuf};

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-env-changed=OFFING_REPLAY_EBB_DATA");
    println!("cargo:rustc-check-cfg=cfg(offing_replay_data)");
    if let Some(source) = env::var_os("OFFING_REPLAY_EBB_DATA") {
        let source = fs::canonicalize(source)?;
        let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"));
        println!("cargo:rerun-if-changed={}", source.display());
        fs::copy(source, output.join("ebb-replay.json"))?;
        println!("cargo:rustc-cfg=offing_replay_data");
    }
    Ok(())
}
