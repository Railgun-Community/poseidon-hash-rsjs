fn main() {
    // build.rs is compiled for the host, so check the target OS at runtime
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        link_android_libnode();
        return;
    }

    configure_host();
}

// On Android, Node-API symbols live in nodejs-mobile's libnode.so rather than in
// the executable that loads the addon, so the addon has to link against it.
// nodejs-mobile sets npm_config_nodedir to its libnode directory when it builds
// native modules, with the libraries in bin/<android abi>/libnode.so.
fn link_android_libnode() {
    use std::env;
    use std::path::PathBuf;

    println!("cargo:rerun-if-env-changed=npm_config_nodedir");
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    let android_abi = match target_arch.as_str() {
        "arm" => "armeabi-v7a",
        "aarch64" => "arm64-v8a",
        "x86_64" => "x86_64",
        other => panic!("unsupported Android target architecture: {}", other),
    };
    let nodedir = env::var("npm_config_nodedir")
        .expect("npm_config_nodedir must point to nodejs-mobile's libnode directory");
    let lib_dir = PathBuf::from(nodedir).join("bin").join(android_abi);
    if !lib_dir.join("libnode.so").is_file() {
        panic!("libnode.so not found in {}", lib_dir.display());
    }

    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=dylib=node");
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
fn configure_host() {
    // Linux and derivatives don't need anything special
}

#[cfg(target_os = "macos")]
fn configure_host() {
    node_bindgen::build::configure();
}

#[cfg(target_os = "windows")]
fn configure_host() {
    // All of this was copied from nj-build/src/lib.rs because calling
    // node_bindgen::build::configure() seems to have no effect on Windows.
    use http_req::request;
    use std::env::temp_dir;
    use std::fs::{remove_file, File};
    use std::process::Command;

    let node_full_version =
        String::from_utf8(Command::new("node").arg("-v").output().unwrap().stdout)
            .unwrap()
            .trim_end()
            .to_string();

    let tmp_dir = temp_dir();
    let temp_lib = tmp_dir
        .clone()
        .join(format!("node-{}.lib", node_full_version.trim_end()));

    if !temp_lib.exists() {
        let lib_file_download_url = format!(
            "https://nodejs.org/dist/{}/win-x64/node.lib",
            node_full_version
        );

        println!(
            "downloading nodejs: {} to: {:#?}",
            lib_file_download_url, temp_lib
        );

        let mut node_lib_file = File::create(&temp_lib).unwrap();
        if let Err(err) = request::get(&lib_file_download_url, &mut node_lib_file) {
            if temp_lib.exists() {
                if let Err(err) = remove_file(&temp_lib) {
                    eprintln!("Fail to remove {:#?} due error: {}", temp_lib, err);
                }
            }
            panic!("Download node.lib file failed with: {}", err);
        };
    }

    println!(
        "cargo:rustc-link-lib={}",
        &temp_lib.file_stem().unwrap().to_str().unwrap()
    );
    println!("cargo:rustc-link-search={}", tmp_dir.to_str().unwrap());

}
