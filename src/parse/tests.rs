use super::*;

#[test]
fn test_u32() {
    assert_eq!(stdp::U32.parse("411"), Ok(("", 411)));
    assert_eq!(stdp::U32.parse("411ab"), Ok(("ab", 411)));
    assert_eq!(stdp::U32.parse(""), Err(()));
    assert_eq!(stdp::U32.parse("-3"), Err(()));
    assert_eq!(stdp::U32.parse("0x03"), Ok(("", 0x3)));
    assert_eq!(stdp::U32.parse("0x03abg"), Ok(("g", 0x3ab)));
    assert_eq!(stdp::U32.parse("0x"), Err(()));
}

#[test]
fn test_i32() {
    assert_eq!(stdp::I32.parse("411"), Ok(("", 411)));
    assert_eq!(stdp::I32.parse("411ab"), Ok(("ab", 411)));
    assert_eq!(stdp::I32.parse(""), Err(()));
    assert_eq!(stdp::I32.parse("-3"), Ok(("", -3)));
    assert_eq!(stdp::I32.parse("0x03"), Err(()));
    assert_eq!(stdp::I32.parse("-"), Err(()));
}

#[test]
fn test_quote() {
    assert_eq!(quote(r#"411"#), r#""411""#.to_string());
    assert_eq!(quote(r#"4\11""#), r#""4\\11\"""#.to_string());
}

#[test]
fn test_do_unquote_non_escaped() {
    assert_eq!(do_unquote_non_escaped(r#""411""#), Ok(("", "411".into())));
    assert_eq!(do_unquote_non_escaped(r#" "411""#), Err(()));
    assert_eq!(do_unquote_non_escaped(r#"411"#), Err(()));
}

#[test]
fn test_unquote() {
    assert_eq!(Unquote.parse(r#""411""#), Ok(("", "411".into())));
    assert_eq!(Unquote.parse(r#" "411""#), Err(()));
    assert_eq!(Unquote.parse(r#"411"#), Err(()));
    assert_eq!(Unquote.parse(r#""ni\\c\"e""#), Ok(("", r#"ni\c"e"#.into())));
}

#[test]
fn test_tag() {
    assert_eq!(tag("key=").parse("key=value"), Ok(("value", ())));
    assert_eq!(tag("key=").parse("key:value"), Err(()));
}

#[test]
fn test_quoted_tag() {
    assert_eq!(quoted_tag("key").parse(r#""key"=value"#), Ok(("=value", ())));
    assert_eq!(quoted_tag("key").parse(r#""key:"value"#), Err(()));
    assert_eq!(quoted_tag("key").parse(r#"key=value"#), Err(()));
}

#[test]
fn test_strip_whitespace() {
    assert_eq!(strip_whitespace(tag("hello")).parse(" hello world"), Ok(("world", ())));
    assert_eq!(strip_whitespace(tag("hello")).parse("hello"), Ok(("", ())));
    assert_eq!(strip_whitespace(stdp::U32).parse(" 42 answer"), Ok(("answer", 42)));
}

#[test]
fn test_delimited() {
    assert_eq!(delimited(tag("["), stdp::U32, tag("]")).parse("[0x32]"), Ok(("", 0x32)));
    assert_eq!(
        delimited(tag("["), stdp::U32, tag("]")).parse("[0x32] nice"),
        Ok((" nice", 0x32))
    );
    assert_eq!(delimited(tag("["), stdp::U32, tag("]")).parse("0x32]"), Err(()));
    assert_eq!(delimited(tag("["), stdp::U32, tag("]")).parse("[0x32"), Err(()));
}

#[test]
fn test_key_value() {
    assert_eq!(key_value("key", stdp::U32).parse(r#""key":32,"#), Ok(("", 32)));
    assert_eq!(key_value("key", stdp::U32).parse(r#"key:32,"#), Err(()));
    assert_eq!(key_value("key", stdp::U32).parse(r#""key":32"#), Err(()));
    assert_eq!(
        key_value("key", stdp::U32).parse(r#" "key" : 32 , nice"#),
        Ok(("nice", 32))
    );
}

#[test]
fn test_list() {
    assert_eq!(list(stdp::U32).parse("[1,2,3,4,]"), Ok(("", vec![1, 2, 3, 4])));
    assert_eq!(
        list(stdp::U32).parse(" [ 1 , 2 , 3 , 4 , ] nice"),
        Ok(("nice", vec![1, 2, 3, 4]))
    );
    assert_eq!(list(stdp::U32).parse("1,2,3,4,"), Err(()));
    assert_eq!(list(stdp::U32).parse("[]"), Ok(("", vec![])));
}

#[test]
fn test_backet() {
    assert_eq!(
        Backet::parser().parse(r#"Backet{"asset_id":"usd","count":42,}"#),
        Ok((
            "",
            Backet { asset_id: "usd".into(), count: 42 }
        ))
    );
    assert_eq!(
        Backet::parser().parse(r#"Backet{"count":42,"asset_id":"usd",}"#),
        Ok((
            "",
            Backet { asset_id: "usd".into(), count: 42 }
        ))
    );
}

#[test]
fn test_withdraw_journal_mapping() {
    let parsed = LogKind::parser().parse(
        r#"App::Journal WithdrawCash UserCash{"user_id": "Steeve", "count": 10,}"#,
    );
    assert_eq!(
        parsed,
        Ok((
            "",
            LogKind::App(AppLogKind::Journal(AppLogJournalKind::WithdrawCash(
                UserCash { user_id: "Steeve".into(), count: 10 }
            )))
        ))
    );
}
