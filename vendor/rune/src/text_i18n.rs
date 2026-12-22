use std::sync::{Arc, RwLock};

pub type TextTranslator = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

static TRANSLATOR: RwLock<Option<TextTranslator>> = RwLock::new(None);

pub fn set_text_translator(translator: Option<TextTranslator>) {
    if let Ok(mut slot) = TRANSLATOR.write() {
        *slot = translator;
    }
}

pub(crate) fn translated(text: &str) -> Option<String> {
    let guard = TRANSLATOR.read().ok()?;
    let translator = guard.as_ref()?;
    let function: &(dyn Fn(&str) -> Option<String> + Send + Sync) = translator.as_ref();
    function(text)
}

pub(crate) fn applied(text: String) -> String {
    translated(&text).unwrap_or(text)
}
