// The `cause` command is not part of the public package yet. Build it only where its source is present.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(cause)");
    println!("cargo:rerun-if-changed=src");
    if std::path::Path::new("src/cause.rs").exists() {
        println!("cargo:rustc-cfg=cause");
    }
}
