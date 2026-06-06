// mochou-p/webuild/crates/webuild/src/child.rs

pub(super) struct Child {
    pub(super) value: Box<dyn ChildValue>
}

impl Clone for Child {
    fn clone(&self) -> Self {
        Self { value: self.value.box_clone() }
    }
}

pub trait ChildValue {
    fn      html(&self) -> String;
    fn box_clone(&self) -> Box<dyn ChildValue>;
}

impl ChildValue for crate::Tag {
    fn html(&self) -> String {
        format!(
            "<{}{}{}",
            self.name,
            self.attributes
                .iter()
                .map(|attribute| {
                    format!(
                        " {}{}",
                        attribute.name,
                        attribute.value.html()
                    )
                })
                .collect::<String>(),
            if self.children.is_empty() {
                if self.name == "!DOCTYPE" {
                    String::from(">")
                } else {
                    String::from("/>")
                }
            } else {
                format!(
                    ">{}</{}>",
                    self.children
                        .iter()
                        .map(|child| child.value.html())
                        .collect::<String>(),
                    self.name
                )
            }
        )
    }

    fn box_clone(&self) -> Box<dyn ChildValue> {
        Box::new(self.clone())
    }
}

impl ChildValue for &'static str {
    fn      html(&self) -> String              { String::from(*self) }
    fn box_clone(&self) -> Box<dyn ChildValue> { Box   ::new (*self) }
}

