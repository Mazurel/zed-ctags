use zed_extension_api::{self as zed, settings::LspSettings};

mod ctags_lsp;

const SERVER_ID: &str = "ctags-lsp";

struct CtagsExtension {}

/// Maps the `settings` object from the Zed configuration to ctags-lsp flags.
fn args_from_settings(settings: &serde_json::Value) -> Vec<String> {
    let mut args = Vec::new();
    for (key, flag) in [
        ("tagfile", "--tagfile"),
        ("languages", "--languages"),
        ("ctags_bin", "--ctags-bin"),
    ] {
        if let Some(value) = settings.get(key).and_then(|v| v.as_str()) {
            args.push(format!("{}={}", flag, value));
        }
    }
    if let Some(jobs) = settings.get("jobs").and_then(|v| v.as_u64()) {
        args.push(format!("--jobs={}", jobs));
    }
    args
}

impl zed::Extension for CtagsExtension {
    fn new() -> Self {
        Self {}
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let lsp_settings = LspSettings::for_worktree(SERVER_ID, worktree).unwrap_or_default();
        let binary_settings = lsp_settings.binary.as_ref();

        // `binary.arguments` is passed through verbatim and takes precedence.
        let args = binary_settings
            .and_then(|binary| binary.arguments.clone())
            .or_else(|| lsp_settings.settings.as_ref().map(args_from_settings))
            .unwrap_or_default();

        // A user-supplied binary skips the download.
        if let Some(path) = binary_settings.and_then(|binary| binary.path.clone()) {
            return Ok(zed::Command {
                command: path,
                args,
                env: vec![],
            });
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::Downloading,
        );

        ctags_lsp::download_ctags_lsp_binary().map_err(|msg| {
            let err_msg = format!("Error downloading ctags lsp: {}", msg);
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Failed(err_msg.clone()),
            );
            err_msg
        })?;

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::None,
        );

        Ok(zed::Command {
            command: ctags_lsp::get_ctags_lsp_binary_path(),
            args,
            env: vec![],
        })
    }
}

zed::register_extension!(CtagsExtension);
