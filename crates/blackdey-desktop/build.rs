fn main() {
    #[cfg(windows)]
    {
        let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
        if target_os == "windows" {
            let mut res = tauri_winres::WindowsResource::new();
            let ico = "../../assets/brand/icon.ico";
            if std::path::Path::new(ico).exists() {
                res.set_icon(ico);
            }
            res.set("ProductName", "Blackdey");
            res.set("FileDescription", "Blackdey Desktop VPN Client");
            res.set("CompanyName", "Blackdey");
            let _ = res.compile();
        }
    }
    println!("cargo:rerun-if-changed=../../assets/brand/icon.ico");
}
