//! Environment variables with deprecated aliases.
//!
//! The variables were first released as `RWGET_*` / `RWGETD_*`; the
//! documented names are now `REWGET_*` / `REWGETD_*`. The old names are
//! still read, but the new name wins when both are set.

/// A value read from the environment, and whether it came from the
/// deprecated name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvValue {
    /// The variable's value
    pub value: String,
    /// The current name of the variable
    pub name: &'static str,
    /// Set when the value came from the deprecated name
    pub legacy_name: Option<&'static str>,
}

impl EnvValue {
    /// A one-line note to show when the deprecated name was used.
    pub fn deprecation_note(&self) -> Option<String> {
        self.legacy_name
            .map(|legacy| format!("{legacy} is deprecated, use {} instead", self.name))
    }
}

/// Read `name`, falling back to the deprecated `legacy_name`.
pub fn read_env_with_alias(name: &'static str, legacy_name: &'static str) -> Option<EnvValue> {
    choose_env(
        name,
        std::env::var(name).ok(),
        legacy_name,
        std::env::var(legacy_name).ok(),
    )
}

/// Precedence rule behind [`read_env_with_alias`]: the current name wins;
/// the legacy name is used only when the current one is unset.
pub fn choose_env(
    name: &'static str,
    value: Option<String>,
    legacy_name: &'static str,
    legacy_value: Option<String>,
) -> Option<EnvValue> {
    match (value, legacy_value) {
        (Some(value), _) => Some(EnvValue {
            value,
            name,
            legacy_name: None,
        }),
        (None, Some(value)) => Some(EnvValue {
            value,
            name,
            legacy_name: Some(legacy_name),
        }),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW: &str = "REWGET_ENGINE";
    const OLD: &str = "RWGET_ENGINE";

    #[test]
    fn new_name_wins_over_old() {
        let v = choose_env(NEW, Some("wget2".into()), OLD, Some("wget".into())).unwrap();
        assert_eq!(v.value, "wget2");
        assert_eq!(v.legacy_name, None);
        assert_eq!(v.deprecation_note(), None);
    }

    #[test]
    fn old_name_is_a_deprecated_alias() {
        let v = choose_env(NEW, None, OLD, Some("wget2".into())).unwrap();
        assert_eq!(v.value, "wget2");
        assert_eq!(v.legacy_name, Some(OLD));
        assert_eq!(
            v.deprecation_note().unwrap(),
            "RWGET_ENGINE is deprecated, use REWGET_ENGINE instead"
        );
    }

    #[test]
    fn unset_when_neither_is_set() {
        assert_eq!(choose_env(NEW, None, OLD, None), None);
    }
}
