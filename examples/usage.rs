// mochou-p/webuild/examples/usage.rs

use webuild::Tag;


fn main() {
    let simple_document = webuild::HtmlBuilder::default()
        .build();

    assert_eq!(
        simple_document,
        "<!DOCTYPE html><html><head></head><body></body></html>"
    );

    ////////////////////////////////////////////////////////////////////////////////////////////////

    let advanced_document = webuild::HtmlBuilder::default()
        .lang("en")
        .charset("UTF-8")
        .responsive_viewport()
        .title("welcome")
        .favicon("image/x-icon", "favicon.ico")
        .css("main.css")
        .body_attributes(&[
            ("style", "background: black; color: white;")
        ])
        .body_children(&[
            Tag::new("h1").children(&["hello world"]),
            Tag::new("br"),
            Tag::new("p"),
            Tag::new("h1").children(&["bye world"]),
        ])
        .build();

    assert_eq!(
        advanced_document,
        concat!(
            r#"<!DOCTYPE html>"#,
            r#"<html lang="en">"#,
                r#"<head>"#,
                    r#"<meta charset="UTF-8">"#,
                    r#"<meta name="viewport" content="width=device-width, initial-scale=1.0">"#,
                    r#"<title>welcome</title>"#,
                    r#"<link rel="icon" type="image/x-icon" href="favicon.ico">"#,
                    r#"<link rel="stylesheet" href="main.css">"#,
                r#"</head>"#,
                r#"<body style="background: black; color: white;">"#,
                    r#"<h1>hello world</h1>"#,
                    r#"<br>"#,    //   void element
                    r#"<p></p>"#, // closed element
                    r#"<h1>bye world</h1>"#,
                r#"</body>"#,
            r#"</html>"#
        )
    );
}

