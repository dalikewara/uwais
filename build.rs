fn main() {
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();

        res.set("ProductName", "Uwais");
        res.set("FileDescription", env!("CARGO_PKG_DESCRIPTION"));
        res.set("CompanyName", "Dali Kewara");
        res.set("LegalCopyright", "Copyright (c) 2024 Dali Kewara");
        res.set("OriginalFilename", "uwais.exe");

        res.compile().expect("failed to compile Windows resource");
    }
}
