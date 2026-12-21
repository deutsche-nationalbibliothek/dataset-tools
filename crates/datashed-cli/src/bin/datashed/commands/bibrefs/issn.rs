use std::sync::OnceLock;

use bstr::ByteSlice;
use regex::bytes::Regex;

use super::{Matcher, Reference, ReferenceType};

fn issn_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?ix)ISSN(?:-L)?(?:\s*\((?:print|internet)\)\s*)?(?::?\s*)?\s
            (\d{4})([-\u00AD\u2010\u2011\u2014])(\d{3}[\dXx])",
        )
        .unwrap()
    })
}

#[derive(Debug, Default)]
pub struct IssnMatcher {
    normalize: bool,
}

impl IssnMatcher {
    pub fn new(normalize: bool) -> Self {
        Self { normalize }
    }
}

impl Matcher for IssnMatcher {
    fn matches(&self, data: &[u8]) -> Vec<Reference> {
        issn_re()
            .captures_iter(data.as_ref())
            .filter_map(|caps| {
                let m = caps.get(0).unwrap();
                let (_, [group1, separator, group2]) = caps.extract();
                let value = format!(
                    "{}-{}",
                    unsafe { group1.to_str_unchecked() },
                    unsafe { group2.to_str_unchecked() }
                );

                if marc21_stdnum::Issn::new(&value).is_ok() {
                    let value = if !self.normalize {
                        format!(
                            "{}{}{}",
                            unsafe { group1.to_str_unchecked() },
                            unsafe { separator.to_str_unchecked() },
                            unsafe { group2.to_str_unchecked() }
                        )
                    } else {
                        value
                    };

                    Some(Reference {
                        reftype: ReferenceType::Issn,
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
    fn test_issn_default() {
        let matcher = IssnMatcher::default();

        let matches = matcher.matches(b"ISSN 0378-5955");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Issn,
                value: "0378-5955".into(),
                start: 0,
                end: 14,
            }
        );

        let matches =
            matcher.matches("ISSN 0378\u{2010}5955".as_bytes());
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Issn,
                value: "0378\u{2010}5955".into(),
                start: 0,
                end: 16,
            }
        );

        let matches =
            matcher.matches("ISSN 0378\u{2011}5955".as_bytes());
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Issn,
                value: "0378\u{2011}5955".into(),
                start: 0,
                end: 16,
            }
        );

        let matches =
            matcher.matches("ISSN 0378\u{2014}5955".as_bytes());
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Issn,
                value: "0378\u{2014}5955".into(),
                start: 0,
                end: 16,
            }
        );

        let matches = matcher.matches("ISSN 0378 5955".as_bytes());
        assert_eq!(matches.len(), 0);
    }

    #[test]
    fn test_issn_normalize() {
        let matcher = IssnMatcher { normalize: true };

        let matches = matcher.matches(b"ISSN 0378-5955");
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Issn,
                value: "0378-5955".into(),
                start: 0,
                end: 14,
            }
        );

        let matches =
            matcher.matches("ISSN 0378\u{2010}5955".as_bytes());
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Issn,
                value: "0378-5955".into(),
                start: 0,
                end: 16,
            }
        );

        let matches =
            matcher.matches("ISSN 0378\u{2011}5955".as_bytes());
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Issn,
                value: "0378-5955".into(),
                start: 0,
                end: 16,
            }
        );

        let matches =
            matcher.matches("ISSN 0378\u{2014}5955".as_bytes());
        assert_eq!(matches.len(), 1);

        assert_eq!(
            matches[0],
            Reference {
                reftype: ReferenceType::Issn,
                value: "0378-5955".into(),
                start: 0,
                end: 16,
            }
        );
    }

    #[test]
    fn test_issn_invalid() {
        let matcher = IssnMatcher::default();

        let matches = matcher.matches("ISSN 0378 5955".as_bytes());
        assert_eq!(matches.len(), 0);

        let matches = matcher.matches("ISSN 0378-5956".as_bytes());
        assert_eq!(matches.len(), 0);
    }
}
