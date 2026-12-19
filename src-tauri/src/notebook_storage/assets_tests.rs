// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The verdicts of the SVG safety check and the format of content hashes, pinned
//! case by case. Stored Notebook assets are named by these hashes, and the SVG
//! check is what keeps scripts and outside references out of imported images, so
//! an update of the XML or hash crate must leave every row here unchanged.

use super::{sha256_hex, validate_svg};

const SVG: &str =
    r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink">"#;

fn verdict(body: &str) -> Result<(), String> {
    validate_svg(format!("{SVG}{body}</svg>").as_bytes())
}

#[test]
fn content_hashes_are_lowercase_hex_of_sha256() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    // A leading zero byte keeps its two digits.
    assert_eq!(sha256_hex(&[0x9f, 0x0c]).len(), 64);
}

#[test]
fn safe_svg_content_is_accepted() {
    let safe = [
        r##"<defs><linearGradient id="p"><stop offset="0"/></linearGradient></defs><rect fill="url(#p)"/>"##,
        r##"<a href="#top"><text>1 &lt; 2 &amp; 3 &gt; 2 &#65;&#x42;</text></a>"##,
        r##"<use xlink:href="#shape"/>"##,
        r##"<style>.a{fill:url(#p)}</style><rect class="a"/>"##,
        r##"<text><![CDATA[plain <text> & more]]></text>"##,
        "<g>\r\n  <rect width=\"1\"\r\n height=\"1\"/>\r\n</g>",
    ];
    for body in safe {
        assert_eq!(verdict(body), Ok(()), "{body}");
    }
}

#[test]
fn unsafe_svg_content_is_rejected_with_its_reason() {
    let unsafe_content = [
        ("<script>alert(1)</script>", "forbidden element script"),
        ("<SCRIPT>alert(1)</SCRIPT>", "forbidden element script"),
        (
            r#"<svg:script xmlns:svg="http://www.w3.org/2000/svg"/>"#,
            "forbidden element script",
        ),
        (
            "<foreignObject><p/></foreignObject>",
            "forbidden element foreignobject",
        ),
        (r##"<image href="#a"/>"##, "forbidden element image"),
        (r#"<rect onload="x()"/>"#, "unsafe attribute onload"),
        (r#"<rect ONCLICK="x()"/>"#, "unsafe attribute onclick"),
        (
            r#"<a href="https://example.com/"><text>x</text></a>"#,
            "unsafe attribute href",
        ),
        (
            r#"<use xlink:href="other.svg#a"/>"#,
            "unsafe attribute xlink:href",
        ),
        (r#"<rect src="a.png"/>"#, "unsafe attribute src"),
        (
            r#"<rect fill="url(https://example.com/a)"/>"#,
            "unsafe attribute fill",
        ),
        // Character and entity references are resolved before the value is judged.
        (
            r#"<rect style="fill:url(&#104;ttps://example.com/a)"/>"#,
            "unsafe attribute style",
        ),
        (
            r#"<rect fill="java&#x73;cript:alert(1)"/>"#,
            "unsafe attribute fill",
        ),
        (
            r#"<rect style="x:JavaScript:alert(1)"/>"#,
            "unsafe attribute style",
        ),
        (
            r#"<rect style="behavior:url(#a)"/>"#,
            "unsafe attribute style",
        ),
        (
            "<style>@import 'a.css';</style>",
            "executable or external CSS",
        ),
        (
            "<style>.x{fill:url(https://example.com/a)}</style>",
            "executable or external CSS",
        ),
        (
            "<style><![CDATA[.x{background:url(javascript:alert(1))}]]></style>",
            "executable or external CSS",
        ),
        ("<text>&external;</text>", "external entity reference"),
        (
            "<?xml-stylesheet href=\"a.css\"?>",
            "executable or external XML",
        ),
        (r#"<rect width="1"#, "malformed"),
        (r#"<rect a="1" a="2"/>"#, "attribute is malformed"),
    ];
    for (body, reason) in unsafe_content {
        let error = verdict(body).expect_err(body);
        assert!(error.contains(reason), "{body}: {error}");
    }
}

#[test]
fn whole_document_rules_hold() {
    let doctype = br#"<!DOCTYPE svg [<!ENTITY x SYSTEM "file:///etc/passwd">]><svg xmlns="http://www.w3.org/2000/svg"/>"#;
    assert!(validate_svg(doctype)
        .unwrap_err()
        .contains("executable or external XML"));
    assert!(validate_svg(b"<html><body/></html>")
        .unwrap_err()
        .contains("no root SVG element"));
    assert!(validate_svg(&[b'<', b's', b'v', b'g', 0xff, b'/', b'>'])
        .unwrap_err()
        .contains("must be UTF-8"));
    assert_eq!(validate_svg(b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><svg xmlns=\"http://www.w3.org/2000/svg\"/>"), Ok(()));
    assert_eq!(
        validate_svg(b"\xef\xbb\xbf<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
        Ok(())
    );

    let deep = format!("{}{}", "<g>".repeat(256), "</g>".repeat(256));
    assert!(verdict(&deep).unwrap_err().contains("nesting safety limit"));
    let shallow = format!("{}{}", "<g>".repeat(255), "</g>".repeat(255));
    assert_eq!(verdict(&shallow), Ok(()));
}
