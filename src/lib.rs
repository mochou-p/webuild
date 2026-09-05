// mochou-p/webuild/src/lib.rs

mod builders;
mod tag;

use tag::Child;
pub use {builders::HtmlBuilder, tag::Tag};


pub fn document(tags: &[Tag]) -> String {
    tags.iter().map(|tag| tag.child_html()).collect()
}

