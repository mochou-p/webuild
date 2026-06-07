// mochou-p/webuild/crates/webuild/src/tag.rs

#[derive(Clone)]
pub struct Tag {
    pub(super) name:       String,
    pub(super) attributes: Vec<(String, String)>,
    pub(super) children:   Vec<String>
}

impl Tag {
    pub fn new(name: impl AsRef<str>) -> Self {
        Self { name: String::from(name.as_ref()), attributes: vec![], children: vec![] }
    }

    pub fn attributes<'a>(mut self, attributes: impl IntoIterator<Item = &'a (impl AsRef<str> + 'a, impl Attribute + 'a)>) -> Self {
        self.attributes = attributes
            .into_iter()
            .map(|(name, value)| (String::from(name.as_ref()), value.html()))
            .collect();

        self
    }

    pub fn xattributes<'a>(mut self, attributes: impl IntoIterator<Item = &'a (impl AsRef<str> + 'a, impl Attribute + 'a)>) -> Self {
        self.attributes = attributes
            .into_iter()
            .map(|(name, value)| (String::from(name.as_ref()), value.xhtml(&self.name, name)))
            .collect();

        self
    }

    pub fn children<'a>(mut self, children: impl IntoIterator<Item = &'a (impl Child + 'a)>) -> Self {
        self.children = children
            .into_iter()
            .map(|child| child.child_html())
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
    fn child_html(&self) -> String;
}

impl Child for Tag {
    fn child_html(&self) -> String {
        format!(
            "<{}{}{}",
            self.name,
            self.attributes
                .iter()
                .map(|(name, value)| format!(" {name}{value}"))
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
                        .map(|child| child.child_html())
                        .collect::<String>(),
                    self.name
                )
            }
        )
    }
}

impl<T: AsRef<str>> Child for T {
    fn child_html(&self) -> String {
        String::from(self.as_ref())
    }
}

