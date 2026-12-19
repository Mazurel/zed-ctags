use zed_extension_api as zed;

mod ctags_lsp;

struct CtagsExtension {}

impl zed::Extension for CtagsExtension {
    fn new() -> Self {
        Self {}
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed_extension_api::LanguageServerId,
        worktree: &zed_extension_api::Worktree,
    ) -> zed_extension_api::Result<zed_extension_api::Command> {
        let launch_config = ctags_lsp::get_launch_config(worktree);

        if let Some(command) = launch_config.binary_path {
            return Ok(zed::Command {
                command,
                args: launch_config.arguments,
                env: launch_config.env,
            });
        }

        if !ctags_lsp::binary_exists() {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            if let Err(msg) = ctags_lsp::download_ctags_lsp_binary() {
                let err_msg = format!("Error downloading ctags lsp: {}", msg);
                zed::set_language_server_installation_status(
                    language_server_id,
                    &zed::LanguageServerInstallationStatus::Failed(err_msg.clone()),
                );
                return Err(err_msg);
            }

            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::None,
            );
        }

        Ok(zed::Command {
            command: ctags_lsp::get_ctags_lsp_binary_path(),
            args: launch_config.arguments,
            env: launch_config.env,
        })
    }
}

zed::register_extension!(CtagsExtension);
