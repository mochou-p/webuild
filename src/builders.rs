// mochou-p/webuild/src/builders.rs

use crate::{Tag, document};
use crate::tag::{Attribute, Child};


#[derive(Clone)]
pub struct HtmlBuilder {
    lang:                Option<String>,
    charset:             Option<String>,
    responsive_viewport: bool,
    favicon:             Option<(String, String)>,
    title:               Option<String>,
    css:                 Option<String>,
    body:                Tag
}

impl Default for HtmlBuilder {
    fn default() -> Self {
        Self {
            lang:                None,
            charset:             None,
            responsive_viewport: false,
            favicon:             None,
            title:               None,
            css:                 None,
            body:                Tag::new("body")
        }
    }
}

impl HtmlBuilder {
    pub fn lang(mut self, lang: &str) -> Self {
        self.lang = Some(lang.to_owned());
        self
    }

    pub fn charset(mut self, charset: &str) -> Self {
        self.charset = Some(charset.to_owned());
        self
    }

    pub fn responsive_viewport(mut self) -> Self {
        self.responsive_viewport = true;
        self
    }

    pub fn favicon(mut self, ty: &str, favicon: &str) -> Self {
        self.favicon = Some((ty.to_owned(), favicon.to_owned()));
        self
    }

    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.to_owned());
        self
    }

    pub fn css(mut self, css: &str) -> Self {
        self.css = Some(css.to_owned());
        self
    }

    pub fn body_attributes(mut self, attributes: &[(&str, impl Attribute)]) -> Self {
        self.body = self.body.attributes(attributes);
        self
    }

    pub fn body_children(mut self, children: &[impl Child]) -> Self {
        self.body = self.body.children(children);
        self
    }

    pub fn build(self) -> String {
        let mut html_attributes = vec![];
        let mut head_children   = vec![];

        if let Some(lang) = self.lang.as_ref() {
            html_attributes.push(
                ("lang", lang.as_str())
            );
        }

        if let Some(charset) = self.charset {
            head_children.push(
                Tag::new("meta")
                    .attributes(&[
                        ("charset", charset.as_str())
                    ])
            );
        }

        if self.responsive_viewport {
            head_children.push(
                Tag::new("meta")
                    .attributes(&[
                        ("name",    "viewport"                             ),
                        ("content", "width=device-width, initial-scale=1.0")
                    ])
            );
        }

        if let Some(title) = self.title {
            head_children.push(
                Tag::new("title")
                    .children(&[
                        title.as_str()
                    ])
            );
        }

        if let Some((ty, favicon)) = self.favicon {
            head_children.push(
                Tag::new("link")
                    .attributes(&[
                        ("rel",  "icon"),
                        ("type", ty.as_str()),
                        ("href", favicon.as_str())
                    ])
            );
        }

        if let Some(css) = self.css {
            head_children.push(
                Tag::new("link")
                    .attributes(&[
                        ("rel", "stylesheet"),
                        ("href", css.as_str())
                    ])
            );
        }

        document(&[
            Tag::new("!DOCTYPE").attributes(&[("html", "")]),
            Tag::new("html")
                .attributes(&html_attributes)
                .children(&[
                    Tag::new("head").children(&head_children),
                    self.body
                ])
        ])
    }
}

