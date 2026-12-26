include!("build_support/process.rs");

#[path = "build_support/windows_resources.rs"]
mod windows_resources;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(coverage)");
    emit_build_metadata();
    match std::env::var("CARGO_CFG_TARGET_OS")
        .expect("Cargo target OS")
        .as_str()
    {
        "macos" => compile_macos(),
        "windows" => compile_windows(),
        _ => {}
    }
}

fn command_text(program: &str, args: &[&str]) -> std::io::Result<String> {
    let output = create_build_command(program).args(args).output()?;
    if !output.status.success() {
        return Err(std::io::Error::other(format!(
            "{program}: {}",
            output.status
        )));
    }
    let text = String::from_utf8(output.stdout).map_err(std::io::Error::other)?;
    Ok(text.trim().to_owned())
}

fn emit_build_metadata() {
    let compiler = std::env::var("RUSTC").expect("Cargo compiler");
    let version = command_text(&compiler, &["--version"]).expect("read Cargo compiler version");
    println!("cargo:rustc-env=KATANA_RUSTC_VERSION={version}");
    let profile = std::env::var("PROFILE").expect("Cargo build profile");
    let build = match command_text("git", &["rev-parse", "--short", "HEAD"]) {
        Ok(hash) => format!("{profile}-{hash}"),
        Err(error) => {
            /* WHY: Gitの履歴を含まない配布ソースでもビルドできるようにする。 */
            println!("cargo:warning=Git revision unavailable: {error}");
            profile
        }
    };
    println!("cargo:rustc-env=KATANA_BUILD={build}");
}

fn compile_macos() {
    println!("cargo:rerun-if-changed=src/macos_menu.m");
    println!("cargo:rerun-if-changed=src/macos_menu_common.m");
    println!("cargo:rerun-if-changed=src/macos_menu_clipboard.m");
    println!("cargo:rerun-if-changed=src/macos_menu_builder.m");
    println!("cargo:rerun-if-changed=src/macos_menu_shortcuts.m");
    println!("cargo:rerun-if-changed=src/macos_menu_language.m");
    println!("cargo:rerun-if-changed=src/macos_menu_updates.m");
    println!("cargo:rerun-if-changed=Info.plist");

    cc::Build::new()
        .file("src/macos_menu.m")
        .flag("-fobjc-arc")
        .compile("macos_menu");

    println!("cargo:rustc-link-lib=framework=Cocoa");
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!(
        "cargo:rustc-link-arg=-Wl,-sectcreate,__TEXT,__info_plist,{}/Info.plist",
        manifest_dir
    );
}

fn compile_windows() {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    println!("cargo:rerun-if-changed=windows.manifest");
    let mut res = winres::WindowsResource::new();
    res.set_icon("../../assets/icon.ico");
    /* WHY: 名前で読み込むsubclass APIにはCommon Controls v6の有効化が必要。 */
    res.set_manifest_file("windows.manifest");
    windows_resources::WindowsResources::compile(&res)
        .expect("Windows resources and Common Controls v6 manifest must compile");
}
