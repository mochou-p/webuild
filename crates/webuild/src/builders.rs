// mochou-p/webuild/crates/webuild/src/builders.rs

use crate::{Tag, document};


#[derive(Default, Clone)]
pub struct DocumentBuilder {
    lang:                Option<String>,
    charset:             Option<String>,
    responsive_viewport: bool,
    title:               Option<String>,
    css:                 Option<String>,
    body_attributes:     Option<Vec<(String, String)>>,
    body_children:       Option<Vec<String>>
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

    pub fn build_html(&self) -> String {
        let mut html_attributes = vec![];
        let mut head_children   = vec![];
        let mut body            = Tag::new("body");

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

        if let Some(body_attributes) = self.body_attributes.as_ref() {
            body = body.attributes(body_attributes);
        }

        if let Some(body_children) = self.body_children.as_ref() {
            body = body.children(body_children);
        }

        document(&[
            Tag::new("!DOCTYPE").attributes(&[("html", "")]),
            Tag::new("html")
                .attributes(&html_attributes)
                .children(&[
                    Tag::new("head").children(&head_children),
                    body
                ])
        ])
    }

    pub fn build_xhtml(&self) -> String {
        let mut html_attributes = vec![("xmlns", String::from("http://www.w3.org/1999/xhtml"))];
        let mut head_children   = vec![];
        let mut body            = Tag::new("body");

        if let Some(lang) = self.lang.as_ref() {
            html_attributes.push(("xml:lang", lang.clone()));
            html_attributes.push(("lang",     lang.clone()));
        }

        if let Some(charset) = self.charset.as_ref() {
            head_children.push(Tag::new("meta").xattributes(&[("charset", charset.clone())]));
        }

        if self.responsive_viewport {
            head_children.push(Tag::new("meta").xattributes(&[
                ("name",    "viewport"                             ),
                ("content", "width=device-width, initial-scale=1.0")
            ]));
        }

        if let Some(title) = self.title.as_ref() {
            head_children.push(Tag::new("title").children(&[title.clone()]));
        }

        if let Some(css) = self.css.as_ref() {
            head_children.push(Tag::new("link").xattributes(&[("rel", "stylesheet"), ("href", &css.clone())]));
        }

        if let Some(body_attributes) = self.body_attributes.as_ref() {
            body = body.xattributes(body_attributes);
        }

        if let Some(body_children) = self.body_children.as_ref() {
            body = body.children(body_children);
        }

        document(&[
            Tag::new("!DOCTYPE").xattributes(&[
                ("html",                                             ""),
                ("PUBLIC",                                           ""),
                ("\"-//W3C//DTD XHTML 1.1//EN\"",                    ""),
                ("\"http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd\"", "")
            ]),
            Tag::new("html")
                .xattributes(&html_attributes)
                .children(&[
                    Tag::new("head").children(&head_children),
                    body
                ])
        ])
    }
}

