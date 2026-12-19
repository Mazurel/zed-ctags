use zed_extension_api as zed;

type ErrorMessage = String;

pub struct CtagsLspLaunchConfig {
    pub arguments: Vec<String>,
    pub env: Vec<(String, String)>,
    pub binary_path: Option<String>,
}

fn append_filter_arguments(arguments: &mut Vec<String>, value: &zed::serde_json::Value) {
    let Some(settings) = value.as_object() else {
        return;
    };

    if let Some(respect) = settings.get("respect_gitignore").and_then(|v| v.as_bool()) {
        arguments.push(format!("--respect-gitignore={}", respect));
    }

    if let Some(dirs) = settings.get("ignored_dirs").and_then(|v| v.as_array()) {
        for dir in dirs {
            if let Some(dir) = dir.as_str().map(str::trim).filter(|dir| !dir.is_empty()) {
                arguments.push("--ignore-dir".to_string());
                arguments.push(dir.to_string());
            }
        }
    }

    if let Some(patterns) = settings.get("exclude_patterns").and_then(|v| v.as_array()) {
        for pattern in patterns {
            if let Some(pattern) = pattern.as_str().map(str::trim).filter(|p| !p.is_empty()) {
                arguments.push("--exclude-pattern".to_string());
                arguments.push(pattern.to_string());
            }
        }
    }
}

pub fn get_launch_config(worktree: &zed::Worktree) -> CtagsLspLaunchConfig {
    let mut config = CtagsLspLaunchConfig {
        arguments: Vec::new(),
        env: Vec::new(),
        binary_path: None,
    };

    let Ok(settings) = zed::settings::LspSettings::for_worktree("ctags-lsp", worktree) else {
        return config;
    };

    if let Some(value) = settings.settings.as_ref() {
        append_filter_arguments(&mut config.arguments, value);
    }
    if let Some(value) = settings.initialization_options.as_ref() {
        append_filter_arguments(&mut config.arguments, value);
    }

    if let Some(binary) = settings.binary {
        if let Some(path) = binary.path.filter(|path| !path.trim().is_empty()) {
            config.binary_path = Some(path);
        }
        if let Some(arguments) = binary.arguments {
            config.arguments.extend(arguments);
        }
        if let Some(env) = binary.env {
            config.env.extend(env);
        }
    }

    config
}

const CTAGS_LSP_FOLDER_NAME: &str = "ctags-lsp-project";
const CTAGS_LSP_BINARY_NAME: &str = "ctags-lsp";
const CTAGS_LSP_VERSION: &str = "v0.11.0";
const CTAGS_LSP_MIN_BINARY_SIZE: u64 = 1_000_000;

struct CtagsLspBinary {
    url: String,
    file_type: zed::DownloadedFileType,
}

fn get_ctags_lsp_binary_url() -> Result<CtagsLspBinary, ErrorMessage> {
    let (tarball, file_type) = match zed::current_platform() {
        (zed::Os::Linux, zed::Architecture::X8664) => (
            "ctags-lsp_Linux_x86_64.tar.gz",
            zed::DownloadedFileType::GzipTar,
        ),
        (zed::Os::Linux, zed::Architecture::Aarch64) => (
            "ctags-lsp_Linux_arm64.tar.gz",
            zed::DownloadedFileType::GzipTar,
        ),
        (zed::Os::Mac, zed::Architecture::X8664) => (
            "ctags-lsp_Darwin_x86_64.tar.gz",
            zed::DownloadedFileType::GzipTar,
        ),
        (zed::Os::Mac, zed::Architecture::Aarch64) => (
            "ctags-lsp_Darwin_arm64.tar.gz",
            zed::DownloadedFileType::GzipTar,
        ),
        (zed::Os::Windows, zed::Architecture::X8664) => {
            ("ctags-lsp_Windows_x86_64.zip", zed::DownloadedFileType::Zip)
        }
        (zed::Os::Windows, zed::Architecture::Aarch64) => {
            ("ctags-lsp_Windows_arm64.zip", zed::DownloadedFileType::Zip)
        }
        (os, arch) => Err(format!("Unsupported platform: {:?} {:?}", os, arch).to_string())?,
    };
    let url = format!(
        "https://github.com/netmute/ctags-lsp/releases/download/{}/{}",
        CTAGS_LSP_VERSION, tarball
    );
    println!("Downloading ctags lsp from {}", url);

    Ok(CtagsLspBinary {
        url: url.to_string(),
        file_type: file_type,
    })
}

fn is_windows() -> bool {
    matches!(zed::current_platform().0, zed::Os::Windows)
}

fn get_ctags_lsp_binary_name() -> String {
    // Windows requires the `.exe` suffix; Linux and macOS use the plain binary name.
    if is_windows() {
        format!("{}.exe", CTAGS_LSP_BINARY_NAME)
    } else {
        CTAGS_LSP_BINARY_NAME.to_string()
    }
}

pub fn get_ctags_lsp_binary_path() -> String {
    format!("{}/{}", CTAGS_LSP_FOLDER_NAME, get_ctags_lsp_binary_name())
}

pub fn binary_exists() -> bool {
    std::fs::metadata(get_ctags_lsp_binary_path())
        .map(|metadata| metadata.len() >= CTAGS_LSP_MIN_BINARY_SIZE)
        .unwrap_or(false)
}

pub fn download_ctags_lsp_binary() -> Result<(), ErrorMessage> {
    let lsp_binary = get_ctags_lsp_binary_url()?;
    let _ = std::fs::remove_dir_all(CTAGS_LSP_FOLDER_NAME);
    zed::download_file(&lsp_binary.url, CTAGS_LSP_FOLDER_NAME, lsp_binary.file_type)
        .map_err(|msg| format!("Error downloading ctags lsp: {}", msg))?;

    if !is_windows() {
        let binary_path = get_ctags_lsp_binary_path();
        zed::make_file_executable(&binary_path)
            .map_err(|msg| format!("Error making ctags lsp executable: {}", msg))?;
    }

    Ok(())
}
