//! Embeds the app icon and version info into the Windows executable.
//! On other platforms this does nothing (the window icon is set at runtime).

fn main() {
    println!("cargo:rerun-if-changed=assets/branding/app-icon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/branding/app-icon.ico");
        res.set("ProductName", "Pendulum Drift");
        res.set("FileDescription", "Pendulum Drift - generative ambient music machine");
        res.set("LegalCopyright", "MIT License");
        if let Err(e) = res.compile() {
            // never fail the build over an icon
            println!("cargo:warning=could not embed the Windows icon: {e}");
        }
    }
}
