use nsh_base::{input, theme};
use nsh_core::element::desktop::window;
use nsh_core::prelude::*;
use nsh_form::{BindField, field, rules, use_form};

#[native_module("rust-app/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[derive(Clone, Default, PartialEq)]
pub struct SignIn {
    pub email: String,
    pub password: String,
}

#[component]
pub fn App() -> impl IntoElement {
    window().id("main").content(screen)
}

pub fn screen() -> impl IntoElement {
    let form = use_form(SignIn::default());
    let email = field!(form, email)
        .rule(rules::required("Enter your email"))
        .rule(rules::email("That is not an email"));
    let password = field!(form, password)
        .rule(rules::required("Enter a password"))
        .rule(rules::min_length(8, "At least 8 characters"));

    view()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_4()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .child(text("Sign in"))
        .child(
            view()
                .gap_1()
                .child(email.bind(input().test_id("email").placeholder("Email")))
                .child(text(move || email.error().unwrap_or_default())),
        )
        .child(
            view()
                .gap_1()
                .child(
                    password.bind(
                        input()
                            .test_id("password")
                            .masked(true)
                            .placeholder("Password"),
                    ),
                )
                .child(text(move || password.error().unwrap_or_default())),
        )
        .child(
            view()
                .test_id("submit")
                .role(AccessibilityRole::Button)
                .label("Sign in")
                .on_press(move || {
                    form.submit(|values: SignIn| async move {
                        if values.email == "taken@example.com" {
                            return Err(nsh_form::SubmitError::field(
                                "email",
                                "That account already exists",
                            ));
                        }
                        Ok(())
                    })
                })
                .child(text("Sign in")),
        )
        .child(text(move || {
            if form.is_submit_successful() {
                format!("Signed in as {}", form.values().email)
            } else if let Some(error) = form.error() {
                error
            } else {
                "Not submitted".to_owned()
            }
        }))
}
