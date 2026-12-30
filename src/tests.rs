use super::*;

const VENDORED: &str = "/project/vendor/bin/mago";
const GLOBAL: &str = "/usr/local/bin/mago";

fn output(status: i32, stdout: &str, stderr: &str) -> Output {
    Output { status: Some(status), stdout: stdout.into(), stderr: stderr.into() }
}

fn find(vendored: Option<&Output>, global: Option<&Output>) -> Result<String> {
    find_mago(
        VENDORED.to_owned(),
        || global.is_some().then(|| GLOBAL.to_owned()),
        |path| {
            let output = if path == VENDORED { vendored } else { global };
            output.cloned().ok_or_else(|| "No such file or directory (os error 2)".to_owned())
        },
    )
}

fn mago(version: &str) -> Output {
    output(0, &format!("mago {version}\n"), "")
}

#[test]
fn prefers_the_vendored_mago() {
    assert_eq!(find(Some(&mago("1.70.0")), Some(&mago("1.72.3"))).as_deref(), Ok(VENDORED));
    assert_eq!(find(Some(&mago("1.72.3")), None).as_deref(), Ok(VENDORED));
}

#[test]
fn falls_back_to_the_global_mago() {
    assert_eq!(find(None, Some(&mago("1.72.3"))).as_deref(), Ok(GLOBAL));
}

#[test]
fn fails_when_mago_is_not_installed() {
    let error = find(None, None).unwrap_err();
    assert!(error.starts_with("`/project/vendor/bin/mago` doesn't exist or can't run"), "{error}");
    assert!(error.contains("composer require --dev carthage-software/mago"), "{error}");
}

#[test]
fn an_old_vendored_mago_is_reported_even_when_the_global_one_is_new() {
    assert_eq!(
        find(Some(&mago("1.69.1")), Some(&mago("1.72.3"))).unwrap_err(),
        "`/project/vendor/bin/mago` is Mago 1.69.1, but the language server came with 1.70.0. \
         Run `composer update carthage-software/mago`."
    );
}

#[test]
fn an_old_global_mago_is_reported() {
    assert_eq!(
        find(None, Some(&mago("1.7.0"))).unwrap_err(),
        "`/usr/local/bin/mago` is Mago 1.7.0, but the language server came with 1.70.0. \
         Run `mago self-update`."
    );
}

#[test]
fn a_vendored_mago_that_cannot_run_is_reported() {
    let error =
        find(Some(&output(127, "", "env: php: No such file or directory\n")), Some(&mago("1.72.3"))).unwrap_err();
    assert_eq!(
        error,
        "`/project/vendor/bin/mago --version` printed this instead of a version: env: php: No such file or directory"
    );
}

#[test]
fn a_global_mago_that_cannot_start_is_reported() {
    let error = find_mago(VENDORED.to_owned(), || Some(GLOBAL.to_owned()), |_| Err("denied".to_owned())).unwrap_err();
    assert_eq!(error, "`/usr/local/bin/mago` didn't start: denied");
}

#[test]
fn the_version_is_found_after_php_notices() {
    let noisy = output(0, "\nDeprecated: something in autoload.php on line 3\nmago 1.72.3\n", "");
    assert_eq!(find(Some(&noisy), None).as_deref(), Ok(VENDORED));
}

#[test]
fn versions_are_compared_by_number() {
    for (line, version) in [
        ("mago 1.70.0", (1, 70, 0)),
        ("mago 1.70.0\r", (1, 70, 0)),
        ("mago 2.0.0-rc.8", (2, 0, 0)),
        ("mago 1.100.2+build.5", (1, 100, 2)),
    ] {
        assert_eq!(parse_version(line).map(|(_, version)| version), Some(version), "{line}");
    }

    for line in ["", "mago", "mago 1.70", "mago one.two.three", "imago 1.70.0", "PHP 8.5.12"] {
        assert_eq!(parse_version(line), None, "{line}");
    }

    assert!(find(Some(&mago("1.9.9")), None).is_err());
    assert!(find(Some(&mago("1.100.0")), None).is_ok());
    assert!(find(Some(&mago("2.0.0")), None).is_ok());
}

#[test]
fn the_config_goes_before_the_command() {
    let options = json!({ "config": "config/mago.toml", "hoverCodeLanguage": "php" });
    assert_eq!(
        arguments(Some(&options)),
        Ok(vec!["--config".into(), "config/mago.toml".into(), "language-server".into()])
    );
}

#[test]
fn the_config_is_optional() {
    for options in [None, Some(json!({})), Some(json!(null)), Some(json!({ "config": null }))] {
        assert_eq!(arguments(options.as_ref()), Ok(vec!["language-server".into()]), "{options:?}");
    }
}

#[test]
fn a_config_that_is_not_a_path_is_reported() {
    for config in [json!(true), json!(["config/mago.toml"]), json!("")] {
        let error = arguments(Some(&json!({ "config": config }))).unwrap_err();
        assert!(error.starts_with("`lsp.mago.initialization_options.config` must be the path"), "{error}");
    }
}

#[test]
fn the_vendored_path_follows_the_platform() {
    assert_eq!(vendored_path("/project", "vendor/bin", Os::Mac), VENDORED);
    assert_eq!(vendored_path("/project", "./tools/", Os::Linux), "/project/./tools/mago");
    assert_eq!(vendored_path(r"C:\project", "vendor/bin", Os::Windows), r"C:\project\vendor\bin\mago.bat");
}

#[test]
fn the_composer_bin_directory_is_respected() {
    for (composer, expected) in [
        ("", "vendor/bin"),
        ("{ not json", "vendor/bin"),
        ("[]", "vendor/bin"),
        (r#"{"config": {"sort-packages": true}}"#, "vendor/bin"),
        (r#"{"config": {"bin-dir": "bin"}}"#, "bin"),
        (r#"{"config": {"vendor-dir": "lib"}}"#, "lib/bin"),
        (r#"{"config": {"vendor-dir": "lib", "bin-dir": "{$vendor-dir}/tools"}}"#, "lib/tools"),
        (r#"{"config": {"bin-dir": 3}}"#, "vendor/bin"),
    ] {
        assert_eq!(bin_dir(composer), expected, "{composer}");
    }
}
