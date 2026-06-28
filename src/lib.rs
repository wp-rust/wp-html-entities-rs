use std::borrow::Cow;

/// Decodes the HTML entities from a given string.
///
/// # Arguments
///
/// * `html` - String that may contain HTML entities.
///
/// # Examples
///
/// ```
/// use wp_html_entities_rs::decode_entities;
///
/// let result = decode_entities("&aacute;");
/// assert_eq!(result, "á");
/// ```
pub fn decode_entities(html: &str) -> Cow<'_, str> {
    if !html.contains('&') {
        return Cow::Borrowed(html);
    }
    
    html_escape::decode_html_entities(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_entities() {
        assert_eq!(decode_entities("&amp;"), "&");
        assert_eq!(decode_entities("&lt;"), "<");
        assert_eq!(decode_entities("&gt;"), ">");
        assert_eq!(decode_entities("&quot;"), "\"");
        assert_eq!(decode_entities("&#039;"), "'");
    }
}
