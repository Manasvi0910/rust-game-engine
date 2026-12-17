use std::path::PathBuf;

fn main() {
    let lib_dir = PathBuf::from("../opengl_wrapper_lib");
    let c_source = lib_dir.join("opengl_wrapper_lib.c");

    println!("cargo:rerun-if-changed={}", c_source.display());
    println!(
        "cargo:rerun-if-changed={}",
        lib_dir.join("opengl_wrapper_lib.h").display()
    );

    let glfw = pkg_config::Config::new().probe("glfw3").expect(
        "glfw3 not found (install it, e.g. `brew install glfw` or `apt install libglfw3-dev`)",
    );

    let mut build = cc::Build::new();
    build
        .file(&c_source)
        .define("GL_SILENCE_DEPRECATION", None)
        .warnings(true);

    for include in &glfw.include_paths {
        build.include(include);
    }

    build.compile("openglwrapper");

    for link_path in &glfw.link_paths {
        println!("cargo:rustc-link-search=native={}", link_path.display());
    }
    for lib in &glfw.libs {
        println!("cargo:rustc-link-lib=dylib={}", lib);
    }

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    if target_os == "macos" {
        println!("cargo:rustc-link-lib=framework=OpenGL");
        println!("cargo:rustc-link-lib=framework=Cocoa");
        println!("cargo:rustc-link-lib=framework=IOKit");
    } else {
        println!("cargo:rustc-link-lib=dylib=GL");
    }
}
