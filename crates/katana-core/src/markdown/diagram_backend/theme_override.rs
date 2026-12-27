use super::types::DiagramThemeOverride;
use std::sync::RwLock;

pub(super) static CURRENT_THEME: ThemeOverrideStore = ThemeOverrideStore::new();

pub(super) struct ThemeOverrideStore {
    value: RwLock<Option<DiagramThemeOverride>>,
}

impl ThemeOverrideStore {
    const fn new() -> Self {
        Self {
            value: RwLock::new(None),
        }
    }

    pub(super) fn snapshot(&self) -> Option<DiagramThemeOverride> {
        match self.value.read() {
            Ok(guard) => guard.clone(),
            Err(error) => {
                tracing::error!(%error, "Cannot apply diagram theme override");
                None
            }
        }
    }

    pub(super) fn replace(&self, theme: Option<DiagramThemeOverride>) {
        let mut guard = self.value.write().unwrap_or_else(|poison| {
            tracing::error!(%poison, "Replacing damaged diagram theme");
            poison.into_inner()
        });
        /* WHY: 完全な設定で置き換えるまで、中断した書き込みの値を読み手に渡さない。 */
        *guard = theme;
        self.value.clear_poison();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(name: &str) -> DiagramThemeOverride {
        DiagramThemeOverride {
            name: name.into(),
            is_dark: false,
            background: "#ffffff".into(),
            text: "#111111".into(),
            preview_text: "#222222".into(),
            table_border: None,
            table_header_background: None,
            table_even_row_background: None,
        }
    }

    #[test]
    fn interrupted_theme_is_hidden_until_replaced() {
        let store = ThemeOverrideStore::new();
        let failed = std::panic::catch_unwind(|| {
            let mut guard = store.value.write().expect("initial theme lock");
            *guard = Some(theme("incomplete"));
            panic!("interrupted theme change");
        });
        assert!(failed.is_err());
        assert_eq!(store.snapshot(), None);
        assert!(store.value.is_poisoned());

        let replacement = theme("recovered");
        store.replace(Some(replacement.clone()));
        assert_eq!(store.snapshot(), Some(replacement));
        assert!(!store.value.is_poisoned());
        store.replace(None);
        assert_eq!(store.snapshot(), None);
    }
}
