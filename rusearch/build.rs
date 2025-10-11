use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    // Copy plugins and themes to target directory
    copy_resources();

    // Only hide console in release mode
    #[cfg(windows)]
    {
        if std::env::var("PROFILE").unwrap_or_default() == "release" {
            // In release builds, hide console window
            let mut res = winres::WindowsResource::new();
            res.set_manifest(
                r#"
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false" />
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>
"#,
            );
            res.compile().ok();
        }
        // In debug builds, console will be visible automatically
    }
}

fn copy_resources() {
    // Get the target directory directly
    let target_dir = std::env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_default().join("target"))
        .join(std::env::var("PROFILE").unwrap_or_default());

    // Copy plugins directory
    let src_plugins = Path::new("src/plugins");
    let dst_plugins = target_dir.join("plugins");

    if src_plugins.exists() {
        println!("cargo:rerun-if-changed=src/plugins");
        copy_dir_recursive(src_plugins, &dst_plugins).unwrap_or_else(|e| {
            println!("cargo:warning=Failed to copy plugins: {}", e);
        });
        println!("cargo:warning=Copied plugins to: {:?}", dst_plugins);
    }

    // Copy themes directory
    let src_themes = Path::new("src/themes");
    let dst_themes = target_dir.join("themes");

    if src_themes.exists() {
        println!("cargo:rerun-if-changed=src/themes");
        copy_dir_recursive(src_themes, &dst_themes).unwrap_or_else(|e| {
            println!("cargo:warning=Failed to copy themes: {}", e);
        });
        println!("cargo:warning=Copied themes to: {:?}", dst_themes);
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}
