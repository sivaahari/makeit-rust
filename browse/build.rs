fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        println!("cargo:rustc-link-lib=advapi32");
        let mut res = winres::WindowsResource::new();
        res.set_icon("../assets/icons/fastBrowse.ico");
        res.compile().expect("failed to compile Windows icon resource");
    }
}
