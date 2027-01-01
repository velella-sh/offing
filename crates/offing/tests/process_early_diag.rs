use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use serde_json::{Value, json};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "offing-early-diag-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_node_json(script: &str, dir: &PathBuf) -> Value {
    let output = std::process::Command::new("node")
        .args([
            "--experimental-strip-types",
            "--input-type=module",
            "-e",
            script,
        ])
        .current_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .env("DIAG_DIR", dir)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "node failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn markers(dir: &PathBuf) -> Value {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    json!(names)
}

#[test]
fn process_early_exit_diag() {
    let variants = [
        ("inherit", "['ignore','inherit','inherit']"),
        ("fds", "['ignore',1,2]"),
        ("streams", "['ignore',process.stdout,process.stderr]"),
    ];
    let mut results = Vec::new();
    for (name, stdio) in variants {
        let parent = format!(
            "const {{spawn}}=require('child_process');const fs=require('fs');\
const dir=process.env.DIAG_DIR;\
const child=spawn(process.execPath,['-e',process.env.CHILD_SCRIPT],{{stdio:{stdio}}});\
child.on('error',e=>fs.writeFileSync(dir+'/spawn-error.txt',String(e)));\
child.unref();fs.writeFileSync(dir+'/parent-exit.txt','0');process.exit(0);"
        );
        let child = "const fs=require('fs');const dir=process.env.DIAG_DIR;\
fs.writeFileSync(dir+'/child-start.txt','started');\
process.stdout.write('child-stdout\\n');process.stderr.write('child-stderr\\n');\
setTimeout(()=>{fs.writeFileSync(dir+'/child-end.txt','ended');process.exit(0)},2000);";
        let dir = temp_dir(name);
        let started = Instant::now();
        let output = offing::port::agent_drivers::process::run_process(
            "node",
            &["-e".into(), parent.clone()],
            &json!({
                "cwd": dir.to_string_lossy(),
                "timeoutMs": 500,
                "env": {"DIAG_DIR": dir.to_string_lossy(), "CHILD_SCRIPT": child}
            }),
            false,
        )
        .unwrap();
        let elapsed = started.elapsed().as_millis();
        let rust_markers = markers(&dir);

        let ts_dir = temp_dir(&format!("{name}-ts"));
        let ts_parent = serde_json::to_string(&parent).unwrap();
        let ts_child = serde_json::to_string(&child).unwrap();
        let script = format!(
            "import {{runProcess}} from './src/agent-drivers/process.ts';\
import {{performance}} from 'node:perf_hooks';\
const started=performance.now();\
const dir=process.env.DIAG_DIR;\
const output=await runProcess(process.execPath,['-e',{ts_parent}],{{cwd:dir,timeoutMs:500,env:{{...process.env,DIAG_DIR:dir,CHILD_SCRIPT:{ts_child}}}}});\
console.log(JSON.stringify({{elapsedMs:Math.round(performance.now()-started),output}}));"
        );
        let ts = run_node_json(&script, &ts_dir);
        let ts_markers = markers(&ts_dir);
        results.push(json!({
            "variant": name,
            "rust": {"elapsedMs": elapsed, "output": output, "markers": rust_markers},
            "typescript": {"result": ts, "markers": ts_markers}
        }));
    }
    panic!("{}", serde_json::to_string(&results).unwrap());
}
