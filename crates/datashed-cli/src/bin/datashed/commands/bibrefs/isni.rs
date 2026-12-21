use std::str::FromStr;
use std::sync::OnceLock;

use bstr::ByteSlice;
use regex::bytes::Regex;

use super::{Matcher, Reference, ReferenceType};

fn isni_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?ix)(?:https?://isni\.org/isni/|ISNI:?\s*)((?:\d{4}[-\s]?){3}\d{3}[\dX])",
        )
        .unwrap()
    })
}

#[derive(Debug, Default)]
pub struct IsniMatcher {
    normalize: bool,
}

impl IsniMatcher {
    pub fn new(normalize: bool) -> Self {
        Self { normalize }
    }
}

impl Matcher for IsniMatcher {
    fn matches(&self, data: &[u8]) -> Vec<Reference> {
        isni_re()
            .captures_iter(data.as_ref())
            .filter_map(|caps| {
                eprintln!("caps = {caps:?}");

                let m = caps.get(0).unwrap();
                let (_, [value]) = caps.extract();
                let v = value.to_str().unwrap().to_ascii_uppercase();

                let v2: String = v
                    .chars()
                    .filter_map(|c| {
                        if c.is_ascii_digit() {
                            Some(c)
                        } else if c == 'X' || c == 'x' {
                            Some('X')
                        } else {
                            None
                        }
                    })
                    .collect();

                if let Ok(value) = marc21_stdnum::Isni::from_str(&v2) {
                    let value = if self.normalize {
                        value.to_string()
                    } else {
                        v.to_string()
                    };

                    Some(Reference {
                        reftype: ReferenceType::Isni,
                        start: m.start(),
                        end: m.end(),
                        value,
                    })
                } else {
                    None
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_isni_default() {
        let matcher = IsniMatcher::default();

        let matches = matcher.matches(b"ISNI 0000 0000 3541 4570");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Isni,
                value: "0000 0000 3541 4570".into(),
                start: 0,
                end: 24,
            }
        );

        let matches =
            matcher.matches(b"https://isni.org/isni/0000000035414570");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Isni,
                value: "0000000035414570".into(),
                start: 0,
                end: 38,
            }
        );
    }

    #[test]
    fn test_isni_normalize() {
        let matcher = IsniMatcher::new(true);

        let matches = matcher.matches(b"ISNI 0000 0000 3541 4570");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Isni,
                value: "0000000035414570".into(),
                start: 0,
                end: 24,
            }
        );

        let matches =
            matcher.matches(b"https://isni.org/isni/0000000035414570");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Isni,
                value: "0000000035414570".into(),
                start: 0,
                end: 38,
            }
        );

        let matcher = IsniMatcher::new(false);

        let matches = matcher.matches(b"ISNI 0000 0000 3541 4570");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Isni,
                value: "0000 0000 3541 4570".into(),
                start: 0,
                end: 24,
            }
        );

        let matches =
            matcher.matches(b"https://isni.org/isni/0000000035414570");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Isni,
                value: "0000000035414570".into(),
                start: 0,
                end: 38,
            }
        );
    }
}
