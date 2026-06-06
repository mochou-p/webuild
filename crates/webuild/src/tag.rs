// mochou-p/webuild/crates/webuild/src/tag.rs

use crate::attribute::{Attribute, AttributeValue};
use crate::    child::{    Child,     ChildValue};


#[derive(Clone)]
pub struct Tag {
    pub(super) name:       &'static str,
    pub(super) attributes: Vec<Attribute>,
    pub(super) children:   Vec<Child>
}

impl Tag {
    pub fn new(name: &'static str) -> Self {
        Self { name, attributes: vec![], children: vec![] }
    }

    pub fn attributes(mut self, attributes: Vec<(&'static str, impl AttributeValue + 'static)>) -> Self {
        self.attributes = attributes
            .into_iter()
            .map(|(name, value)| Attribute { name, value: Box::new(value) })
            .collect();

        self
    }

    pub fn children(mut self, children: Vec<impl ChildValue + 'static>) -> Self {
        self.children = children
            .into_iter()
            .map(|value| Child { value: Box::new(value) })
            .collect();

        self
    }
}
