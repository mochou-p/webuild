// mochou-p/webuild/crates/webuild/src/lib.rs

mod builders;
mod tag;

use tag::Child;
pub use {builders::DocumentBuilder, tag::Tag};

#[cfg(feature = "macros")]
pub use webuild_macros as macros;


pub fn document<'a>(tags: impl IntoIterator<Item = &'a Tag>) -> String {
    tags.into_iter().map(|tag| tag.child_html(false)).collect()
}

pub fn application<'a>(tags: impl IntoIterator<Item = &'a Tag>) -> String {
    tags.into_iter().map(|tag| tag.child_html(true)).collect()
}

pub fn stylesheet(rules: Vec<(impl AsRef<str>, Vec<(impl AsRef<str>, impl AsRef<str>)>)>) -> String {
    rules
        .iter()
        .map(|(selector, rules)| {
            format!(
                "{}{{{}}}",
                selector.as_ref(),
                rules
                    .iter()
                    .map(|(name, value)| format!("{}:{};", name.as_ref(), value.as_ref()))
                    .collect::<String>()
            )
        })
        .collect::<String>()
}

