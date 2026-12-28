//! Argument parsing for rewget
//!
//! Separates --rewget-* flags from wget arguments while preserving order.

use anyhow::{anyhow, Result};
use rewget_core::{Config, DaemonMode, Engine, FetchStage};

/// Parsed command-line arguments
#[derive(Debug)]
pub struct Args {
    /// rewget configuration from parsed flags
    pub config: Config,

    /// Command to execute
    pub command: Command,

    /// Arguments to pass to wget (non-rewget flags)
    pub wget_args: Vec<String>,

    /// Notes about deprecated environment variable names, shown with
    /// --rewget-debug
    pub env_notes: Vec<String>,
}

/// Command to execute
#[derive(Debug)]
pub enum Command {
    /// Run wget with the given arguments
    Run,
    /// Print version and exit
    Version,
    /// Print help and exit
    Help,
    /// Clear stage cache and exit
    ClearCache,
    /// List available profiles and exit
    ListProfiles,
    /// Update profiles and exit (with optional URL)
    UpdateProfiles {
        url: Option<String>,
        no_verify: bool,
    },
    /// Download Chromium and exit
    DownloadChromium,
    /// Print Chromium path and exit
    ChromiumPath,
    /// Verify a profile and exit
    VerifyProfile(String),
    /// Generate shell completions
    GenerateCompletions(String),
}

impl Args {
    /// Parse command-line arguments
    pub fn parse(args: Vec<String>) -> Result<Self> {
        let mut config = Config::default();
        let mut command = Command::Run;
        let mut wget_args = Vec::new();

        // Track profile update options
        let mut profile_url: Option<String> = None;
        let mut profile_no_verify = false;
        let mut is_update_profiles = false;

        // Check environment for engine (RWGET_ENGINE is the deprecated name)
        let mut env_notes = Vec::new();
        if let Some(engine) = rewget_core::read_env_with_alias("REWGET_ENGINE", "RWGET_ENGINE") {
            config.engine = engine.value.parse::<Engine>()?;
            env_notes.extend(engine.deprecation_note());
        }

        // Skip program name
        let args: Vec<&str> = args.iter().skip(1).map(|s| s.as_str()).collect();

        let mut i = 0;
        while i < args.len() {
            let arg = args[i];

            if arg.starts_with("--rewget-") {
                // Parse rewget-specific flags
                if let Some((key, mut value)) = parse_rewget_flag(arg) {
                    if value.is_none() && flag_takes_value(key) {
                        if let Some(next) = args.get(i + 1) {
                            if !next.starts_with("--rewget-") {
                                value = Some(*next);
                                i += 1;
                            }
                        }
                    }
                    match key {
                        "no-fallback" => config.no_fallback = true,
                        "quiet" => config.quiet = true,
                        "debug" => config.debug = true,
                        "no-body-detection" => config.body_detection = false,
                        "no-cache" => config.no_cache = true,
                        "js" => config.fallback_stage = FetchStage::Preflight,
                        "version" => command = Command::Version,
                        "help" => command = Command::Help,
                        "clear-cache" => command = Command::ClearCache,
                        "list-profiles" => command = Command::ListProfiles,
                        "update-profiles" => is_update_profiles = true,
                        "download-chromium" => command = Command::DownloadChromium,
                        "chromium-path" => command = Command::ChromiumPath,
                        "profile-url" => {
                            let v = value
                                .ok_or_else(|| anyhow!("--rewget-profile-url requires a value"))?;
                            profile_url = Some(v.to_string());
                        }
                        "no-verify" => profile_no_verify = true,

                        "engine" => {
                            let v =
                                value.ok_or_else(|| anyhow!("--rewget-engine requires a value"))?;
                            config.engine = v.parse::<Engine>()?;
                        }

                        "fallback-codes" => {
                            let v = value.ok_or_else(|| {
                                anyhow!("--rewget-fallback-codes requires a value")
                            })?;
                            config.fallback_codes = parse_codes(v)?;
                            config.fallback_codes_from_cli = true;
                        }

                        "fallback-stage" => {
                            let v = value.ok_or_else(|| {
                                anyhow!("--rewget-fallback-stage requires a value")
                            })?;
                            let stage_num: u8 =
                                v.parse().map_err(|_| anyhow!("Invalid stage: {}", v))?;
                            config.fallback_stage = FetchStage::try_from(stage_num)
                                .map_err(|_| anyhow!("Stage must be 1, 2, or 3"))?;
                        }

                        "fallback-patterns" => {
                            let _v = value.ok_or_else(|| {
                                anyhow!("--rewget-fallback-patterns requires a value")
                            })?;
                            // TODO: Store custom patterns
                        }

                        "profile" => {
                            let v = value
                                .ok_or_else(|| anyhow!("--rewget-profile requires a value"))?;
                            config.profile = Some(v.to_string());
                        }

                        "daemon" => {
                            let v =
                                value.ok_or_else(|| anyhow!("--rewget-daemon requires a value"))?;
                            config.daemon_mode = v.parse::<DaemonMode>().map_err(|_| {
                                anyhow!("Invalid daemon mode: {}. Use auto, on, or off", v)
                            })?;
                        }

                        "timeout-stage1" => {
                            let v = value.ok_or_else(|| {
                                anyhow!("--rewget-timeout-stage1 requires a value")
                            })?;
                            config.timeout_stage1 =
                                Some(v.parse().map_err(|_| anyhow!("Invalid timeout: {}", v))?);
                        }

                        "timeout-stage2" => {
                            let v = value.ok_or_else(|| {
                                anyhow!("--rewget-timeout-stage2 requires a value")
                            })?;
                            config.timeout_stage2 =
                                v.parse().map_err(|_| anyhow!("Invalid timeout: {}", v))?;
                        }

                        "timeout-stage3" => {
                            let v = value.ok_or_else(|| {
                                anyhow!("--rewget-timeout-stage3 requires a value")
                            })?;
                            config.timeout_stage3 =
                                v.parse().map_err(|_| anyhow!("Invalid timeout: {}", v))?;
                        }

                        "js-wait" => {
                            let v = value
                                .ok_or_else(|| anyhow!("--rewget-js-wait requires a value"))?;
                            config.js_wait = Some(v.to_string());
                        }

                        "verify-profile" => {
                            let v = value.ok_or_else(|| {
                                anyhow!("--rewget-verify-profile requires a value")
                            })?;
                            command = Command::VerifyProfile(v.to_string());
                        }

                        "completions" => {
                            let v = value.ok_or_else(|| anyhow!("--rewget-completions requires a shell name (bash, zsh, fish, powershell)"))?;
                            command = Command::GenerateCompletions(v.to_string());
                        }

                        _ => {
                            return Err(anyhow!("Unknown rewget option: --rewget-{}", key));
                        }
                    }
                }
            } else {
                // Pass through to wget
                wget_args.push(arg.to_string());
            }

            i += 1;
        }

        // Build UpdateProfiles command if requested
        if is_update_profiles {
            command = Command::UpdateProfiles {
                url: profile_url,
                no_verify: profile_no_verify,
            };
        }

        Ok(Args {
            config,
            command,
            wget_args,
            env_notes,
        })
    }
}

/// Parse an --rewget-* flag into (key, optional_value)
fn parse_rewget_flag(arg: &str) -> Option<(&str, Option<&str>)> {
    let without_prefix = arg.strip_prefix("--rewget-")?;

    if let Some((key, value)) = without_prefix.split_once('=') {
        Some((key, Some(value)))
    } else {
        Some((without_prefix, None))
    }
}

/// Return true when the given rewget flag requires a value.
fn flag_takes_value(key: &str) -> bool {
    matches!(
        key,
        "engine"
            | "fallback-codes"
            | "fallback-stage"
            | "fallback-patterns"
            | "profile"
            | "daemon"
            | "timeout-stage1"
            | "timeout-stage2"
            | "timeout-stage3"
            | "js-wait"
            | "verify-profile"
            | "completions"
            | "profile-url"
    )
}

/// Parse comma-separated HTTP status codes
fn parse_codes(s: &str) -> Result<Vec<u16>> {
    s.split(',')
        .map(|code| {
            code.trim()
                .parse::<u16>()
                .map_err(|_| anyhow!("Invalid HTTP status code: {}", code))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple() {
        let args = Args::parse(vec![
            "rewget".to_string(),
            "https://example.com".to_string(),
        ])
        .unwrap();

        assert!(!args.config.no_fallback);
        assert_eq!(args.wget_args, vec!["https://example.com"]);
    }

    #[test]
    fn test_parse_no_fallback() {
        let args = Args::parse(vec![
            "rewget".to_string(),
            "--rewget-no-fallback".to_string(),
            "https://example.com".to_string(),
        ])
        .unwrap();

        assert!(args.config.no_fallback);
        assert_eq!(args.wget_args, vec!["https://example.com"]);
    }

    #[test]
    fn test_parse_engine() {
        let args = Args::parse(vec![
            "rewget".to_string(),
            "--rewget-engine=wget2".to_string(),
            "https://example.com".to_string(),
        ])
        .unwrap();

        assert_eq!(args.config.engine, Engine::Wget2);
    }

    #[test]
    fn test_parse_mixed_flags() {
        let args = Args::parse(vec![
            "rewget".to_string(),
            "-O".to_string(),
            "output.txt".to_string(),
            "--rewget-quiet".to_string(),
            "--continue".to_string(),
            "https://example.com".to_string(),
        ])
        .unwrap();

        assert!(args.config.quiet);
        assert_eq!(
            args.wget_args,
            vec!["-O", "output.txt", "--continue", "https://example.com"]
        );
    }

    #[test]
    fn test_parse_version() {
        let args = Args::parse(vec!["rewget".to_string(), "--rewget-version".to_string()]).unwrap();

        assert!(matches!(args.command, Command::Version));
    }

    #[test]
    fn test_parse_fallback_codes() {
        let args = Args::parse(vec![
            "rewget".to_string(),
            "--rewget-fallback-codes=403,429".to_string(),
            "https://example.com".to_string(),
        ])
        .unwrap();

        assert_eq!(args.config.fallback_codes, vec![403, 429]);
        assert!(args.config.fallback_codes_from_cli);
    }

    #[test]
    fn test_fallback_codes_survive_config_file_merge() {
        let mut args = Args::parse(vec![
            "rewget".to_string(),
            "--rewget-fallback-codes=403,429".to_string(),
            "https://example.com".to_string(),
        ])
        .unwrap();

        rewget_core::ConfigFile::default().merge_into(&mut args.config);

        assert_eq!(args.config.fallback_codes, vec![403, 429]);
    }
    #[test]
    fn test_parse_space_separated_flag_values() {
        let args = Args::parse(vec![
            "rewget".to_string(),
            "--rewget-engine".to_string(),
            "wget2".to_string(),
            "--rewget-fallback-codes".to_string(),
            "403,429".to_string(),
            "--rewget-profile".to_string(),
            "chrome".to_string(),
            "https://example.com".to_string(),
        ])
        .unwrap();

        assert_eq!(args.config.engine, Engine::Wget2);
        assert_eq!(args.config.fallback_codes, vec![403, 429]);
        assert_eq!(args.config.profile.as_deref(), Some("chrome"));
        assert_eq!(args.wget_args, vec!["https://example.com"]);
    }

    #[test]
    fn test_parse_space_separated_value_not_passed_to_wget() {
        let args = Args::parse(vec![
            "rewget".to_string(),
            "--rewget-timeout-stage2".to_string(),
            "5000".to_string(),
            "https://example.com".to_string(),
        ])
        .unwrap();

        assert_eq!(args.config.timeout_stage2, 5000);
        assert_eq!(args.wget_args, vec!["https://example.com"]);
    }

    #[test]
    fn test_parse_missing_value_at_end_errors() {
        let err = Args::parse(vec![
            "rewget".to_string(),
            "--rewget-engine".to_string(),
        ])
        .unwrap_err();

        assert!(err.to_string().contains("--rewget-engine requires a value"));
    }
}
