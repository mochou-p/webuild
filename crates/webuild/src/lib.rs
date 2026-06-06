// mochou-p/webuild/crates/webuild/src/lib.rs

mod attribute;
mod child;
mod tag;

use child::ChildValue;

pub use tag::Tag;

#[cfg(feature = "macros")]
pub use webuild_macros as macros;


pub fn document(tags: Vec<Tag>) -> String {
    tags.iter().map(Tag::html).collect::<String>()
}

pub fn stylesheet(rules: Vec<(&'static str, Vec<(&'static str, &'static str)>)>) -> String {
    rules
        .iter()
        .map(|(selector, rules)| {
            format!(
                "{selector}{{{}}}",
                rules
                    .iter()
                    .map(|(name, value)| format!("{name}:{value};"))
                    .collect::<String>()
            )
        })
        .collect::<String>()
}

