// mochou-p/webuild/crates/webuild/src/builders.rs

use crate::{Tag, application, document};
use crate::tag::{Attribute, Child};


#[derive(Clone)]
pub struct DocumentBuilder {
    lang:                Option<String>,
    charset:             Option<String>,
    responsive_viewport: bool,
    title:               Option<String>,
    css:                 Option<String>,
    body:                Tag
}

impl Default for DocumentBuilder {
    fn default() -> Self {
        Self {
            lang:                None,
            charset:             None,
            responsive_viewport: false,
            title:               None,
            css:                 None,
            body:                Tag::new("body")
        }
    }
}

impl DocumentBuilder {
    pub fn with_lang(mut self, lang: impl AsRef<str>) -> Self {
        self.lang = Some(String::from(lang.as_ref()));
        self
    }

    pub fn with_charset(mut self, charset: impl AsRef<str>) -> Self {
        self.charset = Some(String::from(charset.as_ref()));
        self
    }

    pub fn with_responsive_viewport(mut self, value: bool) -> Self {
        self.responsive_viewport = value;
        self
    }

    pub fn with_title(mut self, title: impl AsRef<str>) -> Self {
        self.title = Some(String::from(title.as_ref()));
        self
    }

    pub fn with_css(mut self, css: impl AsRef<str>) -> Self {
        self.css = Some(String::from(css.as_ref()));
        self
    }

    pub fn with_body_attributes<'a>(mut self, attributes: impl IntoIterator<Item = &'a (impl AsRef<str> + 'a, impl Attribute + 'a)>) -> Self {
        self.body = self.body.attributes(attributes);
        self
    }

    pub fn with_body_children<'a>(mut self, children: impl IntoIterator<Item = &'a (impl Child + 'a)>) -> Self {
        self.body = self.body.children(children);
        self
    }

    pub fn build_html(&self) -> String {
        let mut html_attributes = vec![];
        let mut head_children   = vec![];

        if let Some(lang) = self.lang.as_ref() {
            html_attributes.push(("lang", lang.clone()));
        }

        if let Some(charset) = self.charset.as_ref() {
            head_children.push(Tag::new("meta").attributes(&[("charset", charset.clone())]));
        }

        if self.responsive_viewport {
            head_children.push(Tag::new("meta").attributes(&[
                ("name",    "viewport"                             ),
                ("content", "width=device-width, initial-scale=1.0")
            ]));
        }

        if let Some(title) = self.title.as_ref() {
            head_children.push(Tag::new("title").children(&[title.clone()]));
        }

        if let Some(css) = self.css.as_ref() {
            head_children.push(Tag::new("link").attributes(&[("rel", "stylesheet"), ("href", &css.clone())]));
        }

        document(&[
            Tag::new("!DOCTYPE").attributes(&[("html", "")]),
            Tag::new("html")
                .attributes(&html_attributes)
                .children(&[
                    Tag::new("head").children(&head_children),
                    self.body.clone()
                ])
        ])
    }

    pub fn build_xhtml(&self) -> String {
        let mut html_attributes = vec![("xmlns", String::from("http://www.w3.org/1999/xhtml"))];
        let mut head_children   = vec![];

        if let Some(lang) = self.lang.as_ref() {
            html_attributes.push(("xml:lang", lang.clone()));
            html_attributes.push(("lang",     lang.clone()));
        }

        if let Some(charset) = self.charset.as_ref() {
            head_children.push(Tag::new("meta").attributes(&[("charset", charset.clone())]));
        }

        if self.responsive_viewport {
            head_children.push(Tag::new("meta").attributes(&[
                ("name",    "viewport"                             ),
                ("content", "width=device-width, initial-scale=1.0")
            ]));
        }

        if let Some(title) = self.title.as_ref() {
            head_children.push(Tag::new("title").children(&[title.clone()]));
        }

        if let Some(css) = self.css.as_ref() {
            head_children.push(Tag::new("link").attributes(&[("rel", "stylesheet"), ("href", &css.clone())]));
        }

        application(&[
            Tag::new("!DOCTYPE").attributes(&[
                ("html",                                             ""),
                ("PUBLIC",                                           ""),
                ("\"-//W3C//DTD XHTML 1.1//EN\"",                    ""),
                ("\"http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd\"", "")
            ]),
            Tag::new("html")
                .attributes(&html_attributes)
                .children(&[
                    Tag::new("head").children(&head_children),
                    self.body.clone()
                ])
        ])
    }
}

