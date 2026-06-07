// mochou-p/webuild/crates/webuild/src/tag.rs

#[derive(Clone)]
pub struct Tag {
    pub(super) name:       String,
    pub(super) attributes: Vec<(String, (String, String))>,
    pub(super) children:   Vec<(String, String)>
}

impl Tag {
    pub fn new(name: impl AsRef<str>) -> Self {
        Self { name: String::from(name.as_ref()), attributes: vec![], children: vec![] }
    }

    pub fn attributes<'a>(mut self, attributes: impl IntoIterator<Item = &'a (impl AsRef<str> + 'a, impl Attribute + 'a)>) -> Self {
        self.attributes = attributes
            .into_iter()
            .map(|(name, value)| (String::from(name.as_ref()), (value.html(), value.xhtml(&self.name, name))))
            .collect();

        self
    }

    pub fn children<'a>(mut self, children: impl IntoIterator<Item = &'a (impl Child + 'a)>) -> Self {
        self.children = children
            .into_iter()
            .map(|child| (child.child_html(false), child.child_html(true)))
            .collect();

        self
    }
}

pub trait Attribute {
    fn  html(&self                                  ) -> String;
    fn xhtml(&self, tag: &str, name: impl AsRef<str>) -> String;
}

impl<T: AsRef<str>> Attribute for T {
    fn html(&self) -> String {
        let string = self.as_ref();

        if string.is_empty() {
            String::new()
        } else {
            format!("=\"{string}\"")
        }
    }

    fn xhtml(&self, tag: &str, name: impl AsRef<str>) -> String {
        let string = self.as_ref();

        if string.is_empty() {
            if tag == "!DOCTYPE" {
                String::new()
            } else {
                format!("=\"{}\"", name.as_ref())
            }
        } else {
            format!("=\"{string}\"")
        }
    }
}

pub trait Child {
    fn child_html(&self, xhtml: bool) -> String;
}

impl Child for Tag {
    fn child_html(&self, xhtml: bool) -> String {
        format!(
            "<{}{}{}",
            self.name,
            self.attributes
                .iter()
                .map(|(name, (html_value, xhtml_value))| {
                    format!(" {name}{}", if xhtml { xhtml_value } else { html_value })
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
                        .map(|(html_child, xhtml_child)| {
                            if xhtml {
                                xhtml_child.child_html(true)
                            } else {
                                html_child.child_html(false)
                            }
                        })
                        .collect::<String>(),
                    self.name
                )
            }
        )
    }
}

impl<T: AsRef<str>> Child for T {
    fn child_html(&self, _xhtml: bool) -> String {
        String::from(self.as_ref())
    }
}

