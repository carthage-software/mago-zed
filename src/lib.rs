mod labels;

use zed_extension_api::lsp::{Completion, Symbol};
use zed_extension_api::process::{Command, Output};
use zed_extension_api::serde_json::{self, Value, json};
use zed_extension_api::settings::LspSettings;
use zed_extension_api::{self as zed, CodeLabel, LanguageServerId, Os, Result, Worktree};

type Version = (u32, u32, u32);

const FIRST_VERSION_WITH_SERVER: Version = (1, 70, 0);

struct MagoExtension;

impl zed::Extension for MagoExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(&mut self, id: &LanguageServerId, worktree: &Worktree) -> Result<zed::Command> {
        let options = LspSettings::for_worktree(id.as_ref(), worktree)?.initialization_options;
        let args = arguments(options.as_ref())?;
        let composer = worktree.read_text_file("composer.json").unwrap_or_default();

        Ok(zed::Command {
            args,
            command: find_mago(
                vendored_path(&worktree.root_path(), &bin_dir(&composer), zed::current_platform().0),
                || worktree.which("mago"),
                |path| Command::new(path).arg("--version").envs(worktree.shell_env()).output(),
            )?,
            env: Vec::new(),
        })
    }

    fn language_server_initialization_options(&mut self, _: &LanguageServerId, _: &Worktree) -> Result<Option<Value>> {
        Ok(Some(json!({ "hoverCodeLanguage": "php_only" })))
    }

    fn label_for_completion(&self, _: &LanguageServerId, completion: Completion) -> Option<CodeLabel> {
        let namespace = completion.label_details.and_then(|details| details.description).unwrap_or_default();

        labels::completion(&completion.label, completion.kind?, &completion.detail.unwrap_or_default(), &namespace)
    }

    fn label_for_symbol(&self, _: &LanguageServerId, symbol: Symbol) -> Option<CodeLabel> {
        labels::symbol(&symbol)
    }
}

fn arguments(options: Option<&Value>) -> Result<Vec<String>> {
    let server = "language-server".to_owned();
    match options.and_then(|options| options.get("config")) {
        None | Some(Value::Null) => Ok(vec![server]),
        Some(Value::String(path)) if !path.is_empty() => Ok(vec!["--config".to_owned(), path.clone(), server]),
        Some(other) => Err(format!(
            "`lsp.mago.initialization_options.config` must be the path to your Mago configuration file, but it's `{other}`."
        )),
    }
}

fn bin_dir(composer: &str) -> String {
    let composer: Value = serde_json::from_str(composer).unwrap_or_default();
    let config = |key: &str| composer["config"][key].as_str();

    config("bin-dir").unwrap_or("{$vendor-dir}/bin").replace("{$vendor-dir}", config("vendor-dir").unwrap_or("vendor"))
}

fn vendored_path(root: &str, bin_dir: &str, os: Os) -> String {
    let bin_dir = bin_dir.trim_matches('/');
    match os {
        Os::Windows => format!(r"{root}\{}\mago.bat", bin_dir.replace('/', r"\")),
        Os::Mac | Os::Linux => format!("{root}/{bin_dir}/mago"),
    }
}

fn find_mago(
    vendored: String,
    global: impl FnOnce() -> Option<String>,
    run: impl Fn(&str) -> Result<Output>,
) -> Result<String> {
    let (mago, output, update) = if let Ok(output) = run(&vendored) {
        (vendored, output, "composer update carthage-software/mago")
    } else {
        let mago = global().ok_or_else(|| {
            format!(
                "`{vendored}` doesn't exist or can't run, and there's no `mago` on your PATH. \
                 Install Mago with `composer require --dev carthage-software/mago`, or see \
                 https://mago.carthage.software/latest/en/guide/installation/"
            )
        })?;
        let output = run(&mago).map_err(|error| format!("`{mago}` didn't start: {error}"))?;
        (mago, output, "mago self-update")
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let Some((name, version)) = stdout.lines().find_map(parse_version) else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "`{mago} --version` printed this instead of a version: {}{}",
            stdout.trim(),
            stderr.trim()
        ));
    };

    if version < FIRST_VERSION_WITH_SERVER {
        let (major, minor, patch) = FIRST_VERSION_WITH_SERVER;
        return Err(format!(
            "`{mago}` is Mago {name}, but the language server came with {major}.{minor}.{patch}. Run `{update}`."
        ));
    }

    Ok(mago)
}

fn parse_version(line: &str) -> Option<(&str, Version)> {
    let name = line.trim().strip_prefix("mago ")?;
    let mut numbers = name.split(['-', '+']).next()?.split('.').map(|number| number.parse().ok());
    Some((name, (numbers.next()??, numbers.next()??, numbers.next()??)))
}

zed::register_extension!(MagoExtension);

#[cfg(test)]
mod tests;
