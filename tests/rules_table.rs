use nsh_form::rules;

type Check = fn(&String, &()) -> Option<String>;

fn failures(rule: impl Fn(&String, &()) -> Option<String>, cases: &[(&str, bool)]) -> Vec<String> {
    cases
        .iter()
        .filter(|(value, passes)| rule(&value.to_string(), &()).is_none() != *passes)
        .map(|(value, _)| value.to_string())
        .collect()
}

#[test]
fn email_table() {
    let cases = [
        ("", true),
        ("a@b.co", true),
        ("a.b+c@d.e.co", true),
        ("a b@c.de", false),
        ("a@c d.de", false),
        (" a@b.co", false),
        ("a@b", false),
        ("a@@b.co", false),
        ("a@b..co", false),
        ("@b.co", false),
    ];
    let rule: Check = |value, form| rules::email::<()>("bad")(value, form);
    assert_eq!(failures(rule, &cases), Vec::<String>::new());
}

#[test]
fn url_table() {
    let cases = [
        ("", true),
        ("http://x.com", true),
        ("HTTP://x.com", true),
        ("Https://x.com/a?b#c", true),
        ("http://user:pw@host:8080/p", true),
        ("http://[::1]:3000/", true),
        ("http://localhost", true),
        ("http://:80", false),
        ("http://x.com:port", false),
        ("http://x.com:70000", false),
        ("http://", false),
        ("http://.x.com", false),
        ("http://a b.com", false),
        ("http:x.com", false),
        ("ftp://x.com", false),
        ("x.com", false),
    ];
    let rule: Check = |value, form| rules::url::<()>("bad")(value, form);
    assert_eq!(failures(rule, &cases), Vec::<String>::new());
}

#[test]
fn an_empty_number_fails_min_and_max() {
    let min = rules::min::<Option<f64>, ()>(Some(1.0), "low");
    let max = rules::max::<Option<f64>, ()>(Some(10.0), "high");
    assert_eq!(min(&None, &()).as_deref(), Some("low"));
    assert_eq!(max(&None, &()).as_deref(), Some("high"));
    assert_eq!(max(&Some(10.0), &()), None);
    assert_eq!(max(&Some(11.0), &()).as_deref(), Some("high"));
}

#[test]
fn not_a_number_fails_min_max_and_range() {
    assert!(rules::min::<f64, ()>(1.0, "bad")(&f64::NAN, &()).is_some());
    assert!(rules::max::<f64, ()>(1.0, "bad")(&f64::NAN, &()).is_some());
    assert!(rules::range::<f64, ()>(0.0, 1.0, "bad")(&f64::NAN, &()).is_some());
}
