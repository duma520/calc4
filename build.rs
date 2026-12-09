use std::path::PathBuf;
use std::process::Command;

fn main() {
    // 只在 Windows 上嵌图标；其它平台跳过（本项目只针对 Windows）
    let target = std::env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") {
        return;
    }

    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let ico = manifest.join("assets").join("icon.ico");
    if !ico.is_file() {
        println!("cargo:warning=缺少 assets/icon.ico，本次不嵌 exe 图标");
        return;
    }

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("calc4.rc");
    let res_path = out_dir.join("calc4.res");

    // 1) 生成 .rc（用 python 写，避免在 build.rs 里拼大段中文字符串）
    let py = find_python();
    let rc_maker = manifest.join("tools").join("make_rc.py");
    let st = Command::new(&py)
        .arg(&rc_maker)
        .arg(&ico)
        .arg(&rc_path)
        .arg(env!("CARGO_PKG_VERSION"))
        .output();
    match st {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            println!(
                "cargo:warning=make_rc.py 失败，跳过图标: {}",
                String::from_utf8_lossy(&o.stderr)
            );
            return;
        }
        Err(e) => {
            println!("cargo:warning=找不到 python，跳过 exe 图标: {e}");
            return;
        }
    }

    // 2) windres 编成 .res
    let windres = find_windres();
    let Some(windres) = windres else {
        println!("cargo:warning=找不到 windres，跳过 exe 图标（窗口图标不受影响）");
        return;
    };
    let out = Command::new(&windres)
        .arg("-i")
        .arg(&rc_path)
        .arg("-o")
        .arg(&res_path)
        .arg("--input-format=rc")
        .arg("--output-format=coff")
        .output();
    match out {
        Ok(o) if o.status.success() => {
            // 3) 交给链接器
            println!("cargo:rustc-link-arg={}", res_path.display());
        }
        Ok(o) => println!(
            "cargo:warning=windres 失败，跳过 exe 图标: {}",
            String::from_utf8_lossy(&o.stderr)
        ),
        Err(e) => println!("cargo:warning=windres 执行失败，跳过 exe 图标: {e}"),
    }

    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=tools/make_rc.py");
}

fn find_python() -> String {
    // 优先环境变量里的 python（用户规则：优先用环境变量配置的解释器）
    if let Ok(p) = std::env::var("PYTHON") {
        return p;
    }
    for cand in ["python", "python3"] {
        if Command::new(cand).arg("--version").output().is_ok() {
            return cand.to_string();
        }
    }
    "python".to_string()
}

fn find_windres() -> Option<PathBuf> {
    // 优先 PATH（可移植，不绑定任何一台机器的安装位置）
    if Command::new("windres").arg("--version").output().is_ok() {
        return Some(PathBuf::from("windres"));
    }
    // 兜底：GNU 工具链在 Windows 上的常见安装位置。
    // 用 MSYS2_PREFIX / MINGW_PREFIX 环境变量引导，比硬编码某台机器的盘符更通用。
    let mut candidates: Vec<PathBuf> = Vec::new();
    for var in ["MSYS2_PREFIX", "MINGW_PREFIX"] {
        if let Ok(prefix) = std::env::var(var) {
            candidates.push(PathBuf::from(prefix).join("bin/windres.exe"));
        }
    }
    for root in ["C:\\msys64", "C:\\msys32"] {
        candidates.push(PathBuf::from(root).join("mingw64/bin/windres.exe"));
        candidates.push(PathBuf::from(root).join("mingw32/bin/windres.exe"));
    }
    for p in candidates {
        if p.is_file() {
            return Some(p);
        }
    }
    None
}
