// mochou-p/webuild/src/tag.rs

#[derive(Clone)]
pub struct Tag {
    pub(super) name:       String,
    pub(super) attributes: Vec<(String, String)>,
    pub(super) children:   Vec<String>
}

impl Tag {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_owned(), attributes: vec![], children: vec![] }
    }

    pub fn attributes(mut self, attributes: &[(&str, impl Attribute)]) -> Self {
        self.attributes = attributes
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.html()))
            .collect();

        self
    }

    pub fn children(mut self, children: &[impl Child]) -> Self {
        self.children = children
            .iter()
            .map(|child| child.child_html())
            .collect();

        self
    }
}

pub trait Attribute {
    fn html(&self) -> String;
}

impl Attribute for &str {
    fn html(&self) -> String {
        if self.is_empty() {
            String::new()
        } else {
            format!("=\"{self}\"")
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
                .map(|(name, value)| {
                    format!(" {name}{}", value)
                })
                .collect::<String>(),
            if self.children.is_empty() {
                check_void(&self.name)
            } else {
                format!(
                    ">{}</{}>",
                    self.children
                        .iter()
                        .map(|child| (*child).as_str().child_html())
                        .collect::<String>(),
                    self.name
                )
            }
        )
    }
}

impl Child for &str {
    fn child_html(&self) -> String {
        (*self).to_owned()
    }
}

fn check_void(name: &str) -> String {
    if matches!(
        name,
        "!DOCTYPE"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    ) {
        String::from('>')
    } else {
        format!("></{name}>")
    }
}

