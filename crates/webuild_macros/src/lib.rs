// mochou-p/webuild/crates/webuild_macros/src/lib.rs

use proc_macro::{Delimiter, TokenStream, TokenTree};


#[proc_macro]
pub fn html(_outer: TokenStream) -> TokenStream {
    todo!();
}

#[proc_macro]
pub fn css(stream: TokenStream) -> TokenStream {
    let mut it  = stream.into_iter();
    let mut out = format!("webuild::stylesheet(vec![");

    loop {
        let mut selector     = String::new();
        let mut rules_option = None;

        loop {
            let Some(tt) = it.next() else {
                if selector.is_empty() {
                    break;
                } else {
                    panic!("expected: <css selector> {{ ... }}");
                }
            };

            if let TokenTree::Group(ref group) = tt {
                if group.delimiter() == Delimiter::Brace {
                    rules_option = Some(group.stream());
                    break;
                }
            }

            selector.push_str(&tt.to_string());
        }

        if selector.is_empty() {
            break;
        }

        out.push_str(&format!("(\"{selector}\", vec!["));

        let mut rules = rules_option.unwrap().into_iter();

        loop {
            {
                let mut name = String::new();

                loop {
                    let Some(tt) = rules.next() else {
                        if name.is_empty() {
                            break;
                        } else {
                            panic!("expected: <attribute name>: ...");
                        }
                    };

                    if let TokenTree::Punct(ref punct) = tt {
                        if punct.as_char() == ':' {
                            break;
                        }
                    }

                    name.push_str(&tt.to_string());
                }

                if name.is_empty() {
                    break;
                }

                out.push_str(&format!("(\"{name}\", "));
            }

            {
                let mut value = String::new();

                loop {
                    let Some(tt) = rules.next() else { panic!("expected: <value>;"); };

                    if let TokenTree::Punct(ref punct) = tt {
                        if punct.as_char() == ';' {
                            break;
                        }
                    }

                    value.push_str(&tt.to_string());
                }

                out.push_str(&format!("{value}),"));
            }
        }

        out.push_str("]),");
    }

    out.push_str("])");
    out.parse().unwrap()
}

