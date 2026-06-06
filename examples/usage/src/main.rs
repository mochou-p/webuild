// mochou-p/webuild/examples/usage/src/main.rs

use webuild::Tag;
use webuild::macros::css;

use std::fs::{File, create_dir_all};
use std::io::Write as _;
use std::path::Path;


fn main() {
    let document = webuild::document(vec![
        Tag::new("html").children(vec![
            Tag::new("head").children(vec![
                Tag::new("link").attributes(vec![
                    ("rel",  "stylesheet"),
                    ("href", "style.css" )
                ])
            ]),
            Tag::new("body").children(vec![
                Tag::new("h1").children(vec!["hello world"])
            ])
        ])
    ]);

    let stylesheet = css!(
        body {
            background: "hotpink";
            color:      "black";
        }
    );

    write_file("target/index.html", document  );
    write_file("target/style.css",  stylesheet);
}

fn write_file(path: impl AsRef<Path>, contents: String) {
    path.as_ref().parent().map(create_dir_all);
    File::create(path).unwrap().write_all(contents.as_bytes()).unwrap();
}

