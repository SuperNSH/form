use std::any::Any;
use std::cmp::Ordering;
use std::fmt::Display;
use std::net::Ipv6Addr;
use std::str::FromStr;

use gpui_form_core::numeric::{validate_signed_numeric, validate_unsigned_numeric};

pub trait Blank {
    fn is_blank(&self) -> bool;
}

impl Blank for String {
    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }
}

impl<T> Blank for Option<T> {
    fn is_blank(&self) -> bool {
        self.is_none()
    }
}

impl<T> Blank for Vec<T> {
    fn is_blank(&self) -> bool {
        self.is_empty()
    }
}

pub fn required<T: Blank, H>(message: impl Display) -> impl Fn(&T, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| value.is_blank().then(|| message.clone())
}

pub fn min_length<H>(min: usize, message: impl Display) -> impl Fn(&String, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| (!value.is_empty() && value.chars().count() < min).then(|| message.clone())
}

pub fn max_length<H>(max: usize, message: impl Display) -> impl Fn(&String, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| (value.chars().count() > max).then(|| message.clone())
}

pub fn email<H>(message: impl Display) -> impl Fn(&String, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| {
        if value.is_empty() {
            return None;
        }
        let valid = !value.contains(char::is_whitespace)
            && value.split_once('@').is_some_and(|(local, domain)| {
                !local.is_empty()
                    && !domain.contains('@')
                    && domain.split('.').count() >= 2
                    && domain.split('.').all(|part| !part.is_empty())
            });
        (!valid).then(|| message.clone())
    }
}

pub fn matches<T: PartialEq, H>(
    other: fn(&H) -> &T,
    message: impl Display,
) -> impl Fn(&T, &H) -> Option<String> {
    let message = message.to_string();
    move |value, values| (value != other(values)).then(|| message.clone())
}

fn at_least<T: PartialOrd>(value: &T, bound: &T) -> bool {
    matches!(
        value.partial_cmp(bound),
        Some(Ordering::Greater | Ordering::Equal)
    )
}

fn at_most<T: PartialOrd>(value: &T, bound: &T) -> bool {
    matches!(
        value.partial_cmp(bound),
        Some(Ordering::Less | Ordering::Equal)
    )
}

fn is_absent(value: &dyn Any) -> bool {
    macro_rules! check {
        ($($number:ty),*) => {
            $(if let Some(value) = value.downcast_ref::<Option<$number>>() {
                return value.is_none();
            })*
        };
    }
    check!(
        i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
    );
    false
}

pub fn range<T: PartialOrd, H>(
    min: T,
    max: T,
    message: impl Display,
) -> impl Fn(&T, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| (!at_least(value, &min) || !at_most(value, &max)).then(|| message.clone())
}

pub fn min<T: PartialOrd, H>(min: T, message: impl Display) -> impl Fn(&T, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| (!at_least(value, &min)).then(|| message.clone())
}

pub fn max<T: PartialOrd + 'static, H>(
    max: T,
    message: impl Display,
) -> impl Fn(&T, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| (is_absent(value) || !at_most(value, &max)).then(|| message.clone())
}

pub fn one_of<T: PartialEq, H>(
    allowed: Vec<T>,
    message: impl Display,
) -> impl Fn(&T, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| (!allowed.contains(value)).then(|| message.clone())
}

pub fn signed_number<T: FromStr, H>(
    message: impl Display,
) -> impl Fn(&String, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| (!validate_signed_numeric::<T>(value, true)).then(|| message.clone())
}

pub fn unsigned_number<T: FromStr, H>(
    message: impl Display,
) -> impl Fn(&String, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| (!validate_unsigned_numeric::<T>(value, true)).then(|| message.clone())
}

pub fn pattern<H>(pattern: &str, message: impl Display) -> impl Fn(&String, &H) -> Option<String> {
    let regex = regex::Regex::new(pattern).expect("a valid regular expression");
    let message = message.to_string();
    move |value, _| (!value.is_empty() && !regex.is_match(value)).then(|| message.clone())
}

fn valid_port(port: &str) -> bool {
    port.is_empty() || port.bytes().all(|byte| byte.is_ascii_digit()) && port.parse::<u16>().is_ok()
}

fn valid_authority(authority: &str) -> bool {
    let host_and_port = authority.rsplit('@').next().unwrap_or_default();
    if let Some(bracketed) = host_and_port.strip_prefix('[') {
        return bracketed.split_once(']').is_some_and(|(address, rest)| {
            address.parse::<Ipv6Addr>().is_ok()
                && (rest.is_empty() || rest.strip_prefix(':').is_some_and(valid_port))
        });
    }
    let (host, port) = host_and_port.split_once(':').unwrap_or((host_and_port, ""));
    !host.is_empty()
        && !host.starts_with('.')
        && !host.contains(['[', ']', '<', '>', '"', '\\', '^', '|', '%'])
        && valid_port(port)
}

pub fn url<H>(message: impl Display) -> impl Fn(&String, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| {
        if value.is_empty() {
            return None;
        }
        let rest = value.split_once("://").filter(|(scheme, _)| {
            scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
        });
        let valid = !value.contains(char::is_whitespace)
            && rest.is_some_and(|(_, rest)| {
                valid_authority(rest.split(['/', '?', '#']).next().unwrap_or_default())
            });
        (!valid).then(|| message.clone())
    }
}

pub fn slug<H>(message: impl Display) -> impl Fn(&String, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| {
        if value.is_empty() {
            return None;
        }
        let valid = !value.starts_with('-')
            && !value.ends_with('-')
            && !value.contains("--")
            && value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        (!valid).then(|| message.clone())
    }
}

pub fn uuid<H>(message: impl Display) -> impl Fn(&String, &H) -> Option<String> {
    let message = message.to_string();
    move |value, _| {
        if value.is_empty() {
            return None;
        }
        let groups: Vec<&str> = value.split('-').collect();
        let shape = [8usize, 4, 4, 4, 12];
        let valid = groups.len() == shape.len()
            && groups.iter().zip(shape).all(|(group, len)| {
                group.len() == len && group.bytes().all(|byte| byte.is_ascii_hexdigit())
            });
        (!valid).then(|| message.clone())
    }
}

pub fn required_when<T: Blank, H>(
    when: fn(&H) -> bool,
    message: impl Display,
) -> impl Fn(&T, &H) -> Option<String> {
    let message = message.to_string();
    move |value, form| (when(form) && value.is_blank()).then(|| message.clone())
}

#[cfg(feature = "phone")]
pub fn phone<H>(message: impl Display) -> impl Fn(&String, &H) -> Option<String> {
    phone_in(None, message.to_string())
}

#[cfg(feature = "phone")]
pub fn phone_for<H>(
    region: gpui_form_core::phone::country::Id,
    message: impl Display,
) -> impl Fn(&String, &H) -> Option<String> {
    phone_in(Some(region), message.to_string())
}

#[cfg(feature = "phone")]
fn phone_in<H>(
    region: Option<gpui_form_core::phone::country::Id>,
    message: String,
) -> impl Fn(&String, &H) -> Option<String> {
    move |value, _| {
        let result = gpui_form_core::phone::validate_optional_phone_number(value, region);
        (!result.is_valid_or_empty()).then(|| message.clone())
    }
}
