//! Markdown editing with a Rust preview.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/editor.css");
pub const JS: &str = include_str!("../assets/editor.js");
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};
/// Render Markdown with inert raw HTML and image alt text. Allow only
/// HTTPS, HTTP, mail and fragment link destinations.
pub fn render(source: &str) -> String {
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let events = Parser::new_ext(source, opts).filter_map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => Some(Event::Text(text)),
        Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image) => None,
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            let allowed = ["https://", "http://", "mailto:", "#"]
                .iter()
                .any(|s| dest_url.starts_with(s));
            Some(Event::Start(Tag::Link {
                link_type,
                dest_url: if allowed { dest_url } else { "#".into() },
                title,
                id,
            }))
        }
        event => Some(event),
    });
    let mut output = String::new();
    html::push_html(&mut output, events);
    output
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rich() {
        let s = render("# Title\n\n**Bold**\n\n- [x] Ready\n\n~~deleted~~");
        for part in [
            "<h1>Title</h1>",
            "<strong>Bold</strong>",
            "checkbox",
            "<del>deleted</del>",
        ] {
            assert!(s.contains(part))
        }
    }
    #[test]
    fn inert() {
        let s = render(
            "<script>alert(1)</script>\n\n[x](javascript:alert) ![Logo](https://example.org/icon)",
        );
        assert!(!s.contains("<script"));
        assert!(!s.contains("javascript:"));
        assert!(!s.contains("<img"));
        assert!(s.contains("Logo"))
    }
    #[test]
    fn link() {
        assert!(render("[docs](https://example.com)").contains("href=\"https://example.com\""));
        assert!(render("").is_empty())
    }
}
