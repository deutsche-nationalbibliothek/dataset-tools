use std::str::FromStr;
use std::sync::OnceLock;

use bstr::ByteSlice;
use regex::bytes::Regex;

use super::{Matcher, Reference, ReferenceType};

fn orcid_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?ix)(?:https?:\/\/orcid\.org\/)(\d{4}-\d{4}-\d{4}-\d{3}(?:\d|X))").unwrap()
    })
}

#[derive(Debug, Default)]
pub struct OrcidMatcher {
    normalize: bool,
}

impl OrcidMatcher {
    pub fn new(normalize: bool) -> Self {
        Self { normalize }
    }
}

impl Matcher for OrcidMatcher {
    fn matches(&self, data: &[u8]) -> Vec<Reference> {
        orcid_re()
            .captures_iter(data.as_ref())
            .filter_map(|caps| {
                let m = caps.get(0).unwrap();
                let (_, [value]) = caps.extract();
                let v = value.to_str().unwrap();
                let v2 = v.to_ascii_uppercase();

                if let Ok(value) = marc21_stdnum::Orcid::from_str(&v2) {
                    let value = if self.normalize {
                        value.to_string()
                    } else {
                        v.to_string()
                    };

                    Some(Reference {
                        reftype: ReferenceType::Orcid,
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
    fn test_orcid_default() {
        let matcher = OrcidMatcher::default();

        let matches =
            matcher.matches(b"https://orcid.org/0000-0002-1694-233X");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Orcid,
                value: "0000-0002-1694-233X".into(),
                start: 0,
                end: 37,
            }
        );

        let matches =
            matcher.matches(b"https://orcid.org/0000-0002-1694-233X");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Orcid,
                value: "0000-0002-1694-233X".into(),
                start: 0,
                end: 37,
            }
        );
    }

    #[test]
    fn test_orcid_normalize() {
        let matcher = OrcidMatcher::new(true);

        let matches =
            matcher.matches(b"https://orcid.org/0000-0002-1694-233x");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Orcid,
                value: "0000-0002-1694-233X".into(),
                start: 0,
                end: 37,
            }
        );

        let matcher = OrcidMatcher::new(false);

        let matches =
            matcher.matches(b"https://orcid.org/0000-0002-1694-233x");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Orcid,
                value: "0000-0002-1694-233x".into(),
                start: 0,
                end: 37,
            }
        );
    }
}
