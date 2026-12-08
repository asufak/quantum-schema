//! Which lines of a file are test code.
//!
//! A struct literal in a unit test sets values for the test, not defaults
//! for the system. Detectors need to tell the two apart.

use crate::ParsedFile;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

#[derive(Default)]
struct TestRanges {
    ranges: Vec<(u32, u32)>,
}

/// True for `#[test]`, `#[tokio::test]` and the like, and for
/// `#[cfg(test)]`.
fn marks_test(attributes: &[syn::Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        let path = attribute.path();
        if path.segments.last().is_some_and(|s| s.ident == "test") {
            return true;
        }
        path.is_ident("cfg")
            && attribute
                .parse_args::<syn::Ident>()
                .is_ok_and(|inner| inner == "test")
    })
}

impl TestRanges {
    fn note(&mut self, attributes: &[syn::Attribute], span: proc_macro2::Span) -> bool {
        let hit = marks_test(attributes);
        if hit {
            self.ranges
                .push((span.start().line as u32, span.end().line as u32));
        }
        hit
    }
}

impl<'ast> Visit<'ast> for TestRanges {
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        if !self.note(&item.attrs, item.span()) {
            visit::visit_item_fn(self, item);
        }
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !self.note(&item.attrs, item.span()) {
            visit::visit_item_mod(self, item);
        }
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        if !self.note(&item.attrs, item.span()) {
            visit::visit_impl_item_fn(self, item);
        }
    }
}

impl ParsedFile {
    /// First and last line of every test function and `#[cfg(test)]`
    /// module in the file.
    pub fn test_ranges(&self) -> Vec<(u32, u32)> {
        let mut collector = TestRanges::default();
        collector.visit_file(&self.file);
        collector.ranges
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranges(source: &str) -> Vec<(u32, u32)> {
        ParsedFile::parse(source).unwrap().test_ranges()
    }

    #[test]
    fn a_test_module_and_what_is_outside_it() {
        let source = "fn real() {}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n";
        assert_eq!(ranges(source), [(3, 7)]);
    }

    #[test]
    fn a_lone_test_function_and_an_async_test() {
        let source = "#[test]\nfn a() {\n}\n\n#[tokio::test]\nasync fn b() {\n}\n\nfn c() {}\n";
        assert_eq!(ranges(source), [(1, 3), (5, 7)]);
    }

    #[test]
    fn other_cfg_attributes_are_not_tests() {
        assert!(
            ranges("#[cfg(unix)]\nfn a() {}\n#[cfg(feature = \"test\")]\nmod m {}\n").is_empty()
        );
    }
}
